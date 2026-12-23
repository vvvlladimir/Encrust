//! Profile files written by hand: what a run takes of them, warns of and refuses by name.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Output;

use crate::support::*;

const MARS: &str = "elegoo-mars-4-ultra";

fn text(path: &Path) -> &str {
    path.to_str().expect("test paths are utf-8")
}

/// The test resin with `from` made `to`, and `tail` after it.
fn resin(name: &str, (from, to): (&str, &str), tail: &str) -> PathBuf {
    let own = fs::read_to_string(test_resin()).expect("the fixture reads");
    assert!(own.contains(from), "the fixture has {from}");
    written(name, &format!("{}\n{tail}", own.replacen(from, to, 1)))
}

fn written(name: &str, toml: &str) -> PathBuf {
    let path = output_file(name);
    fs::write(&path, toml).expect("a writable temporary directory");
    path
}

/// An estimate of a 10 mm box with a catalogue of its own, never the user's.
fn estimated(name: &str, flags: &[&str]) -> Output {
    let model = write_box_stl(name, 10.0, 12, 0);
    let args = [&["estimate", text(&model)], flags, &["--json"]].concat();
    encrust_with_profiles(&output_dir(name), &args)
}

fn exposure_of(name: &str, flags: &[&str]) -> serde_json::Value {
    let output = estimated(name, flags);
    assert!(output.status.success(), "{}", stderr(&output));
    json(&output)["print"].clone()
}

fn refused_naming(output: &Output, named: &str) {
    assert_eq!(output.status.code(), Some(1), "{}", stdout(output));
    let said = stderr(output) + &stdout(output);
    assert!(said.contains(named), "{named} is not named in: {said}");
}

#[test]
fn a_printer_by_file_takes_the_resins_table_for_it_as_by_id() {
    let tuned = resin("by-file.toml", ("exposure_s = 2.4", "exposure_s = 9.0"), "");
    let material = ["--material", text(&tuned)];
    let panel = shipped_profile();
    let by_id = exposure_of("tuned-id", &[&["--printer", MARS], &material[..]].concat());
    let by_file = [&["--profile", text(&panel)], &material[..]].concat();
    assert_eq!(by_id, exposure_of("tuned-file", &by_file));
    let plain = test_resin();
    let other = exposure_of("untuned", &["--printer", MARS, "--material", text(&plain)]);
    assert_ne!(by_id, other, "the table changes the print");
}

#[test]
fn a_resins_table_for_an_unknown_printer_is_warned_of() {
    let misspelled = resin(
        "misspelled.toml",
        ("", ""),
        "[printers.elegoo-mars-4-ulta]\nexposure_s = 9.0\n",
    );
    let flags = ["--printer", MARS, "--material", text(&misspelled)];
    let output = estimated("misspelled", &flags);
    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        stderr(&output).contains("elegoo-mars-4-ulta"),
        "{}",
        stderr(&output)
    );
}

#[test]
fn a_resin_files_number_is_held_to_its_flags_range() {
    let own = fs::read_to_string(test_resin()).expect("the fixture reads");
    let line = (own.lines())
        .find(|line| line.starts_with("exposure_s"))
        .expect("the fixture states an exposure");
    for (index, value) in ["1e30", "5000.0"].into_iter().enumerate() {
        let to = format!("exposure_s = {value}");
        let file = resin(&format!("range-{index}.toml"), (line, &to), "");
        let flags = ["--printer", MARS, "--material", text(&file)];
        refused_naming(&estimated(&format!("range-{index}"), &flags), "exposure_s");
    }
}

#[test]
fn an_unknown_key_of_a_profile_is_refused_by_name() {
    let own = fs::read_to_string(test_resin()).expect("the fixture reads");
    let bad = written("key-resin.toml", &format!("densty = 1.0\n{own}"));
    let output = estimated("key-resin", &["--printer", MARS, "--material", text(&bad)]);
    refused_naming(&output, "densty");

    let shown = stdout(&encrust(&[
        "profiles", "show", "medium", "--kind", "support",
    ]));
    let plain = test_resin();
    for (name, from, to, named) in [
        ("key", "[branching]", "[branching]\nangel = 1", "angel"),
        ("density", "density = 1.0", "density = 1000.0", "density"),
        ("facets", "facets = 12", "facets = 100000", "facets"),
    ] {
        assert!(shown.contains(from), "medium has {from}");
        let support = written(
            &format!("{name}-support.toml"),
            &shown.replacen(from, to, 1),
        );
        let machine = ["--printer", MARS, "--material", text(&plain)];
        let flags = [&machine[..], &["--support-profile", text(&support)]].concat();
        refused_naming(&estimated(&format!("{name}-support"), &flags), named);
    }
}

#[test]
fn a_printer_of_impossible_size_is_refused_not_a_crash() {
    let shipped = fs::read_to_string(shipped_profile()).expect("the profile reads");
    let line = (shipped.lines())
        .find(|line| line.starts_with("x = "))
        .expect("a build volume has a width");
    let resin = test_resin();
    for value in ["1e30", "inf"] {
        let toml = shipped.replacen(line, &format!("x = {value}"), 1);
        let file = written(&format!("volume-{value}.toml"), &toml);
        let flags = ["--profile", text(&file), "--material", text(&resin)];
        refused_naming(
            &estimated(&format!("volume-{value}"), &flags),
            "build_volume",
        );
    }
}

#[test]
fn settings_no_good_print_comes_of_are_warned_of_and_reported() {
    let resin = test_resin();
    let machine = ["--printer", MARS, "--material", text(&resin)];
    for (name, flags) in [
        (
            "uneven",
            &["--lift-distance", "3", "--retract-distance", "9"][..],
        ),
        (
            "short",
            &["--lift-distance", "4", "--retract-distance", "1"],
        ),
        ("dark", &["--light-power", "0"]),
    ] {
        let output = estimated(name, &[&machine[..], flags].concat());
        assert!(output.status.success(), "{}", stderr(&output));
        let cautions = json(&output)["slicing"]["cautions"].clone();
        let said = cautions[0].as_str().expect("a caution in the report");
        assert!(stderr(&output).contains(said), "{}", stderr(&output));
    }
    let clean = json(&estimated("no-caution", &machine));
    assert!(clean["slicing"].get("cautions").is_none(), "{clean}");
}

#[test]
fn one_unreadable_file_of_the_catalogue_is_warned_of_and_stops_nothing() {
    let dir = output_dir("unreadable-catalogue");
    let resins = dir.join("resins");
    fs::create_dir_all(resins.join("folder.toml")).expect("a writable temporary directory");
    fs::write(resins.join("latin.toml"), [0x6e, 0xe9]).expect("a writable temporary directory");
    let output = encrust_with_profiles(&dir, &["profiles", "list"]);
    assert!(output.status.success(), "{}", stderr(&output));
    for id in ["folder", "latin"] {
        assert!(stderr(&output).contains(id), "{}", stderr(&output));
    }
}

#[test]
fn an_estimate_refuses_exposure_by_layer_where_the_print_would() {
    let resin = test_resin();
    let machine = ["--printer", "elegoo-mars", "--material", text(&resin)];
    let output = estimated(
        "by-layer",
        &[&machine[..], &["--exposure-at", "0:5:4"]].concat(),
    );
    refused_naming(&output, "Mars");
}
