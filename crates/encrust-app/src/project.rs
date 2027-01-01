//! The `.encrust` project file as the window handles it: the dialogs, and whether the
//! plate in hand matches the file it came from.
//!
//! The format itself — the manifest, the mesh blobs and their (de)serialisation — is
//! `core_engine::project`. What the window converts to and from it is `state`.

pub mod inserted;
pub mod state;
pub mod writing;

use std::path::PathBuf;

use anyhow::Context as _;
use core_engine::project::{EXTENSION, Project, digest, load, newer_at, read_from};

use crate::files::{self, Handed, Wanted};
use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::frame_view;
use crate::recent::picture;
use crate::scene::Scene;
use crate::status::Status;
use crate::ui::theme::layout::project::UNSAVED_W;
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
    /// The plate being written, off the drawing thread.
    writing: Option<writing::Writing>,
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

    /// The file name the plate is being written under, while it is.
    pub fn writing(&self) -> Option<String> {
        let path = &self.writing.as_ref()?.path;
        Some(path.file_name()?.to_string_lossy().into_owned())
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
/// settings; the plate it replaces in front keeps its own (ADR 0498).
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
    frame_view(&window.doc.scene, &window.doc.plate, window.view);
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
pub fn save_open(window: &mut Window) {
    save_open_then(window, None);
}

/// Asks for a name and writes the plate under it.
pub fn save_dialog(window: &mut Window) {
    save_dialog_then(window, None);
}

/// Saves as `save_open` does, `then` waiting for the plate to be on disk; a dialog the user
/// backed out of writes nothing, and `then` goes with it. One asked for while a write runs
/// writes again to the same file once that one is on disk.
fn save_open_then(window: &mut Window, then: Option<Asking>) {
    if let Some(writing) = &window.doc.project.writing {
        let path = writing
            .again
            .clone()
            .unwrap_or_else(|| writing.path.clone());
        return writing::start_or_queue(window, path, then);
    }
    let Some(path) = window.doc.project.path.clone() else {
        return save_dialog_then(window, then);
    };
    match newer_at(&path) {
        Some(release) => {
            window.machine.status = Status::Info(tr!(
                "project-save-newer",
                path = path.display().to_string(),
                release = release
            ));
            save_dialog_then(window, then);
        }
        None => writing::start_or_queue(window, path, then),
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn save_dialog_then(_window: &mut Window, then: Option<Asking>) {
    let dialog = rfd::FileDialog::new()
        .add_filter(tr!("filter-project"), &[EXTENSION])
        .set_file_name(format!("plate.{EXTENSION}"));
    crate::dialogs::show(
        move || dialog.save_file(),
        move |window, path| writing::start_or_queue(window, with_extension(path), then),
    );
}

/// A browser asks where to put a download itself, so the project goes out under the name
/// it came in with.
#[cfg(target_arch = "wasm32")]
fn save_dialog_then(window: &mut Window, then: Option<Asking>) {
    let name = window
        .doc
        .project
        .path
        .clone()
        .unwrap_or_else(|| PathBuf::from(format!("plate.{EXTENSION}")));
    writing::start_or_queue(window, name, then);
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
    if ui.ctx().input(|input| input.viewport().close_requested()) {
        if !hold_open(window) {
            return;
        }
        ui.ctx()
            .send_viewport_cmd(egui::ViewportCommand::CancelClose);
    }
    if let Some(asking) = window.doc.project.saving.take() {
        save_open_then(window, Some(asking));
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
        ui.set_max_width(crate::ui::dialog_width(ui.ctx(), UNSAVED_W));
        ui.label(tr!("project-unsaved"));
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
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

/// Answers the question about unsaved work with its first button, writing to `path`.
#[cfg(test)]
pub fn save_and_go_on(window: &mut Window, path: PathBuf) {
    window.doc.project.path = Some(path);
    let asked = window.doc.project.asking.take();
    save_open_then(window, asked);
}

/// Whether a question about unsaved work stands, or a save it was answered with still runs.
pub fn is_asking(window: &Window) -> bool {
    let project = &window.doc.project;
    let saved_first = (project.writing.as_ref()).is_some_and(|writing| writing.then.is_some());
    project.asking.is_some() || project.saving.is_some() || saved_first
}

/// Whether work nobody has written down holds the window open, which then asks what to do
/// about it, or closes by itself once the file being written is on disk.
pub fn hold_open(window: &mut Window) -> bool {
    if window.doc.project.closing {
        return false;
    }
    // The question holds the window open for as long as it stands: every close asked for
    // under it is cancelled again, not only the first.
    let waiting = is_asking(window);
    if window.doc.project.writing.is_none() && !waiting && !is_dirty(window) {
        return false;
    }
    // A file half written is no file: the window closes once it is on disk.
    match window.doc.project.writing.as_mut() {
        Some(writing) => writing.then = Some(Asking::Close),
        None => _ = window.doc.project.asking.get_or_insert(Asking::Close),
    }
    true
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
