//! `--edits` carried out through `core-document`'s apply, on a project or on models after their
//! flags, and `--project-out` writing the plate they leave (ADR 0456, 0458).

use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use clap::builder::{PathBufValueParser, TypedValueParser};
use core_document::{Document, ImportedModel, apply};
use core_edit::Edit;
use core_engine::project::{EXTENSION, Project, ProjectError, Summary, save_aside};
use core_geometry::{Mesh, Orientation, diagnose};
use core_pipeline::written_through;
use core_volume::Cancel;
use serde_json::Value;

use crate::exit::Cancelled;
use crate::numbers::check_finite;
use crate::pipeline::Watch;
use crate::report::ImportReport;
use crate::stage::{CutReports, Seed};
use crate::steps::{Edited, Key, Steps, edit_bytes};

/// The edits a run makes to a project's plate, and where the plate they leave is written.
#[derive(Debug, Clone, Default, clap::Args)]
pub struct EditArgs {
    /// Edit the plate, a project's or the models' after their flags, by the JSON list of edits
    /// in FILE, in order: what the window's tools and a chat client do (`docs/design/document.md`).
    #[arg(long, value_name = "FILE")]
    pub edits: Option<PathBuf>,

    /// Write the plate as the run's edits leave it to FILE, an `.encrust` project.
    #[arg(long, value_name = "FILE", value_parser = PathBufValueParser::new().try_map(project_file))]
    pub project_out: Option<PathBuf>,

    /// Put every plate of the project on the printer and resin of the plate the run is on,
    /// as the window's Use its printer and resin on every plate (ADR 0498).
    #[arg(long, requires = "project_out")]
    pub machine_on_every_plate: bool,
}

impl EditArgs {
    /// Whether either flag was given.
    pub fn wanted(&self) -> bool {
        self.edits.is_some() || self.project_out.is_some()
    }

    /// The edits `--edits` names, none without it.
    pub fn listed(&self) -> Result<Vec<Edit>> {
        match &self.edits {
            Some(path) => Ok(read(path)?.into_iter().map(proved_as_shipped).collect()),
            None => Ok(Vec::new()),
        }
    }

    /// `project` with `--edits` carried out on it, held for `--project-out` where asked; what
    /// each cut came to is noted in `cuts`.
    pub(crate) fn applied(
        &self,
        (project, mut seed): (Project, Seed),
        cuts: &mut CutReports,
        watch: &Watch,
    ) -> Result<(Project, Seed)> {
        let stop = watch.stop;
        let asked = || stop.requested();
        let mut document = Document::from_project(project);
        document.keep_poses_in(crate::kept_poses::folder());
        each_edit(&self.listed()?, |edit| {
            let next = (seed.as_ref())
                .map(|(steps, key)| (Arc::clone(steps), key.then(&edit_bytes(edit))));
            if let Some((steps, key)) = &next
                && let Some(edited) = steps.plate(*key)
            {
                cuts.note(&edited.applied);
                document = edited.document;
            } else {
                let stage = crate::spent::edit_stage(edit);
                let applied = crate::spent::timed(&stage, || {
                    apply(&mut document, edit, Cancel::when(&asked))
                });
                stop.check()?;
                let applied = applied?;
                cuts.note(&applied);
                if let Some((steps, key)) = &next {
                    let edited = Edited {
                        document: document.clone(),
                        owners: Vec::new(),
                        applied,
                    };
                    steps.keep_plate(*key, edited);
                }
            }
            seed = next;
            Ok(())
        })?;
        let kept = (self.project_out.as_ref().and(seed.as_ref()))
            .map(|(steps, key)| (Arc::clone(steps), *key, document.clone()));
        let project = document.into_project();
        if let Some(path) = &self.project_out {
            hold_project(path, &project, kept, watch)?;
        }
        Ok((project, seed))
    }

    /// Refuses the flags for a plate file, which its own keys shape.
    pub fn refuse_for_plate_file(&self) -> Result<()> {
        if self.wanted() {
            bail!(
                "--edits and --project-out take a project or models; a plate file is shaped by its keys"
            );
        }
        Ok(())
    }
}

pub(crate) fn imported_model(path: &Path, mesh: Mesh, import: &ImportReport) -> ImportedModel {
    let summary = Summary {
        vertices_merged: import.welded.vertices_merged,
        faces_removed: import.faces_removed(),
        seams_stitched: import.seams_stitched,
        orientation: import.orientation.unwrap_or(Orientation {
            flipped_faces: 0,
            inverted_shells: 0,
            orientable: true,
        }),
        diagnostics: import
            .diagnostics
            .clone()
            .unwrap_or_else(|| diagnose(&mesh)),
    };
    let name = path.file_stem().map_or_else(
        || path.display().to_string(),
        |stem| stem.to_string_lossy().into_owned(),
    );
    ImportedModel {
        name,
        mesh,
        summary,
    }
}

/// `path` where it names a project and leads to no other kind of file, so that a model typed or
/// linked there is not written over.
fn project_file(path: PathBuf) -> Result<PathBuf, String> {
    let is_project = |typed: &OsStr| typed.eq_ignore_ascii_case(EXTENSION);
    if !path.extension().is_some_and(is_project) {
        return Err(format!("a project is written to a .{EXTENSION} file"));
    }
    let written = written_through(&path);
    if !written.extension().is_none_or(is_project) {
        return Err(format!("it links to {}, no project", written.display()));
    }
    Ok(path)
}

fn read(path: &Path) -> Result<Vec<Edit>> {
    let text = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read the edits {}", path.display()))?;
    let not_edits = || format!("{} is not a JSON list of edits", path.display());
    check_numbers(&serde_json::from_str(&text).with_context(not_edits)?)?;
    let edits: Vec<Edit> = serde_json::from_str(&text).with_context(not_edits)?;
    // Read as edits, a size typed as a whole number is a float, and a face's index is not.
    check_numbers(&serde_json::to_value(&edits).with_context(not_edits)?)?;
    Ok(edits)
}

/// Refuses a number anywhere in `value` past what one on the command line may be.
fn check_numbers(value: &Value) -> Result<()> {
    match value {
        Value::Number(number) if number.is_f64() => {
            let value = number.as_f64().unwrap_or(f64::NAN);
            check_finite(value as f32).map_err(anyhow::Error::msg)?;
            Ok(())
        }
        Value::Array(items) => items.iter().try_for_each(check_numbers),
        Value::Object(fields) => (fields.iter()).try_for_each(|(name, value)| {
            check_numbers(value).with_context(|| format!("`{name}` in --edits"))
        }),
        _ => Ok(()),
    }
}

/// Carries out each of `edits` in order by `apply_one`, an error naming its place in `--edits`.
pub(crate) fn each_edit(
    edits: &[Edit],
    mut apply_one: impl FnMut(&Edit) -> Result<()>,
) -> Result<()> {
    for (index, edit) in edits.iter().enumerate() {
        apply_one(edit).with_context(|| format!("edit {} of --edits", index + 1))?;
    }
    Ok(())
}

/// Writes `project` aside for `path`, as `--project-out` asks, unless the run is stopped first;
/// a server's steps note the plate `kept` once the file stands there.
pub(crate) fn hold_project(
    path: &Path,
    project: &Project,
    kept: Option<(Arc<Steps>, Key, Document)>,
    watch: &Watch,
) -> Result<()> {
    watch.stop.check()?;
    let stop = watch.stop;
    let asked = || stop.requested();
    let saved = crate::spent::timed("project:write", || {
        save_aside(path, project, Cancel::when(&asked))
    });
    let file = match saved {
        Err(ProjectError::Cancelled) => return Err(Cancelled.into()),
        saved => saved.with_context(|| format!("cannot write the project {}", path.display()))?,
    };
    watch.held.hold(file, path, |path| {
        if let Some((steps, key, document)) = kept {
            steps.wrote(path, key, document);
        }
    });
    Ok(())
}

/// An orient proved on the machine `--orient` proves on: a printer the shipped catalogue lists,
/// the standard one for the user's own, and the stock resin numbers, as no resin ships.
fn proved_as_shipped(mut edit: Edit) -> Edit {
    if let Edit::Orient { printer, resin, .. } = &mut edit {
        *printer = crate::stage::shipped_printer(printer.as_deref(), false);
        *resin = None;
    }
    edit
}
