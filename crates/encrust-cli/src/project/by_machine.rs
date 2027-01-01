//! The project `--all-plates` runs over: several laid a plate to each printer and resin their
//! saved plates name, what `slice` and `estimate` take and `plate_jobs` asks for (ADR 0498).

use std::path::PathBuf;

use anyhow::{Result, bail};
use core_engine::project::{PlateEntry, Project, insert};

use super::laid::{laid_of, open_to_lay, spread};
use super::{open_until, resin_of};
use crate::args::JobArgs;
use crate::exit::Stop;
use crate::pipeline::Watch;
use crate::stage::CutReports;

/// A cut of `--edits` left plain, said before any plate is written.
const UNJOINED: &str = "the joint of a cut in --edits does not fit: the halves are left plain";

/// The project `--all-plates` runs over, `slice` and `estimate` alike: the one given as saved,
/// or several laid a plate to each machine; brought up to date and edited as one plate is.
pub fn every_plate(
    inputs: &[PathBuf],
    (job, arrange): (&JobArgs, bool),
    watch: &Watch,
) -> Result<Project> {
    if inputs.is_empty()
        || !inputs
            .iter()
            .all(|path| crate::stage::describes_a_project(path))
    {
        bail!("--all-plates runs over the plates of projects (.encrust)");
    }
    super::refuse_for_projects(job)?;
    let several = inputs.len() > 1;
    if super::shaped_by_flags(job, arrange && !several) {
        bail!("--all-plates takes the plates as saved; shape one with --plate N first");
    }
    let project = match several {
        true => laid_by_machine(inputs, (job, arrange), watch.stop)?,
        false => open_until(&inputs[0], watch.stop)?,
    };
    let opened = super::updated((project, None), job)?;
    let mut cuts = CutReports::default();
    let (project, _) = job.edits.applied(opened, &mut cuts, watch)?;
    if cuts.any_missing() {
        if job.strict {
            bail!("{UNJOINED}");
        }
        tracing::warn!("{UNJOINED}");
    }
    Ok(project)
}

/// `paths`, each project's plate laid on the plate of its printer and resin, the plates in
/// the order their machines are first named; each spread over its printer where `arrange`d, and
/// on the resin the run names.
fn laid_by_machine(
    paths: &[PathBuf],
    (job, arrange): (&JobArgs, bool),
    stop: &Stop,
) -> Result<Project> {
    refuse_one_machine(job)?;
    if let Some(id) = &job.profile.resin {
        resin_of(id, &format!("--resin {id} is not among your resins"))?;
    }
    let mut groups: Vec<(PlateEntry, Vec<Project>)> = Vec::new();
    for path in paths {
        let project = open_to_lay(path, stop)?;
        let manifest = &project.manifest;
        let (printer, resin) = manifest.machine_of(manifest.active_plate);
        let named = PlateEntry::on("", printer.map(str::to_owned), resin.map(str::to_owned));
        let same =
            |entry: &PlateEntry| (&entry.printer, &entry.resin) == (&named.printer, &named.resin);
        match groups.iter_mut().find(|(entry, _)| same(entry)) {
            Some((_, projects)) => projects.push(project),
            None => groups.push((named, vec![project])),
        }
    }
    let mut laid: Option<Project> = None;
    for (plate, (mut entry, projects)) in (0u32..).zip(groups) {
        entry.name = format!("Plate {}", plate + 1);
        let mut one = laid_of(projects)?;
        if arrange {
            one = spread(one, job)?;
        }
        entry.resin = job.profile.resin.clone().or(entry.resin);
        one.manifest.plates = vec![entry.clone()];
        match laid.as_mut() {
            None => laid = Some(one),
            Some(laid) => {
                laid.manifest.plates.push(entry);
                insert(laid, one, plate);
            }
        }
    }
    let Some(laid) = laid else {
        bail!("no project to lay on the plates");
    };
    Ok(laid)
}

/// Refuses a printer named for the run, which would put every plate on one; a resin given
/// for the run is every plate's, as for one project.
fn refuse_one_machine(job: &JobArgs) -> Result<()> {
    let flags = &job.profile;
    if flags.profile.is_some() || flags.printer.is_some() {
        bail!(
            "several projects are laid a plate to each printer they name; \
             set a project's with --plate N --printer --project-out instead"
        );
    }
    Ok(())
}
