use proptest::prelude::*;

use super::*;
use core_geometry::Vec3;
use core_joint::JointKind;
use core_volume::RepairMethod;

#[test]
fn a_cut_written_by_hand_reads_with_the_defaults_it_leaves_out() {
    let text = r#"{"edit": "cut", "object": 3, "axis": "z", "at_mm": 50.0}"#;
    let edit: Edit = serde_json::from_str(text).expect("a bare cut is valid JSON for an edit");
    assert_eq!(
        edit,
        Edit::Cut {
            object: ObjectId(3),
            normal: Vec3::Z,
            at_mm: 50.0,
            keep: Keep::Both,
            joints: Joints::default(),
            lay_flat: false,
        }
    );
}

#[test]
fn a_cut_written_by_its_normal_reads_that_normal() {
    let text = r#"{"edit": "cut", "object": 3, "normal": [0.0, 0.6, 0.8], "at_mm": 4.0}"#;
    let edit: Edit = serde_json::from_str(text).expect("a tilted cut is valid JSON");
    let Edit::Cut { normal, .. } = edit else {
        panic!("a cut reads as a cut, got {edit:?}");
    };
    assert_eq!(normal, Vec3::new(0.0, 0.6, 0.8));
}

#[test]
fn a_cut_along_a_loop_written_by_hand_reads_with_the_defaults_it_leaves_out() {
    let text = r#"{"edit": "cut-along", "object": 3,
        "line": {"points": [[0,0,1], [1,0,1], [0,1,1]], "shape": {"shape": "loop", "bulge": 0.2}}}"#;
    let edit: Edit = serde_json::from_str(text).expect("a bare cut along a loop is valid JSON");
    assert_eq!(
        edit,
        Edit::CutAlong {
            object: ObjectId(3),
            line: core_geometry::CutLine {
                points: vec![Vec3::Z, Vec3::new(1.0, 0.0, 1.0), Vec3::new(0.0, 1.0, 1.0)],
                shape: core_geometry::LineShape::Loop,
            },
            keep: Keep::Both,
            joints: Joints::default(),
            lay_flat: false,
        }
    );
}

#[test]
fn parts_found_at_a_precision_read_with_the_joints_they_leave_out() {
    let text = r#"{"edit": "parts", "object": 2, "cuts": {"found": {"precision": "middle"}}}"#;
    let edit: Edit = serde_json::from_str(text).expect("bare parts are valid JSON for an edit");
    assert_eq!(
        edit,
        Edit::Parts {
            object: ObjectId(2),
            cuts: crate::PartCuts::Found {
                precision: crate::PartsPrecision::Middle,
            },
            joints: Joints::default(),
            own_joints: Vec::new(),
        }
    );
}

#[test]
fn a_rotation_written_by_hand_reads() {
    let text = r#"{"edit":"rotate","object":1,"degrees":[90,0,0]}"#;
    let edit: Edit = serde_json::from_str(text).expect("a rotation is valid JSON for an edit");
    assert_eq!(
        edit,
        Edit::Rotate {
            object: ObjectId(1),
            degrees: Vec3::new(90.0, 0.0, 0.0),
        }
    );
}

#[test]
fn a_duplicate_and_a_mirror_written_by_hand_read() {
    let copy: Edit =
        serde_json::from_str(r#"{"edit":"duplicate","object":2,"offset_mm":[20,0,0]}"#)
            .expect("a duplicate is valid JSON for an edit");
    let flip: Edit = serde_json::from_str(r#"{"edit":"mirror","object":2,"axis":"x"}"#)
        .expect("a mirror is valid JSON for an edit");
    assert_eq!(
        copy,
        Edit::Duplicate {
            object: ObjectId(2),
            offset_mm: Vec3::new(20.0, 0.0, 0.0),
        }
    );
    assert_eq!(
        flip,
        Edit::Mirror {
            object: ObjectId(2),
            axis: Axis::X,
        }
    );
}

#[test]
fn a_split_and_a_part_off_written_by_hand_read() {
    let split: Edit = serde_json::from_str(r#"{"edit":"split","object":2}"#)
        .expect("a bare split is valid JSON for an edit");
    let off: Edit = serde_json::from_str(r#"{"edit":"part-off","object":2,"at_mm":[1,2,3]}"#)
        .expect("a part-off is valid JSON for an edit");
    assert_eq!(
        split,
        Edit::Split {
            object: ObjectId(2),
            smallest_mm3: None,
        }
    );
    assert_eq!(
        off,
        Edit::PartOff {
            object: ObjectId(2),
            at_mm: Vec3::new(1.0, 2.0, 3.0),
        }
    );
}

#[test]
fn a_combine_written_by_hand_reads_with_no_direction() {
    let text = r#"{"edit":"combine","objects":[2,5],"op":"difference"}"#;
    let edit: Edit = serde_json::from_str(text).expect("a bare combine is valid JSON");
    assert_eq!(
        edit,
        Edit::Combine {
            objects: vec![ObjectId(2), ObjectId(5)],
            op: Boolean::Difference,
            toward: None,
        }
    );
}

#[test]
fn a_label_written_by_hand_reads_raised_and_flat_at_the_default_size() {
    let text = r#"{"edit":"label","object":2,"text":"I","at_mm":[5,5,10]}"#;
    let edit: Edit = serde_json::from_str(text).expect("a bare label is valid JSON");
    assert_eq!(
        edit,
        Edit::Label {
            object: ObjectId(2),
            text: "I".to_owned(),
            at_mm: Vec3::new(5.0, 5.0, 10.0),
            height_mm: None,
            depth_mm: None,
            raised: true,
            follow_surface: false,
            angle_deg: 0.0,
            font: None,
        }
    );
}

#[test]
fn a_repair_and_a_mend_written_by_hand_read() {
    let repair: Edit = serde_json::from_str(r#"{"edit":"repair","object":2,"method":"wrap"}"#)
        .expect("a repair is valid JSON for an edit");
    let mend: Edit = serde_json::from_str(
        r#"{"edit":"mend","object":2,"flip_faces":[3],"bridge":[[[0,1],[2,3]]]}"#,
    )
    .expect("a mend names only what it changes");
    assert_eq!(
        repair,
        Edit::Repair {
            object: ObjectId(2),
            method: RepairMethod::Wrap,
            seam_tolerance_mm: None,
            smallest_shell_mm2: None,
        }
    );
    assert_eq!(
        mend,
        Edit::Mend {
            object: ObjectId(2),
            flip_faces: vec![3],
            drop_faces: Vec::new(),
            drop_shells: Vec::new(),
            bridge: vec![[[0, 1], [2, 3]]],
        }
    );
}

#[test]
fn a_repair_by_a_mend_method_reads_in_kebab_case_and_in_the_old_case() {
    for name in ["close-holes", "CloseHoles"] {
        let text = format!(r#"{{"edit":"repair","object":2,"method":{{"mend":"{name}"}}}}"#);
        let edit: Edit = serde_json::from_str(&text).expect("a mend method reads");
        assert_eq!(
            edit,
            Edit::Repair {
                object: ObjectId(2),
                method: RepairMethod::Mend(core_geometry::MendMethod::CloseHoles),
                seam_tolerance_mm: None,
                smallest_shell_mm2: None,
            }
        );
    }
}

#[test]
fn a_relief_names_only_what_it_changes_from_the_cli_defaults() {
    let text = r#"{"edit":"relief","object":2,"depth_mm":0.5,"image":"knurl.png"}"#;
    let edit: Edit = serde_json::from_str(text).expect("a relief needs a depth and a picture");
    assert_eq!(
        edit,
        Edit::Relief {
            object: ObjectId(2),
            depth_mm: 0.5,
            image: "knurl.png".into(),
            tile_mm: 12.0,
            angle_deg: 0.0,
            invert: false,
            symmetric: false,
            smoothing_px: 0.0,
            hold_bottom_deg: 0.0,
            hold_top_deg: 0.0,
            precision: 0.5,
        }
    );
}

#[test]
fn a_hollow_written_by_hand_reads_the_settings_it_carries() {
    let text = r#"{"edit":"hollow","object":2,"settings":{"thickness_mm":2.0,"mode":"internal",
        "precision":0.5,"infill_on":false,"infill":{"kind":"hive","cell_mm":6.0,"density":0.3,
        "wall_mm":null}}}"#;
    let parsed = serde_json::from_str::<Edit>(text);
    let Ok(Edit::Hollow {
        object,
        settings,
        ref keep_solid,
        keep_solid_reach_mm: None,
    }) = parsed
    else {
        panic!("a hollow with its numbers is an edit: {parsed:?}");
    };
    assert!(keep_solid.is_empty(), "a hollow names no wall kept solid");
    assert_eq!(object, ObjectId(2));
    assert_eq!(settings.thickness_mm, 2.0);
    assert!(!settings.open_floor, "an open floor is left out as off");
}

#[test]
fn an_edit_of_an_unknown_kind_is_refused() {
    let text = r#"{"edit": "melt", "object": 3}"#;
    assert!(serde_json::from_str::<Edit>(text).is_err());
}

fn kind() -> impl Strategy<Value = Option<JointKind>> {
    prop::option::of(prop::sample::select(vec![
        JointKind::Pins,
        JointKind::Dowels,
        JointKind::Magnets,
        JointKind::Key,
        JointKind::Frustum,
        JointKind::Rod,
        JointKind::Dovetail,
        JointKind::Ball,
    ]))
}

proptest! {
    #[test]
    fn an_edit_comes_back_from_json_as_it_went(
        object in 1u64..1_000,
        normal in prop::array::uniform3(-1.0f32..1.0),
        at_mm in -500.0f32..500.0,
        keep in prop::sample::select(Keep::ALL.to_vec()),
        kind in kind(),
        lay_flat: bool,
    ) {
        let edit = Edit::Cut {
            object: ObjectId(object),
            normal: Vec3::from(normal),
            at_mm,
            keep,
            joints: Joints { kind, ..Joints::default() },
            lay_flat,
        };
        let text = serde_json::to_string(&edit).expect("an edit serialises");
        let back: Edit = serde_json::from_str(&text).expect("what was written reads");
        prop_assert_eq!(back, edit);
    }

    #[test]
    fn a_placement_comes_back_from_json_as_it_went(
        object in 1u64..1_000,
        x in -500.0f32..500.0,
        y in -500.0f32..500.0,
        z in -500.0f32..500.0,
        which in 0usize..3,
    ) {
        let (object, v) = (ObjectId(object), Vec3::new(x, y, z));
        let edit = match which {
            0 => Edit::Move { object, by_mm: v },
            1 => Edit::Rotate { object, degrees: v },
            _ => Edit::Scale { object, factors: v },
        };
        let text = serde_json::to_string(&edit).expect("an edit serialises");
        let back: Edit = serde_json::from_str(&text).expect("what was written reads");
        prop_assert_eq!(back, edit);
    }
}

mod standing;

#[test]
fn the_placing_edits_written_by_hand_read_with_the_window_clearance() {
    let room = Room::of([5.0, 0.0], [140.0, 80.0]);
    let made: Edit = serde_json::from_str(
        r#"{"edit":"make-room","objects":[2,3],"low_mm":[5,0],"plate_mm":[140,80]}"#,
    )
    .expect("a bare make-room is valid JSON");
    let cleared: Edit =
        serde_json::from_str(r#"{"edit":"clear-the-way","low_mm":[5,0],"plate_mm":[140,80]}"#)
            .expect("a bare clear-the-way is valid JSON");
    let copy: Edit = serde_json::from_str(
        r#"{"edit":"copy","object":2,"mirror":"x","low_mm":[5,0],"plate_mm":[140,80]}"#,
    )
    .expect("a mirrored copy is valid JSON");
    let array: Edit = serde_json::from_str(
        r#"{"edit":"array","object":2,"columns":3,"rows":2,"low_mm":[5,0],"plate_mm":[140,80]}"#,
    )
    .expect("an array is valid JSON");

    assert_eq!(
        made,
        Edit::MakeRoom {
            objects: vec![ObjectId(2), ObjectId(3)],
            unplaced: Vec::new(),
            room
        }
    );
    assert_eq!(cleared, Edit::ClearTheWay { room });
    assert_eq!(
        copy,
        Edit::Copy {
            object: ObjectId(2),
            mirror: Some(Axis::X),
            room
        }
    );
    assert_eq!(
        array,
        Edit::Array {
            object: ObjectId(2),
            columns: 3,
            rows: 2,
            room
        }
    );
}

#[test]
fn an_arrange_works_in_the_room_its_loose_fields_name_and_a_move_in_none() {
    let arrange = Edit::Arrange {
        room: Room {
            clearance_mm: 2.0,
            ..Room::of([5.0, 0.0], [140.0, 80.0])
        },
    };
    let room = Room {
        clearance_mm: 2.0,
        ..Room::of([5.0, 0.0], [140.0, 80.0])
    };
    let moved = Edit::Move {
        object: ObjectId(1),
        by_mm: Vec3::X,
    };
    assert_eq!(arrange.room(), Some(room));
    assert_eq!(Edit::ClearTheWay { room }.room(), Some(room));
    assert_eq!(moved.room(), None);
}
