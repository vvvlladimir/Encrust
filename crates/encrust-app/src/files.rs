//! Files the user hands the window, and how it asks for them.
//!
//! At the desk a file is a path; in a browser nothing has one, and a file is its bytes. There and
//! on macOS a dialog answers on a later frame, through [`arrived`].

use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::i18n::tr;
use crate::state::Machine;
use crate::status::Status;
use core_format::ReadSeek;

/// Hands `path` to the program the system opens it with: a folder to the file manager, a
/// file to the app its kind belongs to.
#[cfg(not(target_arch = "wasm32"))]
pub fn open_with_system(path: &Path) -> io::Result<()> {
    let opener = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    std::process::Command::new(opener)
        .arg(path)
        .spawn()
        .map(drop)
}

/// A file given to the window by a dialog or a drop.
#[derive(Debug, Clone)]
pub enum Handed {
    /// On disk, with whatever it refers to beside it.
    Path(PathBuf),
    /// Its bytes and the name it was picked under, with the files picked together with it:
    /// a model's materials and textures.
    Bytes {
        name: PathBuf,
        bytes: Arc<[u8]>,
        beside: Arc<[(String, Arc<[u8]>)]>,
    },
}

impl Handed {
    /// The file on its own, with nothing picked beside it.
    pub fn bytes(name: impl Into<PathBuf>, bytes: Arc<[u8]>) -> Self {
        Self::Bytes {
            name: name.into(),
            bytes,
            beside: Arc::new([]),
        }
    }

    /// What the file is called: its path, or the name it was picked under.
    pub fn path(&self) -> &Path {
        match self {
            Self::Path(path) => path,
            Self::Bytes { name, .. } => name,
        }
    }

    /// The file, open to read from the start.
    pub fn reader(&self) -> io::Result<Box<dyn ReadSeek + Send>> {
        Ok(match self {
            Self::Path(path) => Box::new(io::BufReader::new(std::fs::File::open(path)?)),
            Self::Bytes { bytes, .. } => Box::new(Cursor::new(Arc::clone(bytes))),
        })
    }

    pub fn text(&self) -> io::Result<String> {
        let mut text = String::new();
        self.reader()?.read_to_string(&mut text)?;
        Ok(text)
    }

    /// A file picked with this one, by the name the model refers to it under. Only the
    /// last part of that name counts: a browser hands over files, not folders.
    pub fn beside(&self, reference: &str) -> Option<Vec<u8>> {
        let Self::Bytes { beside, .. } = self else {
            return None;
        };
        let wanted = Path::new(reference).file_name()?;
        beside
            .iter()
            .find(|(name, _)| Path::new(name).file_name() == Some(wanted))
            .map(|(_, bytes)| bytes.to_vec())
    }
}

/// A resin's own file: ours, or one another program exported.
const RESIN_FILES: [&str; 1 + printer_profiles::ForeignResin::EXTENSIONS.len()] =
    joined(["toml"], printer_profiles::ForeignResin::EXTENSIONS);

/// What a resin is taken from: its own file, or any sliced file a reader claims.
const RESIN_SOURCES: [&str; RESIN_FILES.len() + core_pipeline::SLICED_EXTENSIONS.len()] =
    joined(RESIN_FILES, core_pipeline::SLICED_EXTENSIONS);

/// What a dialog is asking for, which is also where its answer goes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Wanted {
    Model,
    /// Either, picked from one dialog: what the user has on an empty plate is a file, not
    /// a decision about which kind of file it is.
    ModelOrProject,
    Project,
    /// A machine kept and put under the plate, from the File menu.
    PrinterProfile,
    /// A resin kept on the machine in hand and printed with, from the File menu.
    ResinProfile,
    /// A greyscale picture the Relief tool presses in.
    ReliefPicture,
    /// A profile taken into the catalogue from the Settings or the Machine and resin window.
    Profile(printer_profiles::Kind),
}

impl Wanted {
    /// The filters a dialog shows, each its name and the extensions under it. The first is
    /// the one the dialog opens on, so it is the widest.
    pub fn filters(self) -> Vec<(String, &'static [&'static str])> {
        match self {
            Self::Model => vec![
                (tr!("filter-model"), &MODELS),
                (tr!("filter-mesh"), &MESHES),
                (tr!("filter-sliced"), &core_pipeline::SLICED_EXTENSIONS),
            ],
            Self::ModelOrProject => vec![
                (tr!("filter-model-or-project"), &OPENABLE),
                (tr!("filter-mesh"), &MESHES),
                (tr!("filter-sliced"), &core_pipeline::SLICED_EXTENSIONS),
                (tr!("filter-project"), &PROJECTS),
            ],
            Self::Project => vec![(tr!("filter-project"), &PROJECTS)],
            Self::PrinterProfile => vec![(tr!("filter-printer-profile"), &["toml"])],
            Self::ResinProfile | Self::Profile(printer_profiles::Kind::Resin) => {
                vec![(tr!("filter-resin"), &RESIN_SOURCES)]
            }
            Self::ReliefPicture => vec![(tr!("filter-picture"), &PICTURES)],
            Self::Profile(_) => vec![(tr!("filter-profile"), &["toml"])],
        }
    }

    /// Every extension the dialog lets through, which is the widest of its filters.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(
            dead_code,
            reason = "only a browser filters a pick by extension itself"
        )
    )]
    pub fn extensions(self) -> &'static [&'static str] {
        self.filters()
            .first()
            .map_or(&[][..], |(_, extensions)| extensions)
    }

    /// Whether `path` is one of the files this dialog asked for.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(
            dead_code,
            reason = "only a browser filters a pick by extension itself"
        )
    )]
    pub fn takes(self, path: &Path) -> bool {
        has_extension(path, self.extensions())
    }

    /// Whether a pick brings the files beside it: a mesh opens with its materials and its
    /// textures, and several meshes open at once.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(dead_code, reason = "only a browser picks several files for one model")
    )]
    pub fn takes_several(self) -> bool {
        matches!(self, Self::Model | Self::ModelOrProject)
    }

    /// What a file input lets through: the extensions and those of the siblings, or empty,
    /// which is every file, where the browser does not filter by extension.
    #[cfg_attr(
        not(target_arch = "wasm32"),
        allow(dead_code, reason = "only a browser has a file input")
    )]
    pub fn accept(self, by_extension: bool) -> String {
        if !by_extension {
            return String::new();
        }
        let siblings: &[&str] = if self.takes_several() { &SIBLINGS } else { &[] };
        self.extensions()
            .iter()
            .chain(siblings)
            .map(|extension| format!(".{extension}"))
            .collect::<Vec<_>>()
            .join(",")
    }
}

/// Whether a browser's file input filters by extension. WebKit on iOS greys out files the
/// list names (webkit.org/b/190982); an iPad says it is a Mac, and no Mac has a touch screen.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only a browser has a file input")
)]
pub fn filters_by_extension(user_agent: &str, touch_points: u32) -> bool {
    let apple = ["iPhone", "iPad", "Macintosh"];
    touch_points <= 1 || !apple.iter().any(|device| user_agent.contains(device))
}

/// The meshes a model is read from.
pub const MESHES: [&str; 3] = core_mesh_io::MESH_EXTENSIONS;

/// The pictures a relief is pressed from: what the window can decode.
pub const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "bmp", "tga"];

/// The project file, which is the one thing the window writes and reads back whole.
pub const PROJECTS: [&str; 1] = [core_engine::project::EXTENSION];

/// What a model is read from: a mesh, or a sliced file built back into one (ADR 0294).
pub const MODELS: [&str; MESHES.len() + core_pipeline::SLICED_EXTENSIONS.len()] =
    joined(MESHES, core_pipeline::SLICED_EXTENSIONS);

/// What the plate can be filled from in one dialog: a model or a project.
pub const OPENABLE: [&str; MODELS.len() + PROJECTS.len()] = joined(MODELS, PROJECTS);

/// `a` then `b` as one list, for the lists above.
const fn joined<const A: usize, const B: usize, const N: usize>(
    a: [&'static str; A],
    b: [&'static str; B],
) -> [&'static str; N] {
    assert!(A + B == N, "the joined list holds both");
    let mut out = [""; N];
    let mut i = 0;
    while i < A {
        out[i] = a[i];
        i += 1;
    }
    while i < N {
        out[i] = b[i - A];
        i += 1;
    }
    out
}

/// Whether `path` ends in one of `extensions`, whatever case it was written in.
pub fn has_extension(path: &Path, extensions: &[&str]) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| {
            extensions
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        })
}

/// The file's own name, extension and all, as a message names it; the whole path when it
/// has none.
pub fn file_name(path: &Path) -> String {
    path.file_name().map_or_else(
        || path.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// What a mesh refers to and is read with: an `.obj`'s materials and its textures.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only a browser hands over bytes, and only later")
)]
pub const SIBLINGS: [&str; 6] = ["mtl", "png", "jpg", "jpeg", "bmp", "tga"];

/// Something a browser's dialog or download came back with, or a file macOS handed over.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(
        dead_code,
        reason = "beyond a browser, only macOS hands over files, and only paths"
    )
)]
#[derive(Debug)]
pub enum Arrived {
    File(Wanted, Handed),
    /// Dropped on the window, to be opened by what it is.
    Dropped(Handed),
    /// Files macOS asked the window to open at once.
    #[cfg(target_os = "macos")]
    Together(Vec<PathBuf>),
    Failed(String),
}

/// Files handed over at once, as the window opens them: each mesh with the files that
/// sit beside it in its own folder, and anything else on its own.
#[cfg_attr(
    not(target_arch = "wasm32"),
    allow(dead_code, reason = "only a browser hands over bytes, and only later")
)]
pub fn together(files: Vec<(String, Arc<[u8]>)>) -> Vec<Handed> {
    let is = |name: &str, extensions: &[&str]| has_extension(Path::new(name), extensions);
    let (siblings, rest): (Vec<_>, Vec<_>) =
        files.into_iter().partition(|(name, _)| is(name, &SIBLINGS));
    rest.into_iter()
        .map(|(name, bytes)| Handed::Bytes {
            beside: if is(&name, &MESHES) {
                in_folder_of(&name, &siblings)
            } else {
                Arc::new([])
            },
            name: PathBuf::from(name),
            bytes,
        })
        .collect()
}

/// The siblings in the same folder as `mesh`, so two models dropped together each keep
/// their own `material.mtl`.
fn in_folder_of(mesh: &str, siblings: &[(String, Arc<[u8]>)]) -> Arc<[(String, Arc<[u8]>)]> {
    let folder = Path::new(mesh).parent();
    siblings
        .iter()
        .filter(|(name, _)| Path::new(name).parent() == folder)
        .cloned()
        .collect()
}

/// Asks for a file. On Windows and Linux the answer is returned; on macOS and in a browser it is
/// `None`, and the file is in [`arrived`] once the user has chosen it.
#[cfg(not(target_arch = "wasm32"))]
pub fn pick(wanted: Wanted) -> Option<Handed> {
    let mut dialog = rfd::FileDialog::new();
    for (name, extensions) in wanted.filters() {
        dialog = dialog.add_filter(name, extensions);
    }
    #[cfg(target_os = "macos")]
    {
        crate::dialogs::show(
            move || dialog.pick_file(),
            move |_, path| crate::system_open::hand(wanted, path),
        );
        None
    }
    #[cfg(not(target_os = "macos"))]
    {
        dialog.pick_file().map(Handed::Path)
    }
}

#[cfg(target_arch = "wasm32")]
pub fn pick(wanted: Wanted) -> Option<Handed> {
    crate::web::files::pick(wanted);
    None
}

/// Asks where `text` goes, offering `name`, writes it there and says so.
#[cfg(not(target_arch = "wasm32"))]
pub fn save_text(_machine: &mut Machine, name: &str, wanted: Wanted, text: &str) {
    use anyhow::Context as _;

    let mut dialog = rfd::FileDialog::new().set_file_name(name);
    for (filter, extensions) in wanted.filters() {
        dialog = dialog.add_filter(filter, extensions);
    }
    let text = text.to_owned();
    crate::dialogs::show(
        move || dialog.save_file(),
        move |window, path| {
            let path_shown = path.display().to_string();
            let written = core_pipeline::replace_with(&path, &text)
                .with_context(|| tr!("error-cannot-write", path = path_shown.clone()));
            window.machine.status = exported(path_shown, written);
        },
    );
}

/// A browser asks where a download goes itself, so the file is only named.
#[cfg(target_arch = "wasm32")]
pub fn save_text(machine: &mut Machine, name: &str, _wanted: Wanted, text: &str) {
    use anyhow::Context as _;

    let handed = crate::web::files::download(name, text.as_bytes())
        .map_err(|error| anyhow::Error::new(crate::web::opfs::failed(error)))
        .with_context(|| tr!("error-cannot-hand-over", name = name.to_owned()));
    machine.status = exported(name.to_owned(), handed);
}

fn exported(path: String, written: anyhow::Result<()>) -> Status {
    match written {
        Ok(()) => Status::Info(tr!("status-exported", path = path)),
        Err(error) => Status::failed(&error),
    }
}

/// The files made and waiting for a press to be shared: a browser's on a touch screen alone.
pub fn ready() -> Vec<String> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::ready::names()
    }
    #[cfg(not(target_arch = "wasm32"))]
    {
        Vec::new()
    }
}

/// Opens the system's sheet with the files that are [`ready`].
pub fn share_ready() {
    #[cfg(target_arch = "wasm32")]
    crate::web::ready::share();
}

/// Downloads the files that are [`ready`], for a device whose sheet has no way to save them.
pub fn download_ready() {
    #[cfg(target_arch = "wasm32")]
    crate::web::ready::download();
}

/// Lets go of the files that are [`ready`], unshared.
pub fn put_ready_away() {
    #[cfg(target_arch = "wasm32")]
    crate::web::ready::put_away();
}

/// What a browser's dialogs and downloads came back with since the last frame, or on macOS its
/// dialogs and the files the system asked the window to open. Elsewhere a dialog answers at once.
pub fn arrived() -> Vec<Arrived> {
    #[cfg(target_arch = "wasm32")]
    {
        crate::web::files::arrived()
    }
    #[cfg(target_os = "macos")]
    {
        crate::system_open::taken()
    }
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos")))]
    {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_dialog_opens_a_model_a_sliced_file_and_a_project() {
        let wanted = Wanted::ModelOrProject;
        assert!(wanted.takes(Path::new("boat.STL")), "any case of a mesh");
        assert!(wanted.takes(Path::new("plate.encrust")));
        assert!(
            wanted.takes(Path::new("plate.goo")),
            "built back into a model"
        );
        assert!(!wanted.takes(Path::new("notes.txt")));
        let names: Vec<String> = wanted.filters().into_iter().map(|(name, _)| name).collect();
        assert_eq!(
            names,
            ["Model or project", "Mesh", "Sliced file", "Encrust project"]
        );
    }

    #[test]
    fn every_container_a_reader_claims_opens_as_a_model() {
        for extension in core_pipeline::SLICED_EXTENSIONS {
            let name = format!("plate.{extension}");
            assert!(Wanted::Model.takes(Path::new(&name)), "{name}");
            assert!(
                core_pipeline::reads_sliced_file(Path::new(&name)),
                "{name} is offered, so a reader must claim it"
            );
        }
    }

    #[test]
    fn every_container_a_reader_claims_gives_its_resin() {
        for extension in core_pipeline::SLICED_EXTENSIONS {
            let name = format!("resin.{extension}");
            assert!(Wanted::ResinProfile.takes(Path::new(&name)), "{name}");
        }
        for name in ["resin.toml", "resin.cfgx", "resin.ini"] {
            assert!(Wanted::ResinProfile.takes(Path::new(name)), "{name}");
        }
    }

    #[test]
    fn a_file_input_names_every_extension_only_where_the_browser_filters_by_it() {
        let listed = Wanted::Model.accept(true);
        for extension in [".stl", ".goo", ".mtl"] {
            assert!(listed.split(',').any(|one| one == extension), "{extension}");
        }
        assert_eq!(Wanted::Project.accept(true), ".encrust");
        assert_eq!(Wanted::Model.accept(false), "");
    }

    #[test]
    fn an_ipad_is_told_from_a_mac_by_its_touch_screen() {
        let mac = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15";
        let iphone = "Mozilla/5.0 (iPhone; CPU iPhone OS 18_7 like Mac OS X)";
        let android = "Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36";
        assert!(filters_by_extension(mac, 0), "a Mac");
        assert!(!filters_by_extension(mac, 5), "an iPad");
        assert!(!filters_by_extension(iphone, 5));
        assert!(filters_by_extension(android, 5));
    }

    #[test]
    fn a_picked_file_reads_back_its_own_bytes() {
        let handed = Handed::bytes("cube.stl", Arc::from(&b"solid cube"[..]));
        assert_eq!(handed.path(), Path::new("cube.stl"));
        assert_eq!(handed.text().expect("bytes read"), "solid cube");
    }

    #[test]
    fn a_sibling_is_found_by_the_last_part_of_the_name_the_model_uses() {
        let handed = Handed::Bytes {
            name: PathBuf::from("boat.obj"),
            bytes: Arc::from(&b""[..]),
            beside: Arc::new([("hull.png".to_owned(), Arc::from(&b"png"[..]))]),
        };
        assert_eq!(handed.beside("textures/hull.png"), Some(b"png".to_vec()));
        assert_eq!(handed.beside("deck.png"), None);
    }

    #[test]
    fn files_handed_together_give_each_mesh_the_others_beside_it() {
        let bytes = || Arc::from(&b""[..]);
        let handed = together(vec![
            ("boat.obj".to_owned(), bytes()),
            ("boat.MTL".to_owned(), bytes()),
            ("hull.png".to_owned(), bytes()),
            ("plate.goo".to_owned(), bytes()),
        ]);

        let names: Vec<&Path> = handed.iter().map(Handed::path).collect();
        assert_eq!(names, [Path::new("boat.obj"), Path::new("plate.goo")]);
        assert!(
            handed[0].beside("boat.mtl").is_none(),
            "names match exactly"
        );
        assert!(handed[0].beside("boat.MTL").is_some());
        assert!(handed[0].beside("hull.png").is_some());
        assert!(
            handed[1].beside("hull.png").is_none(),
            "a sliced file has nothing beside it"
        );
    }

    #[test]
    fn models_handed_together_keep_their_own_siblings_of_one_name() {
        let handed = together(vec![
            ("boat/boat.obj".to_owned(), Arc::from(&b""[..])),
            ("boat/material.mtl".to_owned(), Arc::from(&b"boat"[..])),
            ("car/car.obj".to_owned(), Arc::from(&b""[..])),
            ("car/material.mtl".to_owned(), Arc::from(&b"car"[..])),
        ]);
        assert_eq!(handed[0].beside("material.mtl"), Some(b"boat".to_vec()));
        assert_eq!(handed[1].beside("material.mtl"), Some(b"car".to_vec()));
    }
}
