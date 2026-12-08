//! `--update-profiles`: a project's support groups brought up to the profiles saved since, as
//! the window's Update to the saved profile does (ADR 0468).

use std::fs;
use std::path::{Path, PathBuf};

use core_engine::project::{Project, load};
use printer_profiles::ContactShape;

use crate::support::*;

/// Light as the user saved it again since: a 2 mm ball for a tip.
fn save_light_as_a_ball(profiles: &Path) {
    let shipped =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets/profiles/supports/light.toml");
    // A Windows checkout may hold the file with CRLF endings.
    let toml = fs::read_to_string(shipped)
        .expect("Light ships")
        .replace("\r\n", "\n");
    let ball = toml.replace(
        "shape = \"plane\"\ncontact_diameter_mm = 0.3",
        "shape = \"sphere\"\ncontact_diameter_mm = 2.0",
    );
    assert_ne!(ball, toml, "the tip is written as the test expects");
    let dir = profiles.join("supports");
    fs::create_dir_all(&dir).expect("the output folder takes a directory");
    fs::write(dir.join("light.toml"), ball).expect("the output folder takes a file");
}

/// `project` staged again with `args`, and the plate the run wrote.
fn restaged(profiles: &Path, project: &Path, name: &str, args: &[&str]) -> Project {
    let out = output_file(&format!("{name}.encrust"));
    let resin = test_resin();
    let mut all = vec![
        "estimate",
        project.to_str().expect("a UTF-8 path"),
        "--printer",
        "elegoo-saturn-4-ultra",
        "--material",
        resin.to_str().expect("a UTF-8 path"),
        "--project-out",
        out.to_str().expect("a UTF-8 path"),
    ];
    all.extend_from_slice(args);
    let output = encrust_with_profiles(profiles, &all);
    assert!(output.status.success(), "{}", stderr(&output));
    load(&out).expect("the project written reads back")
}

/// The tip shape and contact diameter, mm, of the group in hand.
fn tip_in_hand(project: &Project) -> (ContactShape, f32) {
    let supports = &project.manifest.supports;
    let tip = supports.groups[usize::from(supports.active)].profile.tip;
    (tip.shape, tip.contact_diameter_mm)
}

#[test]
fn a_project_takes_up_a_profile_saved_since_only_when_asked() {
    let profiles = output_dir("update-profiles-store");
    let cube = write_box_stl("update-profiles-cube", 10.0, 12, 0);
    let first = output_file("update-profiles-first.encrust");
    let made = encrust_with_profiles(
        &profiles,
        &[
            "estimate",
            cube.to_str().expect("a UTF-8 path"),
            "--lift",
            "5",
            "--supports",
            "light",
            "--project-out",
            first.to_str().expect("a UTF-8 path"),
        ],
    );
    assert!(made.status.success(), "{}", stderr(&made));
    save_light_as_a_ball(&profiles);

    let as_saved = restaged(&profiles, &first, "update-profiles-kept", &[]);
    assert_eq!(
        tip_in_hand(&as_saved),
        (ContactShape::Plane, 0.3),
        "a project stages as it was saved"
    );
    let updated = restaged(
        &profiles,
        &first,
        "update-profiles-taken",
        &["--update-profiles"],
    );
    assert_eq!(
        tip_in_hand(&updated),
        (ContactShape::Sphere, 2.0),
        "asked, it takes up the 2 mm ball saved since"
    );
}
