use std::path::{Path, PathBuf};

use crate::files::MESHES;
use crate::scene::fixtures::scene_of_boxes;

use super::*;

fn paths(names: &[&str]) -> Vec<PathBuf> {
    names.iter().map(PathBuf::from).collect()
}

/// A project of the tests, saved where nothing else writes.
fn project() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../core-document/tests/fixtures/cube.encrust")
}

#[test]
fn of_files_opened_together_the_project_comes_first_and_alone() {
    let mut files = SystemFiles::default();
    files.add(paths(&["a.stl", "b.encrust", "c.goo", "d.ENCRUST"]));
    assert_eq!(files.waiting, paths(&["b.encrust", "a.stl", "c.goo"]));
    assert_eq!(files.left_out, 1, "d.ENCRUST");
}

/// Opens what waits as a frame does once no more files come.
fn open_quietly(app: &mut SlicerApp) {
    app.system_files.quiet_since = Instant::now().checked_sub(QUIET);
    app.open_system_files(&egui::Context::default());
}

/// A window asking about a box nobody saved, with a project and a model opened over it.
fn asking() -> SlicerApp {
    let mut app = SlicerApp::default();
    let corner = core_geometry::Vec3::splat(10.0);
    app.doc.scene = scene_of_boxes(&[(core_geometry::Vec3::ZERO, corner)]);
    app.system_files
        .add(vec![PathBuf::from("a.stl"), project()]);
    open_quietly(&mut app);
    assert!(
        crate::project::is_asking(&app.window()),
        "the box is not saved"
    );
    assert_eq!(app.system_files.waiting, paths(&["a.stl"]), "still waiting");
    app
}

#[test]
fn files_coming_one_by_one_are_opened_together() {
    let mut app = SlicerApp::default();
    app.system_files.add(paths(&["a.stl"]));
    app.open_system_files(&egui::Context::default());
    assert_eq!(app.system_files.waiting, paths(&["a.stl"]), "more may come");

    app.system_files.add(paths(&["b.encrust"]));
    app.system_files.add(paths(&["c.encrust"]));
    assert_eq!(app.system_files.waiting, paths(&["b.encrust", "a.stl"]));
    assert_eq!(app.system_files.left_out, 1, "c.encrust");
}

#[test]
fn models_wait_until_the_plate_they_replace_is_saved() {
    let mut app = asking();
    let to = std::env::temp_dir().join(format!("encrust-saved-first-{}", std::process::id()));
    crate::project::save_and_go_on(&mut app.window(), to.clone());
    open_quietly(&mut app);
    assert_eq!(app.system_files.waiting, paths(&["a.stl"]), "still written");

    let ctx = egui::Context::default();
    while crate::project::is_asking(&app.window()) {
        app.poll_writes(&ctx);
        std::thread::sleep(Duration::from_millis(1));
    }
    std::fs::remove_file(&to).expect("the plate was written");
    assert_eq!(app.doc.project.path, Some(project()));
    open_quietly(&mut app);
    assert!(app.system_files.waiting.is_empty(), "the project is open");
}

#[test]
fn a_plate_kept_over_a_project_gets_none_of_its_models() {
    let mut app = asking();
    app.system_files.left_out = 1;
    app.doc.project = Default::default();
    open_quietly(&mut app);
    assert!(app.system_files.waiting.is_empty());
    assert_eq!(app.system_files.left_out, 0, "no project was opened");
    let (doc, machine) = (&mut app.doc, &mut app.machine);
    while (doc.imports).poll(
        &mut doc.scene,
        &doc.plate,
        &mut app.view,
        &mut machine.status,
    ) {
        std::thread::sleep(Duration::from_millis(1));
    }
    assert!(!machine.status.is_error(), "a.stl, not there, is not read");
}

/// Every file the window opens from a file manager, but projects; sorted.
fn every_other() -> Vec<&'static str> {
    let mut every: Vec<_> = core_engine::picture_extensions()
        .filter(|extension| !PROJECTS.contains(extension))
        .chain(MESHES)
        .collect();
    every.sort_unstable();
    every
}

/// What stands between every `before` and `after` in `text`, sorted.
fn listed<'a>(text: &'a str, before: &str, after: &str) -> Vec<&'a str> {
    let mut found: Vec<_> = text
        .split(before)
        .skip(1)
        .filter_map(|rest| Some(rest.split_once(after)?.0))
        .collect();
    found.sort_unstable();
    found
}

#[test]
fn macos_is_told_of_every_file_the_window_opens_without_claiming_it() {
    let plist = include_str!("../../../../../assets/macos/Info.plist");
    let mut claimed = Vec::new();
    // Each entry starts with its name, and its keys stand in no order a system asks for.
    for entry in plist.split("<key>CFBundleTypeName</key>").skip(1) {
        let (entry, _) = entry.split_once("</dict>").expect("the entry ends");
        let ours = entry.contains("app.encrust.project");
        let rank = if ours { "Owner" } else { "Alternate" };
        let keys: String = entry.split_whitespace().collect();
        let ranked = format!("<key>LSHandlerRank</key><string>{rank}</string>");
        assert!(keys.contains(&ranked), "{entry}");
    }
    for entry in plist.split("<key>CFBundleTypeExtensions</key>").skip(1) {
        let (list, _) = entry.split_once("</array>").expect("the list ends");
        claimed.extend(listed(list, "<string>", "</string>"));
    }
    claimed.sort_unstable();
    assert_eq!(claimed, every_other());
}

#[test]
fn the_store_package_names_every_file_the_window_opens() {
    let manifest = include_str!("../../../../../assets/msix/AppxManifest.xml");
    let named = listed(manifest, "<uap:FileType>.", "</uap:FileType>");
    let mut every = every_other();
    every.extend(PROJECTS);
    every.sort_unstable();
    assert_eq!(named, every);
}

#[test]
fn the_desktop_entry_names_every_type_the_package_describes() {
    let entry = include_str!("../../../../../assets/linux/encrust.desktop");
    let mime = include_str!("../../../../../assets/linux/encrust.xml");
    let types = entry
        .lines()
        .find_map(|line| line.strip_prefix("MimeType="))
        .expect("it names its types");
    for described in listed(mime, "<mime-type type=\"", "\"") {
        assert!(
            types.split(';').any(|named| named == described),
            "{described}"
        );
    }
    assert!(entry.contains(" %F\n"), "several files go to one window");
}

#[test]
fn macos_and_linux_are_told_of_every_file_with_a_picture() {
    let mut every: Vec<_> = core_engine::picture_extensions().collect();
    every.sort_unstable();

    let mime = include_str!("../../../../../assets/linux/encrust.xml");
    // The models' types are there to be opened by, and have no picture.
    let types = mime.split("<mime-type type=\"").skip(1);
    let mut pictured: Vec<_> = types
        .filter(|described| !described.starts_with("model/"))
        .flat_map(|described| listed(described, "<glob pattern=\"*.", "\"/>"))
        .collect();
    pictured.sort_unstable();
    assert_eq!(pictured, every);

    let plist = include_str!("../../../../../assets/macos/Info.plist");
    let mut types = Vec::new();
    for list in plist.split("<key>public.filename-extension</key>").skip(1) {
        let (list, _) = list.split_once("</array>").expect("the list ends");
        types.extend(listed(list, "<string>", "</string>"));
    }
    types.sort_unstable();
    assert_eq!(types, every);
}
