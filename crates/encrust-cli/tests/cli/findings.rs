//! The findings of `--json` located in plate millimetres, the frame `--drain-at` takes, so
//! whatever reads the report can act on each one (ADR 0400).

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::support::*;

/// A box 4 x 4 mm, floating from 5 mm up and centred at (15, 15.5), beside a block holding the
/// stack up: the two over the middle of the test panel, so they land where they are drawn.
fn island_beside_a_block(name: &str) -> PathBuf {
    write_boxes_stl(
        name,
        &[
            ([3.0, 2.5, 0.0], [9.0, 8.5, 10.0]),
            ([13.0, 13.5, 5.0], [17.0, 17.5, 8.0]),
        ],
    )
}

/// The tests' panel as a panel that takes its masks mirrored along X.
fn mirrored_panel() -> PathBuf {
    let plain = fs::read_to_string(test_panel()).expect("the test panel is readable");
    let mirrored = plain.replace("mirror = \"normal\"", "mirror = \"lcd-mirror\"");
    assert_ne!(plain, mirrored, "the test panel states its mirroring");
    let path = std::env::temp_dir().join("encrust-cli-tests/mirrored-panel.toml");
    fs::create_dir_all(path.parent().expect("a temp file has a directory")).expect("temp dir");
    fs::write(&path, mirrored).expect("write the mirrored panel");
    path
}

fn json_of(args: &[&str]) -> Value {
    let output = encrust(args);
    assert!(
        output.status.success(),
        "the run failed:\n{}",
        stderr(&output)
    );
    json(&output)
}

fn point(value: &Value) -> [f64; 3] {
    let at: Vec<f64> = value
        .as_array()
        .unwrap_or_else(|| panic!("not a point: {value}"))
        .iter()
        .map(|axis| axis.as_f64().expect("a coordinate is a number"))
        .collect();
    at.try_into()
        .unwrap_or_else(|_| panic!("not three coordinates: {value}"))
}

fn near(found: [f64; 3], expected: [f64; 3], tolerance: f64) -> bool {
    found
        .iter()
        .zip(expected)
        .all(|(found, expected)| (found - expected).abs() <= tolerance)
}

/// The one island `cured` names.
fn island_of(cured: &Value) -> [f64; 3] {
    let risks = cured["risks"].as_array().expect("cured lists its risks");
    assert_eq!(
        risks.len() as u64,
        cured["islands"].as_u64().expect("cured counts islands"),
        "one entry per island counted: {cured}"
    );
    let island = risks
        .iter()
        .find(|risk| risk["kind"] == "island")
        .unwrap_or_else(|| panic!("no island in {cured}"));
    assert_eq!(island["area_mm2"].as_f64().map(f64::round), Some(16.0));
    point(&island["at_mm"])
}

fn slice_island(name: &str, panel: &Path) -> Value {
    let model = island_beside_a_block(name);
    let out = output_dir(name);
    json_of(&[
        "slice",
        model.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "0.5",
        "-o",
        out.to_str().unwrap(),
        "--json",
    ])
}

#[test]
fn a_sealed_cavity_is_located_inside_the_hollowed_cube() {
    let model = write_box_stl("located-cavity", 16.0, 12, 0);
    let out = output_dir("located-cavity");
    let report = json_of(&[
        "slice",
        model.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--layer-height",
        "1",
        "--hollow",
        "2",
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);

    let trapped = report["slicing"]["trapped"]
        .as_array()
        .expect("slicing lists the trapped pockets");
    assert_eq!(trapped.len(), 1, "one sealed cavity: {trapped:?}");
    let pocket = &trapped[0];
    let at = point(&pocket["at_mm"]);
    // The cube lands over the middle of the 20 mm plate, at 2..18 mm across.
    let inside = [(4.0, 16.0), (4.0, 16.0), (2.0, 14.0)];
    assert!(
        at.iter()
            .zip(inside)
            .all(|(axis, (low, high))| (low..=high).contains(axis)),
        "the hole goes inside the cavity, 4..16 mm across and 2..14 mm up, found {at:?}"
    );
    let volume = pocket["volume_mm3"]
        .as_f64()
        .expect("a pocket holds a volume");
    let side = f64::from(cavity_side_mm(16.0, 2.0));
    let cavity = side.powi(3);
    assert!(
        (volume - cavity).abs() / cavity < 0.03,
        "a {side} mm cavity holds {cavity} mm^3, found {volume}"
    );
    let (min, max) = (
        point(&pocket["bounds_mm"]["min"]),
        point(&pocket["bounds_mm"]["max"]),
    );
    assert!(
        near(min, [4.0, 4.0, 2.0], 0.2) && near(max, [16.0, 16.0, 14.0], 0.2),
        "the pocket's box is the cavity's, found {min:?}..{max:?}"
    );
}

#[test]
fn an_island_is_located_at_its_plate_point_whichever_way_the_panel_is_mirrored() {
    for (name, panel) in [
        ("located-island-plain", test_panel()),
        ("located-island-mirrored", mirrored_panel()),
    ] {
        let island = island_of(&slice_island(name, &panel)["cured"]);
        assert!(
            near(island, [15.0, 15.5, 5.0], 0.1),
            "{name}: the island cures over (15, 15.5) mm from the floor at 5 mm, found {island:?}"
        );
    }
}

#[test]
fn an_estimate_locates_the_risks_it_counts() {
    let model = island_beside_a_block("located-estimate");
    let report = json_of(&[
        "estimate",
        model.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--layer-height",
        "0.5",
        "--json",
    ]);

    let island = island_of(&report["print"]["cured"]);
    assert!(
        near(island, [15.0, 15.5, 5.0], 0.1),
        "the island cures over (15, 15.5) mm from the floor at 5 mm, found {island:?}"
    );
}

#[test]
fn contacts_nothing_can_stand_under_are_located_under_what_they_hold() {
    // A 10 mm slab 2 mm over the middle of a 20 mm block, by a profile that may not stand
    // on the model: nothing can reach the plate from under the slab.
    let model = write_boxes_stl(
        "located-unheld",
        &[
            ([0.0, 0.0, 0.0], [20.0, 20.0, 5.0]),
            ([5.0, 5.0, 7.0], [15.0, 15.0, 9.0]),
        ],
    );
    let profile = std::env::temp_dir().join("encrust-cli-tests/no-landing-on-the-model.toml");
    fs::write(&profile, "name = \"No landing\"\nland_on_model = false\n")
        .expect("write the support profile");
    let out = output_dir("located-unheld");
    let report = json_of(&[
        "slice",
        model.to_str().unwrap(),
        "--profile",
        test_panel().to_str().unwrap(),
        "--layer-height",
        "0.5",
        "--support-profile",
        profile.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--json",
    ]);

    let supports = &report["supports"];
    let unheld = supports["no_room_at_mm"]
        .as_array()
        .expect("supports lists the contacts with no room");
    assert!(!unheld.is_empty(), "the slab cannot be held: {supports}");
    assert_eq!(
        unheld.len() as u64,
        supports["no_room_for"]
            .as_u64()
            .expect("supports counts them"),
        "one point per contact counted"
    );
    for contact in unheld {
        let [x, y, _] = point(contact);
        assert!(
            (5.0..=15.0).contains(&x) && (5.0..=15.0).contains(&y),
            "a contact with no room lies under the slab, 5..15 mm across, found {contact}"
        );
    }
    let why = supports["no_room_why"]
        .as_array()
        .expect("supports says why each has no room");
    assert_eq!(why.len(), unheld.len(), "one reason per contact");
    for why in why {
        assert!(
            why == "head-blocked" || why == "no-ground",
            "2 mm over a block is no room for a head or for a trunk, found {why}"
        );
    }
}

/// The supports of a shelf over a wall by a profile of `clearance_mm`, asked for 0.8 mm off it.
fn supports_beside_a_wall(clearance_mm: &str) -> Value {
    supports_beside_a_wall_and(clearance_mm, &[])
}

/// [`supports_beside_a_wall`] with the flags `more`.
fn supports_beside_a_wall_and(clearance_mm: &str, more: &[&str]) -> Value {
    let name = format!(
        "beside-a-wall-{}-{}",
        clearance_mm.replace('.', "-"),
        more.len()
    );
    let model = write_boxes_stl(
        &name,
        &[
            ([0.0, 0.0, 0.0], [2.0, 5.0, 8.0]),
            ([0.0, 0.0, 8.0], [12.0, 5.0, 10.0]),
        ],
    );
    let profile = std::env::temp_dir().join(format!("encrust-cli-tests/{name}.toml"));
    fs::write(
        &profile,
        format!("name = \"Beside a wall\"\nclearance_mm = {clearance_mm}\n"),
    )
    .expect("write the support profile");
    let out = output_dir(&name);
    let panel = test_panel();
    let asked = [
        "slice",
        model.to_str().unwrap(),
        "--profile",
        panel.to_str().unwrap(),
        "--layer-height",
        "0.5",
        "--support-profile",
        profile.to_str().unwrap(),
        "--points-in-object",
        "--support-at",
        "2.8,2.5,8",
        "--support-only-at",
        "-o",
        out.to_str().unwrap(),
        "--json",
    ];
    let report = json_of(&[&asked[..], more].concat());
    report["supports"].clone()
}

#[test]
fn a_support_its_clearance_does_not_fit_is_counted_and_located() {
    let fits = supports_beside_a_wall("0.5");
    assert_eq!(fits["standing"], 1, "{fits}");
    assert_eq!(fits["under_clearance"], 0, "half a millimetre fits: {fits}");
    let stepped = point(&fits["contacts_at_mm"][0]);
    let tight_at = |tight: &Value| point(&tight["contacts_at_mm"][0]);

    let tight = supports_beside_a_wall("3.0");
    assert_eq!(tight["standing"], 1, "it still stands: {tight}");
    assert_eq!(tight["under_clearance"], 1, "3 mm fits nowhere: {tight}");
    let places = tight["under_clearance_at_mm"]
        .as_array()
        .expect("supports lists them");
    assert_eq!(places.len(), 1, "one place per support counted");
    let moved_mm = stepped[0] - tight_at(&tight)[0];
    assert!(
        moved_mm > 0.05,
        "the contact is listed where it was stepped to, {moved_mm} mm on"
    );
}

#[test]
fn a_saved_project_counts_its_supports_under_clearance_as_its_run_did() {
    let saved = std::env::temp_dir().join("encrust-cli-tests/beside-a-wall-saved.encrust");
    let saved = saved.to_str().unwrap();
    let grown = supports_beside_a_wall_and("3.0", &["--project-out", saved]);
    let (panel, resin) = (test_panel(), test_resin());
    let opened = json_of(&[
        "estimate",
        saved,
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--json",
    ]);
    let opened = &opened["models"][0]["supports"];
    assert_eq!(grown["under_clearance"], 1, "{grown}");
    assert_eq!(opened["under_clearance"], 1, "{opened}");
    for key in ["under_clearance_at_mm", "contacts_at_mm"] {
        let (saved, ran) = (point(&opened[key][0]), point(&grown[key][0]));
        assert!(
            saved
                .iter()
                .zip(ran)
                .all(|(one, other)| (one - other).abs() < 1e-3),
            "{key}: {saved:?} saved, {ran:?} as it ran"
        );
    }
}

#[test]
fn supports_merged_are_counted_under_clearance_as_they_stand_merged() {
    // Alone only the one by the wall is near it; joined, both hang from a body that is.
    let apart = ["--support-at", "9.5,2.5,8"];
    let alone = supports_beside_a_wall_and("1.5", &apart);
    let merge = ["--merge-supports", "2.8,2.5,8;9.5,2.5,8"];
    let merged = supports_beside_a_wall_and("1.5", &[apart, merge].concat());
    assert_eq!(alone["under_clearance"], 1, "{alone}");
    assert_eq!(merged["under_clearance"], 2, "{merged}");
}

/// BUG: the check took the first layer cut to stand on the plate, so a model lifted with
/// nothing under it was reported as sound.
#[test]
fn a_model_alone_in_mid_air_is_an_island_until_a_support_stands_under_it() {
    let model = write_boxes_stl("alone-in-mid-air", &[([6.0, 6.0, 0.0], [10.0, 10.0, 3.0])]);
    let panel = test_panel();
    let cured = |extra: &[&str]| {
        let mut args = vec![
            "estimate",
            model.to_str().unwrap(),
            "--profile",
            panel.to_str().unwrap(),
            "--layer-height",
            "0.5",
            "--json",
        ];
        args.extend_from_slice(extra);
        json_of(&args)["print"]["cured"].clone()
    };
    assert_eq!(cured(&[])["islands"], 0, "it stands on the plate");
    let low = cured(&["--lift", "2.5", "--bottom-layers", "6"]);
    assert_eq!(
        low["islands"], 0,
        "six bottom layers cure through five: {low}"
    );
    let lifted = cured(&["--lift", "5"]);
    assert_eq!(lifted["islands"], 1, "nothing holds it: {lifted}");
    assert_eq!(lifted["risks"][0]["layer"], 1, "{lifted}");
    let held = cured(&["--lift", "5", "--support-islands"]);
    assert_eq!(held["islands"], 0, "a support stands under it: {held}");
}

#[test]
fn support_islands_stands_a_support_under_the_island_the_check_finds() {
    let islands = |name: &str, extra: &[&str]| {
        let model = island_beside_a_block(name);
        let panel = test_panel();
        let mut args = vec![
            "estimate",
            model.to_str().unwrap(),
            "--profile",
            panel.to_str().unwrap(),
            "--layer-height",
            "0.5",
            "--json",
        ];
        args.extend_from_slice(extra);
        let report = json_of(&args);
        report["print"]["cured"]["islands"]
            .as_u64()
            .unwrap_or_else(|| panic!("the check counts islands: {report}"))
    };
    assert_eq!(
        islands("island-left", &[]),
        1,
        "the floating block starts in mid-air"
    );
    assert_eq!(
        islands("island-held", &["--support-islands"]),
        0,
        "a support stands under it"
    );
}

#[test]
fn support_islands_on_a_project_answers_the_objects_only_names_alone() {
    let island_by_a_post = |name: &str, corner: f32| {
        let at = |offset: f32| corner + offset;
        write_boxes_stl(
            name,
            &[
                ([at(0.0), at(0.0), 0.0], [at(3.0), at(3.0), 10.0]),
                ([at(5.0), at(5.0), 5.0], [at(7.0), at(7.0), 8.0]),
            ],
        )
    };
    let first = island_by_a_post("island-only-first", 1.0);
    let second = island_by_a_post("island-only-second", 11.0);
    let project = output_file("island-only.encrust");
    let (panel, resin) = (test_panel(), test_resin());
    let machine = [
        "--profile",
        panel.to_str().unwrap(),
        "--material",
        resin.to_str().unwrap(),
        "--layer-height",
        "0.5",
        "--json",
    ];
    let mut laid = vec![
        "estimate",
        first.to_str().unwrap(),
        second.to_str().unwrap(),
    ];
    laid.extend(["--project-out", project.to_str().unwrap()]);
    laid.extend(machine);
    json_of(&laid);
    let islands = |extra: &[&str]| {
        let mut args = vec!["estimate", project.to_str().unwrap()];
        args.extend(machine);
        args.extend_from_slice(extra);
        let report = json_of(&args);
        report["print"]["cured"]["islands"]
            .as_u64()
            .unwrap_or_else(|| panic!("the check counts islands: {report}"))
    };
    assert_eq!(islands(&[]), 2, "each model's block starts in mid-air");
    assert_eq!(
        islands(&["--only", "1", "--support-islands"]),
        1,
        "the second model's island is left as it was"
    );
    assert_eq!(islands(&["--support-islands"]), 0, "every island is held");
}

#[test]
fn support_islands_leaves_the_model_on_the_plates_raft() {
    let model = island_beside_a_block("island-on-raft");
    let (saved, held) = (
        output_file("raft.encrust"),
        output_file("raft-held.encrust"),
    );
    let (panel, resin) = (test_panel(), test_resin());
    let run = |input: &Path, out: &Path, extra: &[&str]| {
        let mut args = vec!["estimate", input.to_str().unwrap(), "--profile"];
        args.extend([
            panel.to_str().unwrap(),
            "--material",
            resin.to_str().unwrap(),
        ]);
        args.extend(["--project-out", out.to_str().unwrap(), "--json"]);
        json_of(&[&args, extra].concat());
    };
    run(&model, &saved, &[]);
    let mut project = core_engine::project::load(&saved).expect("the run saved it");
    let raft = project
        .manifest
        .supports
        .raft
        .as_mut()
        .expect("a plate's raft");
    raft.enabled = true;
    core_engine::project::save(&saved, &project).expect("the temp dir is writable");
    run(&saved, &held, &["--support-islands"]);
    let held = core_engine::project::load(&held).expect("the run saved it");
    let object = &held.manifest.objects[0];
    assert_eq!(object.own_raft, None, "it stands on the plate's");
    let raft_mm = held.manifest.supports.raft.expect("kept").thickness_mm;
    let was_mm = project.manifest.objects[0].transform.translation.z;
    let stood_mm = object.transform.translation.z - was_mm;
    assert!(
        (stood_mm - raft_mm).abs() < 1e-4,
        "stood up by its {raft_mm} mm raft, not {stood_mm} mm"
    );
}
