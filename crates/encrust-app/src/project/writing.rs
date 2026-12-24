//! A project written off the drawing thread, so its card at the stage's foot can say so while
//! the file is written, as an export's does (ADR 0484).

use std::path::{Path, PathBuf};

use anyhow::Context as _;
use core_engine::project::{Project, ProjectError, digest};

use super::{Asking, captured, go_on, is_dirty, remember};
use crate::i18n::tr;
use crate::job::Worker;
use crate::panels::Window;
use crate::recent::picture;

/// What a write ends with: the picture the file carries.
type Written = anyhow::Result<Option<Vec<u8>>>;

/// A project being written, and what waits for it to be on disk.
#[derive(Debug)]
pub(super) struct Writing {
    job: Worker<Written>,
    pub(super) path: PathBuf,
    /// The digest of the plate as it was handed to the write.
    digest: u64,
    /// What the user asked to do once the plate is written: close, start over or open.
    pub(super) then: Option<Asking>,
    /// Where a save asked for meanwhile writes, once this file is on disk.
    pub(super) again: Option<PathBuf>,
}

/// Writes the plate as it stands now to `path` on a thread of its own, `then` waiting for it.
pub(super) fn start(window: &mut Window, path: PathBuf, then: Option<Asking>) {
    let project = captured(window);
    let digest = digest(&project.manifest);
    let parts = picture::of_plate(&window.doc.scene);
    let target = path.clone();
    let job = Worker::spawn(
        move |_, _| written(&target, project, &parts),
        || Err(anyhow::anyhow!(tr!("project-write-lost"))),
    );
    window.doc.project.writing = Some(Writing {
        job,
        path,
        digest,
        then,
        again: None,
    });
}

/// Writes the plate to `path` now, or once the write under way is on disk, a save asked for
/// meanwhile taking the place of one already waiting.
pub(super) fn start_or_queue(window: &mut Window, path: PathBuf, then: Option<Asking>) {
    match &mut window.doc.project.writing {
        Some(writing) => {
            writing.again = Some(path);
            writing.then = then.or(writing.then.take());
        }
        None => start(window, path, then),
    }
}

/// Says how a finished write went and goes on to what waited for it: a save asked for
/// meanwhile, else a plate moved while written asks again first. Answers whether one goes on.
pub fn poll(ctx: &egui::Context, window: &mut Window) -> bool {
    let Some(writing) = &mut window.doc.project.writing else {
        return false;
    };
    let Some(outcome) = writing.job.poll() else {
        return true;
    };
    let Some(Writing {
        path,
        digest,
        then,
        again,
        ..
    }) = window.doc.project.writing.take()
    else {
        return false;
    };
    let saved = tr!("status-saved", name = path.display().to_string());
    let Some(preview) = window.machine.status.report(&saved, outcome) else {
        return false;
    };
    remember(window, &path, preview);
    window.doc.project.path = Some(path);
    window.doc.project.saved = Some(digest);
    let same_file = |next: &PathBuf| window.doc.project.path.as_ref() == Some(next);
    if let Some(next) = again.filter(|next| !same_file(next) || is_dirty(window)) {
        start(window, next, then);
        return true;
    }
    match then {
        Some(then) if is_dirty(window) => window.doc.project.asking = Some(then),
        Some(then) => go_on(ctx, window, then),
        None => {}
    }
    false
}

fn written(path: &Path, mut project: Project, parts: &picture::Parts) -> Written {
    picture::png(parts)
        .map_err(anyhow::Error::new)
        .context(tr!("project-cannot-draw"))
        .and_then(|preview| {
            project.preview = preview;
            store(path, &project).map_err(anyhow::Error::new)
        })
        .with_context(|| tr!("project-cannot-write", path = path.display().to_string()))
        .map(|()| project.preview)
}

#[cfg(not(target_arch = "wasm32"))]
fn store(path: &Path, project: &Project) -> Result<(), ProjectError> {
    core_engine::project::save(path, project)
}

/// Written whole in memory and handed to the user as a download.
#[cfg(target_arch = "wasm32")]
fn store(path: &Path, project: &Project) -> Result<(), ProjectError> {
    let mut sink = std::io::Cursor::new(Vec::new());
    core_engine::project::write_to(&mut sink, project)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    crate::web::files::download(&name, sink.get_ref())
        .map_err(|error| ProjectError::Write(crate::web::opfs::failed(error)))
}
