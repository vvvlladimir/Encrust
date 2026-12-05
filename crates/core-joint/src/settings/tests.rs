use super::*;

#[test]
fn a_joint_asked_by_its_sizes_takes_them_and_the_defaults_for_the_rest() {
    let asked = JointAsked {
        per_piece: Some(3),
        clearance_mm: Some(0.2),
        peg_mm: Some([5.0, 8.0]),
        profile: Some(Profile::Square),
        rotation_deg: Some(30.0),
        unkeyed: true,
        ..JointAsked::default()
    };
    let joints = Joints::asked(Some(JointKind::Dowels), &asked);
    assert_eq!(joints.kind, Some(JointKind::Dowels));
    let pegs = Pegs {
        per_piece: 3,
        auto_size: false,
        diameter_mm: 5.0,
        length_mm: 8.0,
        clearance_mm: 0.2,
        keyed: false,
        profile: Profile::Square,
        rotation_deg: 30.0,
    };
    assert_eq!(joints.pegs, pegs);
    assert_eq!(joints.frustum.pegs, pegs, "a frustum is asked as pegs are");
    assert_eq!((joints.magnets.per_piece, joints.rod.per_piece), (3, 3));
    let key = Key {
        clearance_mm: 0.2,
        ..Key::default()
    };
    assert_eq!(joints.key, key);
}

#[test]
fn a_joint_asked_nothing_is_the_default() {
    assert_eq!(
        Joints::asked(None, &JointAsked::default()),
        Joints::default()
    );
}

#[test]
fn a_joint_saved_before_the_new_kinds_reads_as_it_was() {
    let old = r#"{"kind": "pins", "pegs": {"per_piece": 1, "auto_size": false,
        "diameter_mm": 3.0, "length_mm": 4.0, "clearance_mm": 0.05, "keyed": false}}"#;
    let joints: Joints = serde_json::from_str(old).expect("an old joint reads");
    let pegs = Pegs {
        per_piece: 1,
        auto_size: false,
        diameter_mm: 3.0,
        length_mm: 4.0,
        clearance_mm: 0.05,
        keyed: false,
        ..Pegs::default()
    };
    let expected = Joints {
        kind: Some(JointKind::Pins),
        pegs,
        ..Joints::default()
    };
    assert_eq!(joints, expected);
}

#[test]
fn a_resin_that_opens_a_fit_is_drawn_tighter_by_as_much() {
    let mut joints = Joints {
        kind: Some(JointKind::Pins),
        drift: Drift {
            hole_mm: 0.02,
            fit_mm: 0.06,
        },
        ..Joints::default()
    };
    assert!((joints.drawn_mm() - 0.04).abs() < 1e-6, "0.1 less 0.06 mm");
    joints.kind = Some(JointKind::Rod);
    assert!(
        (joints.drawn_mm() - 0.08).abs() < 1e-6,
        "a metal rod is not printed: 0.1 less the hole's 0.02 mm"
    );
}
