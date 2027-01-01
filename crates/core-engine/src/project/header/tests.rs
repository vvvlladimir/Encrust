use std::io::Cursor;

use super::super::tests::{archive, project};
use super::super::{ProjectError, read_from, save, write_to};
use super::*;

/// The last format whose lattice took one size for its cells and walls.
const ONE_LATTICE_SIZE: u32 = 5;

/// The last format that kept the print settings, which this build ignores (ADR 0380).
const PRINT_SETTINGS_KEPT: u32 = 6;

/// The last format whose array kept a gap, which release 0.10 required.
const ARRAY_GAP_KEPT: u32 = 7;

/// The last format whose sphere tips had no neck of their own, nor supports an edge offset
/// (ADR 0525, 0527).
const NO_NECK: u32 = 9;

/// The manifest of a plate of one model as written, for a test to age or advance.
fn written() -> serde_json::Value {
    let saved = project(1);
    serde_json::to_value(Stamped::new(&saved.manifest)).expect("a manifest serialises")
}

/// The manifest as a release of format `found` wrote it: up to format 8 one printer and resin
/// for the project and each plate a name, and before format 8 `version` alone.
fn aged(found: u32) -> serde_json::Value {
    let saved = project(1);
    let mut older = written();
    older["version"] = found.into();
    older["min_reader"] = found.into();
    if found <= ONE_MACHINE {
        let (printer, resin) = saved.manifest.machine_of(0);
        older["printer"] = serde_json::json!(printer);
        older["resin"] = serde_json::json!(resin);
        let plates = saved.manifest.plates.iter();
        let names: Vec<&str> = plates.map(|plate| plate.name.as_str()).collect();
        older["plates"] = serde_json::json!(names);
    }
    if found < 8 {
        let header = older.as_object_mut().expect("a manifest is a JSON object");
        header.remove("min_reader");
        header.remove("written_by");
    }
    older
}

fn opened(manifest: &serde_json::Value) -> Result<crate::project::Project, ProjectError> {
    read_from(archive(manifest, &project(1)))
}

#[test]
fn a_written_file_names_its_format_the_oldest_reader_and_the_release() {
    let mut bytes = Cursor::new(Vec::new());
    write_to(&mut bytes, &project(1)).expect("a project in memory writes");
    bytes.set_position(0);
    let mut zip = zip::ZipArchive::new(bytes).expect("what was written is a zip");
    let text = manifest_text(&mut zip).expect("the manifest is inside");
    let header: serde_json::Value = serde_json::from_str(&text).expect("the manifest is JSON");

    assert_eq!(header["version"], VERSION);
    assert_eq!(header["min_reader"], MIN_READER);
    assert_eq!(header["written_by"], env!("CARGO_PKG_VERSION"));
}

#[test]
fn a_file_of_a_newer_format_that_this_build_may_read_opens_past_what_it_does_not_know() {
    let mut newer = written();
    newer["version"] = (VERSION + 1).into();
    newer["written_by"] = "9.9.0".into();
    newer["a_key_of_a_later_release"] = serde_json::json!({ "anything": [1, 2] });
    newer["cut"]["a_later_cut_setting"] = 3.into();

    let back = opened(&newer).expect("its oldest reader is this build's format");
    assert_eq!(back.manifest.version, VERSION + 1);
    assert_eq!(back.manifest.written_by.as_deref(), Some("9.9.0"));
    assert_eq!(back.manifest.cut, project(1).manifest.cut);
}

#[test]
fn a_file_needing_a_newer_reader_is_refused_by_the_release_that_wrote_it() {
    let mut newer = written();
    newer["version"] = (VERSION + 2).into();
    newer["min_reader"] = (VERSION + 1).into();
    newer["written_by"] = "9.9.0".into();

    let error = opened(&newer).expect_err("this build is older than its oldest reader");
    assert!(
        matches!(&error, ProjectError::TooNew { written_by } if written_by.as_deref() == Some("9.9.0")),
        "refused as too new, got {error:?}"
    );
}

#[test]
fn a_file_older_than_any_format_read_is_refused() {
    let error = opened(&aged(OLDEST - 1)).expect_err("format 3 holds no built geometry");
    assert!(
        matches!(error, ProjectError::TooOld { found } if found == OLDEST - 1),
        "refused as too old, got {error:?}"
    );
}

#[test]
fn every_format_from_the_oldest_read_opens_as_this_builds() {
    for found in OLDEST..VERSION {
        let back = opened(&aged(found)).unwrap_or_else(|error| panic!("format {found}: {error}"));
        assert_eq!(back.manifest.version, found);
        assert_eq!(back.manifest.hollow, project(1).manifest.hollow);
    }
}

#[test]
fn a_format_5_file_reads_its_lattice_size_as_the_cell() {
    let mut older = aged(ONE_LATTICE_SIZE);
    let infill = older["hollow"]["infill"]
        .as_object_mut()
        .expect("the lattice is a JSON object");
    let cell_mm = infill
        .remove("cell_mm")
        .expect("the lattice has a cell size");
    infill.insert("size_mm".to_owned(), cell_mm);

    let back = opened(&older).expect("a format 5 file reads");
    assert_eq!(back.manifest.hollow, project(1).manifest.hollow);
}

#[test]
fn a_format_4_file_keeps_the_ids_of_the_profiles_it_carried() {
    let mut older = aged(WHOLE_PROFILES);
    older["printer"] = serde_json::json!({ "id": "my-saturn", "profile": { "name": "Mine" } });
    older["resin"] = serde_json::json!({ "id": null, "profile": { "name": "From a file" } });

    let back = opened(&older).expect("a format 4 file reads");
    assert_eq!(
        back.manifest.machine_of(0),
        (Some("my-saturn"), None),
        "a resin with no id names none"
    );
}

#[test]
fn a_format_6_file_reads_and_leaves_its_print_settings_to_the_profiles() {
    let mut older = aged(PRINT_SETTINGS_KEPT);
    older["slicing"]["layer_height_mm"] = 0.03.into();
    older["slicing"]["anti_alias"] = false.into();
    older["slicing"]["exposure"] = serde_json::json!([]);

    let back = opened(&older).expect("a format 6 file reads");
    assert_eq!(back.manifest.slicing, project(1).manifest.slicing);
}

#[test]
fn a_format_7_file_reads_past_its_array_gap() {
    let mut older = aged(ARRAY_GAP_KEPT);
    older["array"]["gap_mm"] = 5.0.into();

    let back = opened(&older).expect("a format 7 file reads");
    assert_eq!(back.manifest.array, project(1).manifest.array);
}

#[test]
fn every_plate_of_a_format_8_file_prints_on_the_projects_machine() {
    let mut older = aged(ONE_MACHINE);
    older["resin"] = "grey-0a1b2c3d".into();
    older["plates"] = serde_json::json!([crate::project::FIRST_PLATE, "Small parts"]);

    let back = opened(&older).expect("a release 0.10 file reads");
    let machine = (Some("elegoo-saturn-4-ultra"), Some("grey-0a1b2c3d"));
    assert_eq!(back.manifest.machine_of(0), machine);
    assert_eq!(
        back.manifest.machine_of(1),
        machine,
        "the second plate is on it too"
    );
    assert_eq!(back.manifest.plates[1].name, "Small parts");
}

#[test]
fn a_format_9_files_support_profiles_state_no_neck() {
    let mut older = aged(NO_NECK);
    let groups = older["supports"]["groups"].as_array_mut();
    for group in groups.expect("the groups are a list") {
        let tip = group["profile"]["tip"].as_object_mut();
        tip.expect("a tip is an object").remove("neck_diameter_mm");
    }

    let back = opened(&older).expect("a release 0.11 file reads");
    assert!(!back.manifest.supports.groups.is_empty());
    assert_eq!(back.manifest.supports, project(1).manifest.supports);
}

#[test]
fn a_format_9_files_support_profiles_keep_no_edge_offset() {
    let mut older = aged(NO_NECK);
    let groups = older["supports"]["groups"].as_array_mut();
    for group in groups.expect("the groups are a list") {
        let profile = group["profile"].as_object_mut();
        let stated = profile
            .expect("a profile is an object")
            .remove("edge_offset_mm");
        assert!(stated.is_some(), "this build states the offset");
    }

    let back = opened(&older).expect("a release 0.11 file reads");
    assert!(!back.manifest.supports.groups.is_empty());
    for group in &back.manifest.supports.groups {
        assert_eq!(group.profile.edge_offset_mm, 0.0);
    }
}

#[test]
fn a_project_of_a_newer_format_on_disk_is_not_written_over() {
    let path = std::env::temp_dir().join("encrust-project-newer-on-disk.encrust");
    let mut newer = written();
    newer["version"] = (VERSION + 1).into();
    newer["written_by"] = "9.9.0".into();
    std::fs::write(&path, archive(&newer, &project(1)).into_inner())
        .expect("the temporary directory is writable");

    assert_eq!(newer_at(&path).as_deref(), Some("9.9.0"));
    let error = save(&path, &project(1)).expect_err("the file on disk is newer");
    assert!(
        matches!(&error, ProjectError::NewerOnDisk { written_by, .. } if written_by == "9.9.0"),
        "refused as newer on disk, got {error:?}"
    );

    std::fs::remove_file(&path).expect("the file was just written");
    save(&path, &project(1)).expect("nothing stands there now");
    assert_eq!(
        newer_at(&path),
        None,
        "a file of this build's format is not newer"
    );
}

#[test]
fn supports_of_a_format_8_file_are_made_on_the_resin_they_were_opened_on() {
    let mut older = aged(ONE_MACHINE);
    older["resin"] = "grey".into();
    older["plates"] = serde_json::json!([crate::project::FIRST_PLATE, "Clear parts"]);
    let supports = &mut older["objects"][0]["supports"];
    supports
        .as_object_mut()
        .expect("supports are an object")
        .remove("made_on");

    let mut back = opened(&older).expect("a release 0.10 file reads");
    let printer = back.manifest.machine_of(1).0.map(str::to_owned);
    back.manifest
        .set_machine(1, printer, Some("clear".to_owned()));
    back.manifest.objects[0].plate = 1;
    let mut bytes = Cursor::new(Vec::new());
    write_to(&mut bytes, &back).expect("a project in memory writes");
    bytes.set_position(0);
    let moved = read_from(bytes).expect("what was just written reads");
    let object = &moved.manifest.objects[0];
    assert_eq!(moved.manifest.supports_on_other_resin(object), Some("grey"));
}
