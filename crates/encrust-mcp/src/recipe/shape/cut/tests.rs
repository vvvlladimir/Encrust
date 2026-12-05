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
