//! Several projects laid a plate to each printer and resin their saved plates name, what
//! `slice --all-plates` cuts from them and `plate_jobs` asks for (ADR 0498).

use std::path::PathBuf;

use anyhow::{Result, bail};
use core_engine::project::{PlateEntry, Project, insert};

use super::{laid_of, open};
use crate::args::JobArgs;

/// `paths`, each project's plate laid on the plate of its printer and resin, the plates in
/// the order their machines are first named; each spread over its printer where `arranged`.
pub fn laid_by_machine(paths: &[PathBuf], (job, arrange): (&JobArgs, bool)) -> Result<Project> {
    refuse_one_machine(job)?;
    let arranged = arrange.then_some(job);
    let mut groups: Vec<(PlateEntry, Vec<Project>)> = Vec::new();
    for path in paths {
        let project = open(path)?;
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
        let mut one = laid_of(projects, arranged)?;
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
