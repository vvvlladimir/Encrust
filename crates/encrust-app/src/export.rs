//! The picked models, or the plate when none is picked, written as a 3MF or STL another
//! program opens, off the drawing thread (ADR 0484).

use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

use core_engine::{ExportedModel, export_models};
use core_mesh_io::{ExportPart, MeshFormat, MeshIoError};

use crate::i18n::tr;
use crate::job::{Worker, model_of};
use crate::panels::Window;
use crate::status::Status;

/// The export under way, if one is.
#[derive(Debug, Default)]
pub struct Exporting {
    job: Option<Worker<Outcome>>,
    stopping: bool,
}

#[derive(Debug)]
enum Outcome {
    Written {
        name: String,
        /// The models whose drain holes could not be cut, written whole there.
        undrilled: Vec<String>,
    },
    /// Cancel was pressed before the file was begun, so nothing was written.
    Stopped,
    Failed(String),
}

impl Exporting {
    pub fn is_running(&self) -> bool {
        self.job.is_some()
    }

    /// Whether Cancel was pressed and the run has not yet ended.
    pub fn is_stopping(&self) -> bool {
        self.stopping
    }

    /// Asks the run to stop before it writes; a file already begun is finished.
    pub fn give_up(&mut self) {
        if let Some(job) = &self.job {
            job.give_up();
            self.stopping = true;
        }
    }

    /// Says how a finished export went; answers whether one is still going.
    pub fn poll(&mut self, status: &mut Status) -> bool {
        let Some(job) = &mut self.job else {
            return false;
        };
        let Some(outcome) = job.poll() else {
            return true;
        };
        self.job = None;
        self.stopping = false;
        *status = match outcome {
            Outcome::Written { name, undrilled } if undrilled.is_empty() => {
                Status::Info(tr!("status-exported", path = name))
            }
            Outcome::Written { name, undrilled } => Status::Noted(
                tr!("status-exported", path = name),
                undrilled
                    .into_iter()
                    .map(|model| tr!("export-undrilled", model = model))
                    .collect(),
            ),
            Outcome::Stopped => Status::Info(tr!("export-stopped")),
            Outcome::Failed(reason) => Status::Error(tr!("export-failed", reason = reason)),
        };
        false
    }
}

/// Asks where the models go and writes them there, with their supports or without.
pub fn export(window: &mut Window, with_supports: bool) {
    let objects: Vec<_> = window.doc.scene.targets().collect();
    let scene = &window.doc.scene;
    let pending = scene.supports_pending(scene.active_plate());
    if objects.is_empty() || pending || window.machine.exporting.is_running() {
        return;
    }
    let stem = match objects.as_slice() {
        [only] => only.name.stem().to_owned(),
        _ => tr!("export-plate-name"),
    };
    let names: Vec<String> = objects.iter().map(|object| object.name.title()).collect();
    let models: Vec<_> = objects.into_iter().map(model_of).collect();
    ask_destination(window, &stem, move |window, path| {
        let job = Worker::spawn(
            move |stop, _| {
                let exported = export_models(&models, with_supports);
                match stop.load(Ordering::Relaxed) {
                    true => Outcome::Stopped,
                    false => written(&path, &names, &exported),
                }
            },
            || Outcome::Failed(tr!("export-lost")),
        );
        window.machine.exporting.job = Some(job);
    });
}

fn written(path: &Path, names: &[String], exported: &[ExportedModel]) -> Outcome {
    let parts: Vec<ExportPart<'_>> = (names.iter().zip(exported))
        .map(|(name, model)| ExportPart {
            name,
            body: &model.body,
            supports: Some(&model.supports),
        })
        .collect();
    let name = path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned());
    match write(path, &parts) {
        Ok(()) => Outcome::Written {
            name,
            undrilled: (names.iter().zip(exported))
                .filter(|(_, model)| model.holes_left_out)
                .map(|(name, _)| name.clone())
                .collect(),
        },
        Err(error) => {
            let causes: Vec<String> = anyhow::Error::from(error)
                .chain()
                .map(ToString::to_string)
                .collect();
            Outcome::Failed(causes.join(": "))
        }
    }
}

/// The file the user named, `.3mf` unless they asked for an STL.
#[cfg(not(target_arch = "wasm32"))]
fn ask_destination(
    _window: &mut Window,
    stem: &str,
    then: impl FnOnce(&mut Window<'_>, PathBuf) + 'static,
) {
    let dialog = rfd::FileDialog::new()
        .add_filter(tr!("filter-3mf"), &["3mf"])
        .add_filter(tr!("filter-stl"), &["stl"])
        .set_file_name(format!("{stem}.3mf"));
    crate::dialogs::show(
        move || dialog.save_file(),
        move |window, path| match MeshFormat::for_path(&path) {
            Ok(_) => then(window, path),
            Err(_) => then(window, path.with_extension("3mf")),
        },
    );
}

/// A browser asks where a download goes itself, so the file is only named.
#[cfg(target_arch = "wasm32")]
fn ask_destination(
    window: &mut Window,
    stem: &str,
    then: impl FnOnce(&mut Window<'_>, PathBuf) + 'static,
) {
    then(window, PathBuf::from(format!("{stem}.3mf")));
}

#[cfg(not(target_arch = "wasm32"))]
fn write(path: &Path, parts: &[ExportPart<'_>]) -> Result<(), MeshIoError> {
    let format = MeshFormat::for_path(path)?;
    core_pipeline::replace_file(path, |sink| {
        core_mesh_io::write_mesh(format, parts, sink).map_err(std::io::Error::other)
    })
    .map_err(|source| MeshIoError::Write { source })
}

#[cfg(target_arch = "wasm32")]
fn write(path: &Path, parts: &[ExportPart<'_>]) -> Result<(), MeshIoError> {
    let format = MeshFormat::for_path(path)?;
    let bytes = core_mesh_io::mesh_bytes(format, parts)?;
    let name = path.to_string_lossy();
    crate::web::files::download(&name, &bytes).map_err(|error| MeshIoError::Write {
        source: crate::web::opfs::failed(error),
    })
}
