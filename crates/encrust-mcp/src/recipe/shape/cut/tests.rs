use std::path::PathBuf;

use super::super::joint::{Joining, Joint};
use super::*;
use crate::recipe::{Modelling, Recipe};

#[test]
fn parts_at_a_precision_are_their_flags_and_their_edit() {
    let parts = Parts {
        precision: Some(Precision::Middle),
        loops: Vec::new(),
        joining: Box::new(super::super::joint::Joining {
            joint: Some(super::super::joint::Joint::Pins),
            ..super::super::joint::Joining::default()
        }),
    };
    let recipe = Recipe {
        modelling: Some(Modelling {
            parts: Some(parts.clone()),
            ..Modelling::default()
        }),
        ..Recipe::bare(
            PathBuf::from("/models/bust.stl"),
            "elegoo-mars-4-ultra".into(),
            "my-grey".into(),
        )
    };
    let flags = recipe.flags();
    for flag in ["--parts=middle", "--joint=pins"] {
        assert!(
            flags.iter().any(|given| given == flag),
            "{flag} in {flags:?}"
        );
    }
    assert!(recipe.makes_pieces(), "parts are pieces of the model");
    let Some(core_edit::Edit::Parts { cuts, joints, .. }) =
        parts.edit(core_edit::ObjectId(1), Some(core_edit::Drift::default()))
    else {
        panic!("parts are a Parts edit");
    };
    assert_eq!(
        cuts,
        core_edit::PartCuts::Found {
            precision: core_edit::PartsPrecision::Middle
        }
    );
    assert_eq!(joints.kind, Some(core_edit::JointKind::Pins));
}

#[test]
fn loops_given_with_a_joint_of_their_own_are_their_flags_and_their_edit() {
    let pins = |at_mm: Vec<[f32; 3]>| {
        Some(Box::new(Joining {
            joint: Some(Joint::Pins),
            joint_at_mm: at_mm,
            ..Joining::default()
        }))
    };
    let ring = |z: f32| {
        vec![
            [0.0, 0.0, z],
            [16.0, 0.0, z],
            [16.0, 16.0, z],
            [0.0, 16.0, z],
        ]
    };
    let parts = Parts {
        precision: None,
        loops: vec![
            PartLoop {
                points_mm: ring(5.0),
                own_joint: None,
            },
            PartLoop {
                points_mm: ring(11.0),
                own_joint: pins(vec![[8.0, 8.0, 11.0]]),
            },
        ],
        joining: Box::default(),
    };
    let mut flags = Vec::new();
    parts.push_flags(&mut flags);
    let given = (flags.iter())
        .find_map(|flag| flag.strip_prefix("--parts-loops="))
        .expect("drawn loops are --parts-loops");
    let looped: serde_json::Value = serde_json::from_str(given).expect("given as JSON");
    assert!(
        looped[0].is_array(),
        "a loop with no joint of its own is its rings: {looped}"
    );
    assert_eq!(looped[1]["joints"]["kind"], "pins", "{looped}");
    assert_eq!(
        looped[1]["joints"]["at"][0],
        serde_json::json!([8.0, 8.0, 11.0]),
        "{looped}"
    );

    let drift = core_edit::Drift {
        hole_mm: 0.05,
        fit_mm: 0.1,
    };
    let Some(core_edit::Edit::Parts {
        cuts, own_joints, ..
    }) = parts.edit(core_edit::ObjectId(1), Some(drift))
    else {
        panic!("parts are a Parts edit");
    };
    assert!(matches!(cuts, core_edit::PartCuts::Drawn { ref loops } if loops.len() == 2));
    assert!(own_joints[0].is_none(), "{own_joints:?}");
    let own = own_joints[1].as_ref().expect("the second loop has its own");
    assert_eq!(
        (own.kind, own.drift),
        (Some(core_edit::JointKind::Pins), drift)
    );
    assert!(
        parts.edit(core_edit::ObjectId(1), None).is_none(),
        "an own joint waits for the resin's drift as every joint does"
    );
}

#[test]
fn parts_the_command_line_refuses_are_no_edit_and_reach_it_as_asked() {
    let looped: PartLoop = serde_json::from_value(
        serde_json::json!({"points_mm": [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0], [0.0, 1.0, 1.0]]}),
    )
    .expect("a loop reads from JSON");
    let both = Parts {
        precision: Some(Precision::High),
        loops: vec![looped],
        joining: Box::default(),
    };
    let placed = Parts {
        precision: None,
        loops: Vec::new(),
        joining: Box::new(Joining {
            joint: Some(Joint::Pins),
            joint_at_mm: vec![[1.0, 2.0, 3.0]],
            ..Joining::default()
        }),
    };
    for parts in [&both, &placed] {
        let edit = parts.edit(core_edit::ObjectId(1), Some(core_edit::Drift::default()));
        assert!(edit.is_none(), "{parts:?} is the command line's to refuse");
    }
    let mut flags = Vec::new();
    both.push_flags(&mut flags);
    assert!(flags.iter().any(|flag| flag == "--parts=high"), "{flags:?}");
    assert!(
        flags.iter().any(|flag| flag.starts_with("--parts-loops=")),
        "{flags:?}"
    );
}

#[test]
fn a_pressed_cut_defaults_to_straight_down_in_the_command_line_job() {
    for line in [LineKind::Knife, LineKind::Through] {
        let cut = CutAlong {
            line,
            points_mm: vec![[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            toward: None,
            keep: None,
            joining: Box::default(),
            upright: false,
        };
        let mut flags = Vec::new();
        cut.push_flags(&mut flags);
        assert!(
            flags.iter().any(|flag| flag == "--cut-toward=0,0,-1"),
            "{flags:?}"
        );
    }
}

#[test]
fn a_loop_the_check_reports_is_taken_back_as_given() {
    let reported = serde_json::json!({
        "loop_number": 2,
        "points_mm": [[0.0, 0.0, 5.0], [16.0, 0.0, 5.0], [16.0, 16.0, 5.0]],
    });
    let looped: PartLoop =
        serde_json::from_value(reported).expect("a reported loop is a loop to give");
    assert_eq!(
        looped.points_mm[1],
        [16.0, 0.0, 5.0],
        "its points as reported"
    );
    assert!(looped.own_joint.is_none(), "joined as every seam is");
}

fn plane_cut(fields: serde_json::Value) -> Cut {
    serde_json::from_value(fields).expect("a plane cut reads")
}

#[test]
fn a_cut_through_three_points_is_its_flag_and_an_edit_square_to_them() {
    let cut = plane_cut(serde_json::json!({
        "through_mm": [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0], [8.0, 16.0, 0.0]],
    }));
    let mut flags = Vec::new();
    cut.push_flags(&mut flags);
    assert_eq!(flags, ["--cut-plane=8,0,0 0,0,8 8,16,0"]);
    let Some(core_edit::Edit::Cut { normal, at_mm, .. }) =
        cut.edit(core_edit::ObjectId(1), Some(core_edit::Drift::default()))
    else {
        panic!("a plane cut is a Cut edit");
    };
    let expected = core_geometry::Vec3::new(1.0, 0.0, 1.0).normalize();
    assert!(
        (normal - expected).length() < 1e-6,
        "square to {expected}, got {normal}"
    );
    assert!(
        (at_mm - 8.0 / 2f32.sqrt()).abs() < 1e-4,
        "8/√2 mm out, got {at_mm}"
    );
}

#[test]
fn a_cut_square_to_a_normal_is_its_flag() {
    let cut = plane_cut(serde_json::json!({"normal": [0.0, 1.0, 1.0], "at_mm": 5.0}));
    let mut flags = Vec::new();
    cut.push_flags(&mut flags);
    assert_eq!(flags, ["--cut=0,1,1:5"]);
    assert!(
        cut.edit(core_edit::ObjectId(1), Some(core_edit::Drift::default()))
            .is_some()
    );
}

#[test]
fn a_plane_named_twice_or_on_one_line_is_left_to_the_command_line() {
    for fields in [
        serde_json::json!({"axis": "z", "normal": [0.0, 0.0, 1.0], "at_mm": 5.0}),
        serde_json::json!({"axis": "z"}),
        serde_json::json!({"through_mm": [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [2.0, 2.0, 2.0]]}),
        serde_json::json!({"through_mm": [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0], [8.0, 16.0, 0.0]], "at_mm": 5.0}),
        serde_json::json!({}),
    ] {
        let cut = plane_cut(fields.clone());
        assert!(
            cut.edit(core_edit::ObjectId(1), Some(core_edit::Drift::default()))
                .is_none(),
            "{fields} is no edit"
        );
    }
}

#[test]
fn a_position_with_no_direction_or_no_plane_at_all_still_reaches_the_command_line() {
    let flags_of = |fields: serde_json::Value| {
        let mut flags = Vec::new();
        plane_cut(fields).push_flags(&mut flags);
        flags
    };
    let through_and_at = flags_of(serde_json::json!({
        "through_mm": [[8.0, 0.0, 0.0], [0.0, 0.0, 8.0], [8.0, 16.0, 0.0]],
        "at_mm": 5.0,
    }));
    assert_eq!(
        through_and_at,
        ["--cut=:5", "--cut-plane=8,0,0 0,0,8 8,16,0"],
        "two planes, which the command line refuses together"
    );
    assert_eq!(
        flags_of(serde_json::json!({})),
        ["--cut="],
        "a cut naming no plane"
    );
}

#[test]
fn a_cut_that_names_no_one_plane_is_refused() {
    let checked = |fields: serde_json::Value| {
        let cut: Cut = serde_json::from_value(fields).expect("a cut reads");
        cut.check().is_ok()
    };
    let through = serde_json::json!([[0, 0, 0], [1, 0, 0], [0, 1, 0]]);
    assert!(checked(serde_json::json!({"axis": "z", "at_mm": 10})));
    assert!(checked(
        serde_json::json!({"normal": [1, 0, 1], "at_mm": 10})
    ));
    assert!(checked(serde_json::json!({"through_mm": through})));
    assert!(!checked(serde_json::json!({"at_mm": 10})), "no direction");
    assert!(!checked(serde_json::json!({"axis": "z"})), "no position");
    let both = serde_json::json!({"axis": "z", "normal": [1, 0, 1], "at_mm": 10});
    assert!(!checked(both), "two directions");
    let twice = serde_json::json!({"axis": "z", "at_mm": 10, "through_mm": through});
    assert!(!checked(twice), "two planes");
}
