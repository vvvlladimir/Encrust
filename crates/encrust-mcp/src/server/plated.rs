//! Several jobs laid on plates, checked together and written, each prepared in its own job
//! first (ADR 0459): one plate where they share a printer and resin, else a plate to each
//! machine, as the window's plates (ADR 0498).

use anyhow::{Result, bail};
use serde_json::{Value, json};

use super::joints::UNJOINED;
use super::reply::Reply;
use super::{Context, Server};
use crate::jobs::Revision;
use crate::params::{PlateJobs, absolute};

/// Why a job on the standard printer and stock resin is not laid on a plate to print.
const UNNAMED_MACHINE: &str = "a job runs on the standard printer and stock resin; ask the user \
    which printer and resin they print on and set them on every job first";

/// Why jobs on several machines named by a file are not laid a plate each.
const NAMED_BY_FILE: &str = "a plate records its printer and resin by the ids list_profiles \
    names; set every job's by id first";

impl Server {
    /// Lays each job's latest revision on the plate of its printer and resin, spread apart,
    /// and checks them; writes them to `output` where given, unless the check names defects
    /// the user did not accept, and sends each to its printer where asked.
    pub(super) async fn laid_together(&self, laid: PlateJobs, ctx: &Context) -> Result<Reply> {
        if laid.jobs.len() < 2 {
            bail!("name two jobs or more; write_file writes one");
        }
        if laid.send && laid.output.is_none() {
            bail!("name the output to send; a plate is sent as the file written for it");
        }
        if laid.start && !laid.send {
            bail!("`start` starts what `send` sent: set both, or neither");
        }
        let revisions = (laid.jobs.iter())
            .map(|job| self.jobs.open(job, None))
            .collect::<Result<Vec<Revision>>>()?;
        if !revisions
            .iter()
            .all(|revision| revision.recipe.names_a_machine())
        {
            bail!("{UNNAMED_MACHINE}");
        }
        if laid.output.is_some()
            && !laid.accept_defects
            && let Some(plain) = (revisions.iter()).find(|revision| self.keeps_unjoined(revision))
        {
            bail!("job {}: {UNJOINED}", plain.job);
        }
        let first = &revisions[0].recipe;
        let one_machine = (revisions.iter())
            .all(|r| (&r.recipe.printer, &r.recipe.resin) == (&first.printer, &first.resin));
        if one_machine && !laid.send {
            self.laid_on_one(&laid, &revisions, ctx).await
        } else {
            self.laid_each(&laid, &revisions, ctx).await
        }
    }

    /// The jobs, all on one machine, on one plate, written as one file where asked.
    async fn laid_on_one(
        &self,
        laid: &PlateJobs,
        revisions: &[Revision],
        ctx: &Context,
    ) -> Result<Reply> {
        let mut args = vec![verb(laid).to_owned()];
        args.extend(self.plates_of(revisions)?);
        args.push("--arrange".into());
        args.extend(revisions[0].recipe.machine_flags());
        Self::output_args(laid, &mut args)?;
        self.finish(laid, revisions, &args, ctx).await
    }

    /// The jobs a plate to each machine, checked by one `estimate --all-plates` or cut by one
    /// `slice --all-plates`, each plate's file in its printer's container, and sent where asked.
    async fn laid_each(
        &self,
        laid: &PlateJobs,
        revisions: &[Revision],
        ctx: &Context,
    ) -> Result<Reply> {
        if revisions
            .iter()
            .any(|revision| revision.recipe.names_a_machine_by_file())
        {
            bail!("{NAMED_BY_FILE}");
        }
        let mut args = vec![verb(laid).to_owned()];
        args.extend(self.plates_of(revisions)?);
        args.extend(["--all-plates".into(), "--arrange".into()]);
        args.extend(revisions[0].recipe.check_flags());
        Self::output_args(laid, &mut args)?;
        if laid.send {
            args.push("--send".into());
        }
        if laid.start {
            args.push("--start".into());
        }
        self.finish(laid, revisions, &args, ctx).await
    }

    fn plates_of(&self, revisions: &[Revision]) -> Result<Vec<String>> {
        (revisions.iter())
            .map(|revision| Ok(self.jobs.plate_of(revision)?.display().to_string()))
            .collect()
    }

    fn output_args(laid: &PlateJobs, args: &mut Vec<String>) -> Result<()> {
        if let Some(output) = &laid.output {
            absolute(output, "the output")?;
            args.push(format!("--output={}", output.display()));
            if !laid.accept_defects {
                args.push("--strict".into());
            }
        }
        Ok(())
    }

    /// Runs `args` and answers what it wrote or why not.
    async fn finish(
        &self,
        laid: &PlateJobs,
        revisions: &[Revision],
        args: &[String],
        ctx: &Context,
    ) -> Result<Reply> {
        let outcome = self.watched(args, ctx).await?;
        let done = outcome.exit_code == 0;
        let body = json!({
            "jobs": laid_out(revisions.iter()),
            "written": laid.output.is_some() && done,
            "output": laid.output.as_ref().filter(|_| done).map(|path| path.display().to_string()),
            "why_not": (!done).then_some(if outcome.reported() {
                "the check names defects, or a plate could not be sent; see the report"
            } else {
                "the command line refused the plates"
            }),
            "report": outcome.report,
        });
        Ok(Reply {
            body,
            failed: !done,
        })
    }
}

/// `slice` where the plates are written, else `estimate`.
fn verb(laid: &PlateJobs) -> &'static str {
    match laid.output {
        Some(_) => "slice",
        None => "estimate",
    }
}

fn laid_out<'a>(revisions: impl Iterator<Item = &'a Revision>) -> Value {
    revisions
        .map(|revision| json!({"job": revision.job, "revision": revision.number}))
        .collect()
}
