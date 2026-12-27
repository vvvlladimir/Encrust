use std::sync::Arc;

use core_edit::Edit;
use core_engine::project::{ObjectSupportState, SupportsMadeOn, supports_key};
use core_geometry::MendMethod;
use core_geometry::{Scalar, Transform, Vec3, cuboid, diagnose, signed_volume};
use core_supports::SupportPoint;
use core_volume::Cancel;
use printer_profiles::Raft;

use super::*;
use crate::apply::apply;
use crate::fixtures::{
    SIDE_MM, cube, cube_with_hole, cube_with_turned_face, cubes_with_plug, sheet,
};

/// What f32 sums over a cube's faces drift by, mm³.
const VOLUME_MM3: Scalar = 1e-2;
const CUBE: ObjectId = ObjectId(1);

fn mend_of(object: ObjectId, asked: MendAsked) -> Edit {
    Edit::Mend {
        object,
        flip_faces: asked.flip_faces,
        drop_faces: asked.drop_faces,
        drop_shells: asked.drop_shells,
        bridge: asked.bridge,
    }
}

fn source_of(document: &Document, id: ObjectId) -> Mesh {
    let (_, meshes) = document.object(id).expect("the object is on the plate");
    (*meshes.source).clone()
}

#[test]
fn a_cube_with_one_face_turned_is_closed_and_whole_again_once_that_face_is_flipped() {
    let mut document = Document::from_project(cube_with_turned_face(5));
    assert_ne!(
        diagnose(&source_of(&document, CUBE)).unbalanced_edges,
        0,
        "a turned face unbalances its edges"
    );
    let asked = MendAsked {
        flip_faces: vec![5],
        ..MendAsked::default()
    };

    let applied = apply(&mut document, &mend_of(CUBE, asked), Cancel::never())
        .expect("face 5 is on the cube");

    let mesh = source_of(&document, CUBE);
    let found = diagnose(&mesh);
    assert!(
        found.is_closed() && found.unbalanced_edges == 0,
        "{found:?}"
    );
    let volume = signed_volume(&mesh);
    let wanted = SIDE_MM.powi(3);
    assert!(
        (volume - wanted).abs() < VOLUME_MM3,
        "the cube holds {wanted} mm³, got {volume}"
    );
    assert!(applied.added.is_empty() && applied.removed.is_empty());
    assert_eq!(
        applied.report,
        Report::Mended(
            HandMended {
                faces_flipped: 1,
                ..HandMended::default()
            },
            Resurfaced::default()
        )
    );
}

/// The cube with a small one 40 mm beside it as its second shell, a support under each of
/// `under`, made on a grey resin over a 2 mm raft, on which it stands with no lift.
fn two_shells(under: &[Vec3]) -> Document {
    let mut project = cube();
    project.manifest.supports.raft = Some(Raft {
        enabled: true,
        thickness_mm: 2.0,
        ..Raft::default()
    });
    let mut document = Document::from_project(project);
    let mut mesh = source_of(&document, CUBE);
    let small = cuboid(Vec3::new(40.0, 0.0, 0.0), Vec3::new(42.0, 2.0, 2.0));
    mesh.append(&small);
    document.reshape(CUBE, mesh);
    let points: Vec<SupportPoint> = under.iter().copied().map(SupportPoint::new).collect();
    let made_on = supports_key(&points, &[]).map(|supports| SupportsMadeOn {
        resin: "grey".to_owned(),
        supports,
    });
    let state = ObjectSupportState {
        points,
        raft_lift_mm: 2.0,
        made_on,
        ..ObjectSupportState::default()
    };
    document.stand_supports(CUBE, state);
    document.set_transform(CUBE, Transform::from_translation(Vec3::Z * 2.0));
    document
}

fn small_dropped(document: &mut Document) -> Report {
    let asked = MendAsked {
        drop_shells: vec![2],
        ..MendAsked::default()
    };
    apply(document, &mend_of(CUBE, asked), Cancel::never())
        .expect("shell 2 is there")
        .report
}

#[test]
fn a_mend_keeps_the_supports_whose_surface_stays_with_their_raft_and_resin() {
    let mut document = two_shells(&[Vec3::new(1.0, 1.0, 0.0), Vec3::new(41.0, 1.0, 0.0)]);
    let Report::Mended(_, supports) = small_dropped(&mut document) else {
        panic!("a mend reports a mend");
    };
    assert_eq!((supports.removed, supports.regrown), (1, 0));
    let (state, _) = document.object(CUBE).expect("the cube");
    let kept = &state.supports;
    assert_eq!(kept.points.len(), 1);
    assert_eq!(kept.raft_lift_mm, 2.0);
    let key = supports_key(&kept.points, &kept.frozen);
    let resin = SupportsMadeOn::resin_of(kept.made_on.as_ref(), key);
    assert_eq!(resin, Some("grey"));
}

#[test]
fn an_object_whose_every_support_a_mend_removed_comes_down_by_its_raft() {
    let mut document = two_shells(&[Vec3::new(41.0, 1.0, 0.0)]);
    let height = |document: &Document| {
        let (state, _) = document.object(CUBE).expect("the cube");
        state.transform.translation.z
    };
    let before = height(&document);
    small_dropped(&mut document);
    let (state, _) = document.object(CUBE).expect("the cube");
    assert!(state.supports.points.is_empty());
    assert_eq!(state.supports.raft_lift_mm, 0.0);
    assert_eq!(height(&document), before - 2.0);
}

#[test]
fn an_object_lowered_into_its_raft_comes_down_no_further_than_the_plate_when_mended() {
    let mut document = two_shells(&[Vec3::new(41.0, 1.0, 0.0)]);
    document.set_transform(CUBE, Transform::from_translation(Vec3::Z * 0.5));

    small_dropped(&mut document);

    let (state, _) = document.object(CUBE).expect("the cube");
    let height_mm = state.transform.translation.z;
    assert!(
        height_mm.abs() < 1e-6,
        "half a millimetre up, it stands on the plate and not 1.5 mm under it, got {height_mm}"
    );
}

#[test]
fn an_object_a_hole_left_bare_on_its_raft_comes_down_by_it_when_mended() {
    let mut document = two_shells(&[Vec3::new(41.0, 1.0, 0.0)]);
    let height = |document: &Document| {
        let (state, _) = document.object(CUBE).expect("the cube");
        state.transform.translation.z
    };
    let before = height(&document);
    // A hole drilled through the one tip takes it away and leaves the raft's lift.
    document.set_drilled_supports(CUBE, (Vec::new(), Vec::new()));
    small_dropped(&mut document);
    let (state, _) = document.object(CUBE).expect("the cube");
    assert_eq!(state.supports.raft_lift_mm, 0.0);
    assert_eq!(height(&document), before - 2.0);
}

#[test]
fn face_thirteen_is_no_face_of_a_cube_of_twelve_and_leaves_the_cube() {
    let mut document = Document::from_project(cube());
    assert_eq!(source_of(&document, CUBE).faces.len(), 12);
    let asked = MendAsked {
        flip_faces: vec![13],
        ..MendAsked::default()
    };

    let error = apply(&mut document, &mend_of(CUBE, asked), Cancel::never())
        .expect_err("a cube has faces 0 to 11");

    assert_eq!(
        error,
        ApplyError::NoSuchFace {
            object: CUBE,
            number: 13
        }
    );
    assert_eq!(source_of(&document, CUBE).faces.len(), 12);
}

#[test]
fn a_second_shell_is_no_shell_of_one_cube() {
    let mut document = Document::from_project(cube());
    let asked = MendAsked {
        drop_shells: vec![2],
        ..MendAsked::default()
    };

    let error = apply(&mut document, &mend_of(CUBE, asked), Cancel::never())
        .expect_err("a cube is one shell");

    assert_eq!(
        error,
        ApplyError::NoSuchShell {
            object: CUBE,
            number: 2
        }
    );
}

#[test]
fn dropping_the_only_shell_is_refused() {
    let mut document = Document::from_project(cube());
    let asked = MendAsked {
        drop_shells: vec![1],
        ..MendAsked::default()
    };

    let error = apply(&mut document, &mend_of(CUBE, asked), Cancel::never())
        .expect_err("a cube is one shell");

    assert_eq!(error, ApplyError::NoFaceLeft(CUBE));
}

#[test]
fn a_bridge_of_an_edge_to_itself_is_refused_naming_the_edges() {
    let mut document = Document::from_project(cube());
    let asked = MendAsked {
        bridge: vec![[[0, 1], [1, 0]]],
        ..MendAsked::default()
    };

    let error = apply(&mut document, &mend_of(CUBE, asked), Cancel::never())
        .expect_err("an edge cannot be bridged to itself");

    assert!(
        matches!(
            error,
            ApplyError::NoBridge {
                object: CUBE,
                edges: [[0, 1], [1, 0]],
                ..
            }
        ),
        "{error:?}"
    );
}

#[test]
fn a_cube_with_a_face_removed_is_closed_by_repair() {
    let mut document = Document::from_project(cube_with_hole(3));
    assert!(!diagnose(&source_of(&document, CUBE)).is_closed());
    let edit = Edit::Repair {
        object: CUBE,
        method: RepairMethod::Mend(MendMethod::Repair),
        seam_tolerance_mm: None,
        smallest_shell_mm2: None,
    };

    let applied = apply(&mut document, &edit, Cancel::never()).expect("a hole is mended");

    let mesh = source_of(&document, CUBE);
    assert!(diagnose(&mesh).is_closed());
    let volume = signed_volume(&mesh);
    let wanted = SIDE_MM.powi(3);
    assert!(
        (volume - wanted).abs() < VOLUME_MM3,
        "the cube holds {wanted} mm³, got {volume}"
    );
    assert!(matches!(
        applied.report,
        Report::Repaired { wrapped: false, .. }
    ));
}

#[test]
fn a_repair_asked_to_stop_is_cancelled_and_leaves_the_cube() {
    let mut document = Document::from_project(cube_with_hole(3));
    let stopped = || true;
    let edit = Edit::Repair {
        object: CUBE,
        method: RepairMethod::Wrap,
        seam_tolerance_mm: None,
        smallest_shell_mm2: None,
    };

    let error = apply(&mut document, &edit, Cancel::when(&stopped))
        .expect_err("a stopped run does not finish");

    assert_eq!(error, ApplyError::Cancelled);
    assert!(!diagnose(&source_of(&document, CUBE)).is_closed());
}

#[test]
fn a_reshaped_object_keeps_its_id_and_the_plugs_laid_for_it() {
    let mut document = Document::from_project(cubes_with_plug());
    let asked = MendAsked {
        drop_faces: vec![0],
        ..MendAsked::default()
    };

    let applied = apply(&mut document, &mend_of(ObjectId(2), asked), Cancel::never())
        .expect("face 0 is on the cube");

    assert!(applied.removed.is_empty(), "the plug stays");
    assert!(document.object(ObjectId(3)).is_some());
    assert_eq!(source_of(&document, ObjectId(2)).faces.len(), 11);
    let project = document.into_project();
    assert_eq!(
        project.manifest.objects[2].plug_of,
        Some(1),
        "it still names the cube"
    );
}

#[test]
fn a_repair_takes_the_lengths_asked_and_the_windows_where_unset() {
    let window = RepairSettings::default().mend;

    let asked = repair_settings(Some(0.25), None).mend;

    assert!(
        (asked.seam_tolerance_mm - 0.25).abs() < 1e-9,
        "the seam asked, 0.25 mm"
    );
    assert!(
        (asked.smallest_shell_mm2 - window.smallest_shell_mm2).abs() < 1e-9,
        "the window's smallest shell, {} mm²",
        window.smallest_shell_mm2
    );
}

#[test]
fn a_repair_that_would_cancel_a_sheet_away_leaves_it_as_it_came() {
    let mut document = Document::from_project(sheet());
    let before = Arc::clone(&document.object(CUBE).expect("there").1.source);
    let edit = Edit::Repair {
        object: CUBE,
        method: RepairMethod::Mend(MendMethod::Repair),
        seam_tolerance_mm: None,
        smallest_shell_mm2: None,
    };

    let applied = apply(&mut document, &edit, Cancel::never()).expect("a sheet is looked at");

    let (_, meshes) = document.object(CUBE).expect("the sheet stays");
    assert!(
        Arc::ptr_eq(&meshes.source, &before),
        "the surface is the one it had: {applied:?}"
    );
}
