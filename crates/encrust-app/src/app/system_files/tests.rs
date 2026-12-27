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

#[test]
fn files_wait_for_the_answer_about_unsaved_work() {
    let mut app = SlicerApp::default();
    let corner = core_geometry::Vec3::splat(10.0);
    app.doc.scene = scene_of_boxes(&[(core_geometry::Vec3::ZERO, corner)]);
    app.system_files
        .add(vec![project(), PathBuf::from("a.stl")]);

    app.open_system_files();
    assert!(
        crate::project::is_asking(&app.window()),
        "the box is not saved"
    );
    assert_eq!(app.system_files.waiting, paths(&["a.stl"]), "still waiting");

    app.doc.project = Default::default();
    app.open_system_files();
    assert!(app.system_files.waiting.is_empty(), "answered, so it opens");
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
    for entry in plist.split("<key>CFBundleTypeExtensions</key>").skip(1) {
        let (entry, rest) = entry.split_once("</array>").expect("the list ends");
        let rank = rest.split("</dict>").next().expect("the entry ends");
        assert!(rank.contains("<string>Alternate</string>"), "{rank}");
        claimed.extend(listed(entry, "<string>", "</string>"));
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
