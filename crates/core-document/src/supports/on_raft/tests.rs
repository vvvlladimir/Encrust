use core_edit::{Edit, Joints, Keep, ObjectId, Op, OrientAim};
use core_engine::project::{ObjectSupportState, Project};
use core_geometry::{Vec3, transform_mesh};
use core_volume::Cancel;
use printer_profiles::Raft;

use crate::apply::{Report, apply};
use crate::document::Document;
use crate::fixtures::cube;

const CUBE: ObjectId = ObjectId(1);
const RAFT_MM: f32 = 0.5;

fn supports() -> Edit {
    supports_anew(false)
}

fn supports_anew(anew: bool) -> Edit {
    Edit::Supports {
        object: CUBE,
        profile: Some("medium".to_owned()),
        at_mm: Vec::new(),
        only_at: false,
        cavity: false,
        shown_at: Vec::new(),
        clean_surface: false,
        anew,
    }
}

/// The fixture cube 5 mm up, on a plate whose raft is on and 0.5 mm thick.
fn lifted_cube_over_a_raft() -> Document {
    let mut project: Project = cube();
    project.manifest.objects[0].supports = ObjectSupportState::default();
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, 5.0);
    project.manifest.supports.raft = Some(Raft {
        enabled: true,
        thickness_mm: RAFT_MM,
        ..Raft::default()
    });
    Document::from_project(project)
}

fn lowest_mm(document: &Document) -> f32 {
    let (state, meshes) = document.object(CUBE).expect("the cube stays");
    let placed = transform_mesh(&meshes.source, state.transform);
    placed.aabb().expect("a cube has vertices").mins.z
}

#[test]
fn supports_on_a_raft_stand_the_model_up_by_its_thickness() {
    let mut document = lifted_cube_over_a_raft();

    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert!(
        !state.supports.grown.is_empty(),
        "trees stand under the cube"
    );
    assert!(
        (lowest_mm(&document) - 5.5).abs() < 1e-4,
        "5 mm of lift on a 0.5 mm raft stands the cube at 5.5, got {}",
        lowest_mm(&document)
    );
    assert!(
        (state.supports.raft_lift_mm - RAFT_MM).abs() < f32::EPSILON,
        "the project keeps the raft's 0.5 mm of the height, got {}",
        state.supports.raft_lift_mm
    );
}

#[test]
fn supports_asked_again_do_not_stand_the_model_up_twice() {
    let mut document = lifted_cube_over_a_raft();

    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    apply(&mut document, &supports(), Cancel::never()).expect("and supported again");

    assert!(
        (lowest_mm(&document) - 5.5).abs() < 1e-4,
        "the raft lifts the cube once, to 5.5, got {}",
        lowest_mm(&document)
    );
}

fn orient() -> Edit {
    Edit::Orient {
        object: CUBE,
        goal: OrientAim::FewestSupports,
        max_tilt_deg: None,
        clean_surface: false,
        pick: 0,
        plate_mm: None,
        low_mm: [0.0, 0.0],
        printer: None,
        resin: None,
        keep_clear_mm: Vec::new(),
        keep_clear_radius_mm: None,
        keep_clear_seen_deg: None,
        lift_mm: None,
    }
}

#[test]
fn a_supported_model_oriented_stands_on_its_raft_again() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");

    let applied = apply(&mut document, &orient(), Cancel::never()).expect("a cube turns");

    let Report::Oriented { on_plate, .. } = applied.report else {
        panic!("orienting reports a pose: {:?}", applied.report);
    };
    // The medium profile lifts a pose not set on the plate by 2 mm.
    let pose_mm = if on_plate { 0.0 } else { 2.0 };
    assert!(
        (lowest_mm(&document) - pose_mm - RAFT_MM).abs() < 1e-4,
        "the pose's {pose_mm} mm and the raft's 0.5 mm, got {}",
        lowest_mm(&document)
    );
}

fn lowest_of_all_mm(document: &Document) -> Vec<f32> {
    (document.ids().into_iter())
        .map(|id| {
            let (state, meshes) = document.object(id).expect("listed ids stand");
            let placed = transform_mesh(&meshes.source, state.transform);
            placed.aabb().expect("a piece has vertices").mins.z
        })
        .collect()
}

fn mend() -> Edit {
    Edit::Mend {
        object: CUBE,
        flip_faces: vec![0],
        drop_faces: Vec::new(),
        drop_shells: Vec::new(),
        bridge: Vec::new(),
    }
}

#[test]
fn a_model_mended_keeps_its_supports_on_the_raft_and_goes_up_no_more() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");

    apply(&mut document, &mend(), Cancel::never()).expect("a face turns");
    assert!(
        (lowest_mm(&document) - 5.5).abs() < 1e-4,
        "its supports kept, the cube stays on the raft at 5.5, got {}",
        lowest_mm(&document)
    );

    apply(&mut document, &supports(), Cancel::never()).expect("and is supported again");
    assert!(
        (lowest_mm(&document) - 5.5).abs() < 1e-4,
        "supported again it stands on the raft once, at 5.5, got {}",
        lowest_mm(&document)
    );
}

#[test]
fn pieces_cut_off_a_model_on_a_raft_come_down_off_it() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let cut = Edit::Cut {
        object: CUBE,
        normal: Vec3::X,
        at_mm: 5.0,
        keep: Keep::Both,
        joints: Joints::default(),
        lay_flat: false,
    };

    apply(&mut document, &cut, Cancel::never()).expect("a cube cuts in two");

    for lowest in lowest_of_all_mm(&document) {
        assert!(
            (lowest - 5.0).abs() < 1e-4,
            "each half, on no supports, stands at the cube's 5 mm lift, got {lowest}"
        );
    }
}

#[test]
fn a_supported_model_turned_with_no_lift_asked_stands_on_its_raft_again() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let turn = Edit::Rotate {
        object: CUBE,
        degrees: Vec3::new(0.0, 0.0, 90.0),
    };

    apply(&mut document, &turn, Cancel::never()).expect("a cube turns");

    assert!(
        (lowest_mm(&document) - RAFT_MM).abs() < 1e-4,
        "turned, the cube stands on the plate and the raft lifts it 0.5, got {}",
        lowest_mm(&document)
    );
}

/// The fixture cube asked to stand 1 mm over a 2 mm raft, on frozen trees alone.
fn low_cube_on_frozen_trees() -> Document {
    let mut project = lifted_cube_over_a_raft().into_project();
    let raft = project.manifest.supports.raft.as_mut();
    raft.expect("the plate has a raft").thickness_mm = 2.0;
    let mut document = Document::from_project(project);
    let lift = Edit::Lift {
        object: CUBE,
        lift_mm: 1.0,
    };
    apply(&mut document, &lift, Cancel::never()).expect("a cube is lifted");
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let mut project = document.into_project();
    let held = &mut project.manifest.objects[0].supports;
    held.frozen = std::mem::take(&mut held.grown);
    held.points.clear();
    Document::from_project(project)
}

#[test]
fn frozen_trees_too_short_off_the_raft_stay_as_the_model_on_it_turns_about_up() {
    let mut document = low_cube_on_frozen_trees();
    let frozen = |document: &Document| {
        let (state, _) = document.object(CUBE).expect("the cube stays");
        state.supports.frozen.len()
    };
    let before = frozen(&document);
    assert!(before > 0, "the cube stands on frozen trees");
    let turn = Edit::Rotate {
        object: CUBE,
        degrees: Vec3::new(0.0, 0.0, 90.0),
    };

    apply(&mut document, &turn, Cancel::never()).expect("a cube turns");

    assert!(
        (lowest_mm(&document) - 3.0).abs() < 1e-4,
        "1 mm of lift on a 2 mm raft is 3, got {}",
        lowest_mm(&document)
    );
    assert_eq!(
        frozen(&document),
        before,
        "it stands as high as before, so every frozen tree stays"
    );
}

#[test]
fn frozen_trees_stay_as_a_model_no_raft_was_noted_under_is_lifted() {
    let mut project = low_cube_on_frozen_trees().into_project();
    let held = &mut project.manifest.objects[0].supports;
    // A project written before the raft's lift was kept reads as one no raft has lifted.
    held.raft_lift_mm = 0.0;
    let before = held.frozen.len();
    let mut document = Document::from_project(project);
    let lift = Edit::Lift {
        object: CUBE,
        lift_mm: 1.0,
    };

    apply(&mut document, &lift, Cancel::never()).expect("a cube is lifted");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert_eq!(
        state.supports.frozen.len(),
        before,
        "it stands at 3 mm as before, so every frozen tree stays"
    );
    assert!(
        (lowest_mm(&document) - 3.0).abs() < 1e-4,
        "1 mm of lift on a 2 mm raft is 3, got {}",
        lowest_mm(&document)
    );
}

#[test]
fn pieces_laid_flat_off_a_model_on_a_raft_stay_on_the_plate() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let cut = Edit::Cut {
        object: CUBE,
        normal: Vec3::X,
        at_mm: 5.0,
        keep: Keep::Both,
        joints: Joints::default(),
        lay_flat: true,
    };

    apply(&mut document, &cut, Cancel::never()).expect("a cube cuts in two");

    for lowest in lowest_of_all_mm(&document) {
        assert!(
            lowest.abs() < 1e-4,
            "each half lies on the plate at 0, got {lowest}"
        );
    }
}

#[test]
fn a_model_on_a_raft_joined_to_one_on_the_plate_stays_on_the_plate() {
    let mut document = lifted_cube_over_a_raft();
    let copy = Edit::Duplicate {
        object: CUBE,
        offset_mm: Vec3::new(5.0, 0.0, -5.0),
    };
    apply(&mut document, &copy, Cancel::never()).expect("a cube is copied");
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let union = Edit::Combine {
        objects: document.ids(),
        op: Op::Union,
        toward: None,
    };

    apply(&mut document, &union, Cancel::never()).expect("two cubes join");

    for lowest in lowest_of_all_mm(&document) {
        assert!(
            lowest.abs() < 1e-4,
            "the copy stood on the plate, so the joined body does, got {lowest}"
        );
    }
}

#[test]
fn a_model_on_a_raft_joined_to_a_lower_one_off_it_stays_where_it_is() {
    let mut document = lifted_cube_over_a_raft();
    let copy = Edit::Duplicate {
        object: CUBE,
        offset_mm: Vec3::new(5.0, 0.0, -1.0),
    };
    apply(&mut document, &copy, Cancel::never()).expect("a cube is copied");
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let union = Edit::Combine {
        objects: document.ids(),
        op: Op::Union,
        toward: None,
    };

    apply(&mut document, &union, Cancel::never()).expect("two cubes join");

    for lowest in lowest_of_all_mm(&document) {
        assert!(
            (lowest - 4.0).abs() < 1e-4,
            "the copy, on no raft, stood lowest at 4 mm, so the joined body does, got {lowest}"
        );
    }
}

#[test]
fn supports_grown_anew_with_no_raft_land_on_the_plate_not_under_it() {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let mut project = document.into_project();
    project.manifest.supports.raft = None;
    let mut document = Document::from_project(project);

    apply(&mut document, &supports_anew(true), Cancel::never())
        .expect("and supported anew with no raft");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert!(
        (lowest_mm(&document) - 5.0).abs() < 1e-4,
        "with no raft the cube stands at its 5 mm of lift, got {}",
        lowest_mm(&document)
    );
    assert!(
        !state.supports.points.is_empty(),
        "the cube keeps its supports"
    );
    let matrix = state.transform.to_matrix();
    for tree in &state.supports.grown {
        let base_mm = tree.moved(matrix).landing().base.z;
        assert!(
            base_mm > -1e-4,
            "a tree lands on the plate at 0, not under it, got {base_mm}"
        );
    }
}

/// The lifted cube, supported on its 0.5 mm raft, then moved by hand to stand `low_mm` up.
fn cube_lowered_to(low_mm: f32) -> Document {
    let mut document = lifted_cube_over_a_raft();
    apply(&mut document, &supports(), Cancel::never()).expect("a lifted cube is supported");
    let down = Edit::Move {
        object: CUBE,
        by_mm: Vec3::Z * (low_mm - 5.5),
    };
    apply(&mut document, &down, Cancel::never()).expect("a cube moves");
    document
}

#[test]
fn a_model_lowered_into_its_raft_stands_on_the_plate_when_the_raft_goes() {
    let mut project = cube_lowered_to(0.2).into_project();
    project.manifest.supports.raft = None;
    let mut document = Document::from_project(project);
    let aside = Edit::Move {
        object: CUBE,
        by_mm: Vec3::X,
    };

    apply(&mut document, &aside, Cancel::never()).expect("a cube moves");

    assert!(
        lowest_mm(&document).abs() < 1e-4,
        "0.2 mm up, it comes down to the plate and not 0.5 under it, got {}",
        lowest_mm(&document)
    );
}

#[test]
fn halves_of_a_model_lowered_into_its_raft_come_down_together() {
    let mut document = cube_lowered_to(0.2);
    let cut = Edit::Cut {
        object: CUBE,
        normal: Vec3::Z,
        at_mm: 5.0,
        keep: Keep::Both,
        joints: Joints::default(),
        lay_flat: false,
    };

    apply(&mut document, &cut, Cancel::never()).expect("a cube cuts in two");

    let mut lowest = lowest_of_all_mm(&document);
    lowest.sort_by(f32::total_cmp);
    assert_eq!(lowest.len(), 2);
    assert!(
        lowest[0].abs() < 1e-4 && (lowest[1] - 4.8).abs() < 1e-4,
        "both come down the 0.2 mm to the plate, so the cut at 5 is at 4.8, got {lowest:?}"
    );
}
