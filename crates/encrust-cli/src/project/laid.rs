//! Several projects laid on one plate, each the plate it was left on (ADR 0459).

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use core_document::{Document, apply};
use core_edit::{Edit, Room};
use core_engine::project::{Manifest, Project, insert};
use core_volume::Cancel;

use super::{machine, open_until, say_other_plates};
use crate::args::JobArgs;
use crate::exit::Stop;

/// The plate each of `paths` was left on, laid on one in the order given, the first's settings
/// kept.
pub fn laid_together(paths: &[PathBuf], stop: &Stop) -> Result<Project> {
    let opened = paths
        .iter()
        .map(|path| open_to_lay(path, stop))
        .collect::<Result<Vec<_>>>()?;
    laid_of(opened)
}

/// The project at `path` to lay beside others, saying which of its plates it brings.
pub(super) fn open_to_lay(path: &Path, stop: &Stop) -> Result<Project> {
    let project = open_until(path, stop)?;
    say_other_plates(
        path,
        &project.manifest,
        "laying",
        "--plate N or --all-plates on that project alone takes the others",
    );
    Ok(project)
}

/// `projects` laid as [`laid_together`] lays the files they were read from.
pub(super) fn laid_of(projects: Vec<Project>) -> Result<Project> {
    let mut opened = projects.into_iter();
    let first = opened.next().context("no project to lay on the plate")?;
    let mut laid = Project {
        manifest: Manifest {
            plates: vec![first.manifest.plates[first.manifest.active_plate as usize].clone()],
            active_plate: 0,
            objects: Vec::new(),
            ..first.manifest.clone()
        },
        models: Vec::new(),
        preview: None,
    };
    insert(&mut laid, first, 0);
    for project in opened {
        insert(&mut laid, project, 0);
    }
    Ok(laid)
}

/// `laid`, one plate, spread over the printer `job` or the plate names.
pub(crate) fn spread(laid: Project, job: &JobArgs) -> Result<Project> {
    let printer = machine(&laid.manifest, 0, job)?.printer;
    let (low_mm, plate_mm) = crate::stage::usable_area(&printer);
    let spread = Edit::Arrange {
        room: Room::of(low_mm, plate_mm),
    };
    let mut document = Document::from_project(laid);
    apply(&mut document, &spread, Cancel::never()).context("arranging the projects")?;
    Ok(document.into_project())
}
