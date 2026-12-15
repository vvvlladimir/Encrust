//! The `.encrust` project file as the window handles it: the dialogs, and whether the
//! plate in hand matches the file it came from.
//!
//! The format itself — the manifest, the mesh blobs and their (de)serialisation — is
//! `core_engine::project`. What the window converts to and from it is `state`.

pub mod inserted;
pub mod state;

use std::path::PathBuf;

use anyhow::Context as _;
use core_engine::project::{EXTENSION, Project, ProjectError, digest, load, newer_at, read_from};

use crate::files::{self, Handed, Wanted};
use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::frame_view;
use crate::recent::picture;
use crate::scene::Scene;
use crate::status::Status;
use crate::undo::History;

/// The project file the window has open, so that Save knows where to write and the title
/// strip knows what to call the plate.
#[derive(Debug, Default)]
pub struct Opened {
    /// In a browser, where nothing has a path, the name it was last opened or saved under.
    pub path: Option<PathBuf>,
    /// The digest of the plate as it was last written or read, or `None` for a plate that
    /// has never been either. Unsaved work is this not matching the plate in hand.
    saved: Option<u64>,
    /// What the window is waiting to be told about work that is not saved, or `None`
    /// when it has asked nothing.
    asking: Option<Asking>,
    /// The answer was to save first, and the dialog that asks where runs on the next
    /// frame: a modal of our own is still on screen on this one.
    saving: Option<Asking>,
    /// The answer was to close anyway, so the next close request is not questioned again.
    closing: bool,
}

/// What the window is about to do to a plate nobody has written down.
#[derive(Debug)]
enum Asking {
    Close,
    NewProject,
    /// Open this project in the plate's place, dropped or picked.
    Open(Handed),
}

impl Asking {
    /// The button that saves first, then goes on.
    fn save_and(&self) -> String {
        match self {
            Self::Close => tr!("project-save-and-close"),
            Self::NewProject => tr!("project-save-and-new"),
            Self::Open(_) => tr!("project-save-and-open"),
        }
    }

    /// The button that goes on and lets the changes go.
    fn without_saving(&self) -> String {
        match self {
            Self::Close => tr!("project-close-without-saving"),
            Self::NewProject => tr!("project-new-without-saving"),
            Self::Open(_) => tr!("project-open-without-saving"),
        }
    }
}

impl Opened {
    /// What the Models heading calls the plate: the file's own name, or nothing at all for a
    /// plate that has never been saved.
    pub fn name(&self) -> Option<&str> {
        self.path.as_ref()?.file_stem()?.to_str()
    }
}

/// Starts a project from nothing, asking first about work that is not written down.
pub fn new_project(window: &mut Window) {
    if is_dirty(window) {
        window.doc.project.asking = Some(Asking::NewProject);
        return;
    }
    clear(window);
}

/// Adds an empty plate on the printer and resin in hand, which starts from their print
/// settings; the plate it replaces in front keeps its own (ADR 0497).
pub fn new_plate(window: &mut Window) {
    window.doc.scene.add_plate();
    crate::profiles::follow_plate(window);
}

/// Takes everything off the plate and forgets which file it came from. The chosen
/// profiles and the tools' own numbers stay; the print settings go back to the profiles'.
pub fn clear(window: &mut Window) {
    crate::prepare::forget(window.tools);
    window.doc.scene = Scene::default();
    window.machine.slicing.take_profile_settings();
    window.doc.history = History::default();
    window.doc.project.path = None;
    window.doc.project.saved = Some(digest(&captured(window).manifest));
    window.machine.status = Status::Info(tr!("action-new-project"));
}

/// Asks for a project and opens it.
pub fn open_dialog(window: &mut Window) {
    if let Some(file) = files::pick(Wanted::Project) {
        open(window, &file);
    }
}

/// Opens a project in place of the plate, asking first about models on it that are not
/// written down.
pub fn open(window: &mut Window, file: &Handed) {
    if !window.doc.scene.is_empty() && is_dirty(window) {
        window.doc.project.asking = Some(Asking::Open(file.clone()));
        return;
    }
    open_now(window, file);
}

/// Opens a project over whatever the window was holding.
fn open_now(window: &mut Window, file: &Handed) {
    let Some(preview) = read_in(window, file) else {
        return;
    };
    let path = file.path().to_path_buf();
    remember(window, &path, preview);
    window.doc.project.path = Some(path);
    window.doc.project.saved = Some(digest(&captured(window).manifest));
}

/// Puts the plate of `file` in place of the one in hand, the undo history with it. Answers
/// the file's picture, or `None` when it would not read.
fn read_in(window: &mut Window, file: &Handed) -> Option<Option<Vec<u8>>> {
    let path = file.path().to_path_buf();
    let read = match file {
        Handed::Path(path) => load(path),
        Handed::Bytes { bytes, .. } => read_from(std::io::Cursor::new(&bytes[..])),
    };
    let read = read
        .map_err(anyhow::Error::new)
        .with_context(|| tr!("project-cannot-open", path = path.display().to_string()));
    let mut project = window.machine.status.report(
        &tr!("status-opened", path = path.display().to_string()),
        read,
    )?;
    let preview = project.preview.take();
    // Before the plate is applied, so a note or failure of what follows stands over it.
    if let Some(release) = project.manifest.newer_release() {
        window.machine.status = Status::Info(tr!(
            "project-opened-newer",
            path = path.display().to_string(),
            release = release
        ));
    }

    let printer_before = window.machine.slicing.printer_id.clone();
    let not_here = state::apply(
        project,
        state::CapturedMut {
            scene: &mut window.doc.scene,
            slicing: &mut window.machine.slicing,
            tools: window.tools,
        },
    );
    if window.machine.slicing.printer_id != printer_before {
        crate::profiles::plate_follows_printer(window);
    }
    if let Some(note) = not_here.note() {
        window.machine.status = Status::Info(tr!(
            "project-opened-note",
            path = path.display().to_string(),
            note = note
        ));
    }
    window
        .tools
        .supports
        .start_automatic_unless_chosen(&window.doc.scene, &window.machine.slicing.catalogue);
    follow_profiles(window);
    crate::prepare::forget(window.tools);
    window.doc.history = History::default();
    frame_view(
        &window.doc.scene,
        &window.doc.plate,
        &mut window.view.camera,
    );
    Some(preview)
}

/// Links the groups an older file names no profile for and brings up those nothing stands in,
/// before the plate counts as read; says which groups still stand to a profile saved since.
fn follow_profiles(window: &mut Window) {
    let catalogue = &window.machine.slicing.catalogue;
    let supports = &mut window.tools.supports;
    if let Err(error) = supports.follow_catalogue(catalogue, &mut window.doc.scene) {
        window.machine.status = Status::failed(&error.into());
        return;
    }
    let behind = supports.behind_held(catalogue, &window.doc.scene);
    if !behind.is_empty() {
        let names = behind.join(", ");
        window.machine.status = Status::Info(tr!("project-supports-behind", names = names));
    }
}

/// Opens the recovery copy at `copy` as the unsaved plate it was, under the project file it
/// `belonged` to, so Save writes there and closing asks first. Answers whether it read.
pub fn recover(window: &mut Window, copy: &std::path::Path, belonged: Option<PathBuf>) -> bool {
    if read_in(window, &Handed::Path(copy.to_path_buf())).is_none() {
        return false;
    }
    window.doc.project.path = belonged;
    window.doc.project.saved = None;
    window.machine.status = Status::Info(tr!("project-recovered"));
    true
}

/// The plate as a project, with its digest, while it holds models its file does not have
/// as they stand; `None` for an empty plate or one that matches its file.
pub fn unsaved(window: &Window) -> Option<(Project, u64)> {
    if window.doc.scene.is_empty() {
        return None;
    }
    let project = captured(window);
    let digest = digest(&project.manifest);
    (window.doc.project.saved != Some(digest)).then_some((project, digest))
}

/// Writes over the file the plate came from, or asks for a name when it came from none or
/// from a newer Encrust, whose file would lose what this one does not know.
/// Answers whether the plate is on disk afterwards.
pub fn save_open(window: &mut Window) -> bool {
    let Some(path) = window.doc.project.path.clone() else {
        return save_dialog(window);
    };
    match newer_at(&path) {
        Some(release) => {
            window.machine.status = Status::Info(tr!(
                "project-save-newer",
                path = path.display().to_string(),
                release = release
            ));
            save_dialog(window)
        }
        None => write(window, path),
    }
}

/// Asks for a name and writes the plate under it. Answers whether it was written: a
/// dialog the user backed out of writes nothing.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_dialog(window: &mut Window) -> bool {
    let Some(path) = rfd::FileDialog::new()
        .add_filter(tr!("filter-project"), &[EXTENSION])
        .set_file_name(format!("plate.{EXTENSION}"))
        .save_file()
    else {
        return false;
    };
    write(window, with_extension(path))
}

/// A browser asks where to put a download itself, so the project goes out under the name
/// it came in with.
#[cfg(target_arch = "wasm32")]
pub fn save_dialog(window: &mut Window) -> bool {
    let name = window
        .doc
        .project
        .path
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("plate.{EXTENSION}")));
    write(window, name)
}

/// Puts the project first in the recent list, pictured by `preview` when it has one and
/// as its plate stands now otherwise.
fn remember(window: &mut Window, path: &std::path::Path, preview: Option<Vec<u8>>) {
    let recent = &mut window.machine.recent;
    recent.note(path, crate::updates::now_s());
    match preview {
        Some(png) => picture::keep_png(recent, path, png),
        None => picture::keep(recent, path, picture::of_plate(&window.doc.scene)),
    }
}

fn write(window: &mut Window, path: PathBuf) -> bool {
    let mut project = captured(window);
    let digest = digest(&project.manifest);
    let written = picture::png(&picture::of_plate(&window.doc.scene))
        .map_err(anyhow::Error::new)
        .context(tr!("project-cannot-draw"))
        .and_then(|preview| {
            project.preview = preview;
            store(&path, &project).map_err(anyhow::Error::new)
        })
        .with_context(|| tr!("project-cannot-write", path = path.display().to_string()));
    let saved = window
        .machine
        .status
        .report(
            &tr!("status-saved", name = path.display().to_string()),
            written,
        )
        .is_some();
    if saved {
        remember(window, &path, project.preview);
        window.doc.project.path = Some(path);
        window.doc.project.saved = Some(digest);
    }
    saved
}

#[cfg(not(target_arch = "wasm32"))]
fn store(path: &std::path::Path, project: &Project) -> Result<(), ProjectError> {
    core_engine::project::save(path, project)
}

/// Written whole in memory and handed to the user as a download.
#[cfg(target_arch = "wasm32")]
fn store(path: &std::path::Path, project: &Project) -> Result<(), ProjectError> {
    let mut sink = std::io::Cursor::new(Vec::new());
    core_engine::project::write_to(&mut sink, project)?;
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    crate::web::files::download(&name, sink.get_ref())
        .map_err(|error| ProjectError::Io(crate::web::opfs::failed(error)))
}

/// The plate as a project, which is both what gets written and what gets hashed.
pub(crate) fn captured(window: &Window) -> Project {
    state::capture(state::Captured {
        scene: &window.doc.scene,
        slicing: &window.machine.slicing,
        tools: window.tools,
    })
}

/// The models on `plate` alone as a project of one plate; `None` gives none.
pub(crate) fn captured_plate(window: &Window, plate: Option<u32>) -> Project {
    let captured = state::Captured {
        scene: &window.doc.scene,
        slicing: &window.machine.slicing,
        tools: window.tools,
    };
    state::capture_plate(captured, plate)
}

/// The empty plate the window opens on counts as saved: closing it again asks nothing.
pub fn mark_saved(window: &mut Window) {
    window.doc.project.saved = Some(digest(&captured(window).manifest));
}

/// Whether the plate has moved since it was last written or read.
fn is_dirty(window: &Window) -> bool {
    window.doc.project.saved != Some(digest(&captured(window).manifest))
}

/// Holds the window open when there is work in it nobody has written down, and asks what
/// to do about it — on the way out, and on the way to a new project. Nothing is asked of
/// a plate that matches its file.
pub fn guard_close(ui: &egui::Ui, window: &mut Window) {
    if window.doc.project.closing {
        return;
    }
    // The question holds the window open for as long as it stands: every close asked for
    // under it is cancelled again, not only the first.
    let waiting = window.doc.project.asking.is_some() || window.doc.project.saving.is_some();
    if ui.ctx().input(|input| input.viewport().close_requested()) {
        if !waiting && !is_dirty(window) {
            return;
        }
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
        window.doc.project.asking.get_or_insert(Asking::Close);
    }
    // A dialog the user backed out of writes nothing, and the plate stays as it is with it.
    if let Some(asking) = window.doc.project.saving.take() {
        if save_open(window) {
            go_on(ui.ctx(), window, asking);
        }
        return;
    }
    let Some((save_and, without_saving)) = window
        .doc
        .project
        .asking
        .as_ref()
        .map(|asking| (asking.save_and(), asking.without_saving()))
    else {
        return;
    };

    let mut answered = None;
    egui::Modal::new(egui::Id::new("unsaved")).show(ui.ctx(), |ui| {
        ui.label(tr!("project-unsaved"));
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui.button(save_and).clicked() {
                // Where to write is asked on the next frame, once this modal is gone:
                // a file dialog opened from under it never comes back.
                window.doc.project.saving = window.doc.project.asking.take();
                ui.ctx().request_repaint();
            }
            if ui.button(without_saving).clicked() {
                answered = window.doc.project.asking.take();
            }
            if ui.button(tr!("project-keep-working")).clicked() {
                window.doc.project.asking = None;
                window.machine.updates.cancel_restart();
            }
        });
    });
    if let Some(asking) = answered {
        go_on(ui.ctx(), window, asking);
    }
}

/// Does what the plate was held back from: closes the window, empties it, or opens a
/// project in its place.
fn go_on(ctx: &egui::Context, window: &mut Window, asking: Asking) {
    match asking {
        Asking::Close => {
            window.doc.project.closing = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        Asking::NewProject => clear(window),
        Asking::Open(file) => open_now(window, &file),
    }
}

/// A label that starts a button, from a verb that starts a sentence.
/// A name typed without the extension is still a project file; a dialog that already
/// applied it is left alone.
#[cfg(not(target_arch = "wasm32"))]
fn with_extension(path: PathBuf) -> PathBuf {
    if path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(EXTENSION))
    {
        path
    } else {
        path.with_extension(EXTENSION)
    }
}

#[cfg(test)]
mod tests;
