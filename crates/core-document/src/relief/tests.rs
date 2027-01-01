use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::Ordering::Relaxed;

use core_edit::Edit;
use core_geometry::{Scalar, signed_volume};

use super::*;
use crate::apply::apply;
use crate::fixtures::{
    SIDE_MM, cavity_faces_outside, cavity_mm3_of, cube, hollow_cube, hollow_cube_as,
};
use crate::hollow::CavityThrough;
use core_volume::HollowMode;

const CUBE: ObjectId = ObjectId(1);
/// How far a 0.5 mm relief may move a face, with a lattice's rounding on top, mm.
const BOUNDS_MM: Scalar = 0.6;

/// A black-and-white checker of 2 by 2 squares as a 24-bit BMP, in a file of its own.
fn checker_picture(name: &str) -> PathBuf {
    const SIDE_PX: u32 = 16;
    let mut bytes = Vec::new();
    let pixels = SIDE_PX * SIDE_PX * 3;
    bytes.extend_from_slice(b"BM");
    bytes.extend_from_slice(&(54 + pixels).to_le_bytes());
    bytes.extend_from_slice(&[0; 4]);
    bytes.extend_from_slice(&54u32.to_le_bytes());
    bytes.extend_from_slice(&40u32.to_le_bytes());
    bytes.extend_from_slice(&SIDE_PX.to_le_bytes());
    bytes.extend_from_slice(&SIDE_PX.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&24u16.to_le_bytes());
    bytes.extend_from_slice(&[0; 24]);
    for row in 0..SIDE_PX {
        for column in 0..SIDE_PX {
            let white = (row / 8 + column / 8) % 2 == 0;
            bytes.extend_from_slice(&[if white { 255 } else { 0 }; 3]);
        }
    }
    let path = std::env::temp_dir().join(format!("{}-{name}.bmp", std::process::id()));
    std::fs::write(&path, bytes).expect("the temp folder takes a file");
    path
}

fn relief_of(image: PathBuf) -> Edit {
    sunk_by(image, 0.5)
}

/// A relief of `image` pressed `depth_mm` deep, a negative depth sinking it in.
fn sunk_by(image: PathBuf, depth_mm: Scalar) -> Edit {
    Edit::Relief {
        object: CUBE,
        depth_mm,
        image,
        tile_mm: 5.0,
        angle_deg: 0.0,
        invert: false,
        symmetric: false,
        smoothing_px: 0.0,
        hold_bottom_deg: 0.0,
        hold_top_deg: 0.0,
        precision: 0.5,
    }
}

#[test]
fn a_checker_pressed_into_a_cube_changes_its_volume_and_keeps_its_bounds() {
    let mut document = Document::from_project(cube());
    let picture = checker_picture("checker");

    let applied = apply(&mut document, &relief_of(picture.clone()), Cancel::never())
        .expect("a readable picture presses into a cube");
    std::fs::remove_file(&picture).expect("the picture is there to remove");

    let (_, meshes) = document.object(CUBE).expect("the cube stays on the plate");
    let volume = signed_volume(&meshes.source);
    let wanted = SIDE_MM.powi(3);
    assert!(
        (volume - wanted).abs() > 1.0,
        "a 0.5 mm checker moves more than 1 mm³ of the cube's {wanted}, got {volume}"
    );
    let bounds = meshes.source.aabb().expect("the pressed cube has faces");
    for axis in 0..3 {
        assert!(
            bounds.mins[axis].abs() <= BOUNDS_MM
                && (bounds.maxs[axis] - SIDE_MM).abs() <= BOUNDS_MM,
            "the bounds stay within {BOUNDS_MM} mm of 0..{SIDE_MM}: {bounds:?}"
        );
    }
    assert!(matches!(applied.report, Report::Relieved { .. }));
}

#[test]
fn a_picture_that_is_not_there_is_refused() {
    let mut document = Document::from_project(cube());
    let missing = std::env::temp_dir().join("encrust-no-such-picture.bmp");

    let error = apply(&mut document, &relief_of(missing), Cancel::never())
        .expect_err("there is no such file");

    assert!(matches!(error, ApplyError::BadPicture { .. }), "{error:?}");
}

#[test]
fn a_stopped_relief_is_cancelled() {
    let mut document = Document::from_project(cube());
    let picture = checker_picture("stopped");
    let stopped = || true;

    let error = apply(
        &mut document,
        &relief_of(picture.clone()),
        Cancel::when(&stopped),
    )
    .expect_err("a stopped run does not finish");
    std::fs::remove_file(&picture).expect("the picture is there to remove");

    assert_eq!(error, ApplyError::Cancelled);
}

#[test]
fn a_relief_stopped_while_cutting_the_cavity_again_leaves_the_cube_as_it_was() {
    let mut document = hollow_cube_as(HollowMode::Internal, true);
    let (state, meshes) = document.object(CUBE).expect("the cube is there");
    let (transform, source) = (state.transform, Arc::clone(&meshes.source));
    let picture = checker_picture("stopped-again");
    let progress = core_volume::Progress::default();
    let pressed = std::sync::atomic::AtomicBool::new(false);
    let at_the_hollow = || match progress.read() {
        Some((core_volume::Step::Preparing, ..)) => pressed.load(Relaxed),
        Some(_) => {
            pressed.store(true, Relaxed);
            false
        }
        None => false,
    };

    // An open floor is one with the outside, so its cavity is cut again.
    let error = apply(
        &mut document,
        &relief_of(picture.clone()),
        Cancel::when(&at_the_hollow).reporting(&progress),
    )
    .expect_err("the run is stopped once the hollow is built again");
    std::fs::remove_file(&picture).expect("the picture is there to remove");

    assert_eq!(error, ApplyError::Cancelled);
    let (after, meshes) = document.object(CUBE).expect("the cube stays");
    assert!(
        Arc::ptr_eq(&meshes.source, &source) && after.transform == transform,
        "a stopped relief leaves the cube's surface and place as they were"
    );
    assert!(
        after.hollow.built.is_some() && meshes.shell.is_some(),
        "the cube keeps its shell"
    );
}

#[test]
fn a_hollow_cube_pressed_keeps_its_cavity_and_its_holes() {
    let mut document = hollow_cube();
    let drilled = Edit::Drain {
        object: CUBE,
        at_mm: vec![core_geometry::Vec3::new(
            SIDE_MM / 2.0,
            SIDE_MM / 2.0,
            SIDE_MM,
        )],
        size: core_volume::HoleSize::default(),
        kind: core_volume::HoleKind::default(),
        auto: false,
        vent: false,
    };
    apply(&mut document, &drilled, Cancel::never()).expect("the top of the hollow cube drains");
    let cavity_faces = (document
        .object(CUBE)
        .and_then(|(state, _)| state.hollow.built.clone()))
    .map(|built| built.cavity_faces.len())
    .expect("the cube is hollow");
    let picture = checker_picture("hollow");

    let applied = apply(&mut document, &relief_of(picture.clone()), Cancel::never())
        .expect("a readable picture presses into a hollow cube");
    std::fs::remove_file(&picture).expect("the picture is there to remove");

    let Report::Relieved { cavity, .. } = applied.report else {
        panic!("a relief reports as one, got {:?}", applied.report);
    };
    assert_eq!(cavity, Some(CavityThrough::Kept));
    let (state, meshes) = document.object(CUBE).expect("the cube stays on the plate");
    let built = state.hollow.built.as_ref().expect("the cube stays hollow");
    assert_eq!(
        built.cavity_faces.len(),
        cavity_faces,
        "the cavity is the one cut"
    );
    assert!(meshes.shell.is_some());
    assert_eq!(
        state.hollow.drains.len(),
        1,
        "the hole is carried onto the new surface"
    );
}

#[test]
fn a_relief_sunk_through_the_wall_opens_the_cavity_it_keeps() {
    let mut document = hollow_cube();
    let cavity_mm3 = cavity_mm3_of(&document, CUBE).expect("the cube is hollow");
    let picture = checker_picture("sunk-through");

    let applied = apply(
        &mut document,
        &sunk_by(picture.clone(), -3.0),
        Cancel::never(),
    )
    .expect("a readable picture presses into a hollow cube");
    std::fs::remove_file(&picture).expect("the picture is there to remove");

    assert!(
        matches!(
            applied.report,
            Report::Relieved {
                cavity: Some(CavityThrough::Kept),
                ..
            }
        ),
        "3 mm through a 2 mm wall still keeps the cavity: {:?}",
        applied.report
    );
    let left_mm3 = cavity_mm3_of(&document, CUBE).expect("the cube stays hollow");
    assert!(
        left_mm3 < cavity_mm3 && left_mm3 > 0.0,
        "the relief cut through takes its share of the {cavity_mm3} mm³ saved; got {left_mm3}"
    );
    assert_eq!(
        cavity_faces_outside(&document, CUBE),
        0,
        "the relief opens the cavity, with no skin of it left across it"
    );
}

/// What a relief pressed into `document`'s cube made of its cavity, the picture named `name`.
fn relieved_cavity(mut document: Document, name: &str) -> (Document, Option<CavityThrough>) {
    let picture = checker_picture(name);
    let applied = apply(&mut document, &relief_of(picture.clone()), Cancel::never())
        .expect("a readable picture presses into a hollow cube");
    std::fs::remove_file(&picture).expect("the picture is there to remove");
    let Report::Relieved { cavity, .. } = applied.report else {
        panic!("a relief reports as one, got {:?}", applied.report);
    };
    let (state, meshes) = document.object(CUBE).expect("the cube stays on the plate");
    assert!(
        state.hollow.built.is_some() && meshes.shell.is_some(),
        "it stays hollow"
    );
    (document, cavity)
}

#[test]
fn a_relief_on_an_open_floor_cuts_the_cavity_again() {
    let (_, cavity) = relieved_cavity(hollow_cube_as(HollowMode::Internal, true), "open-floor");

    assert_eq!(
        cavity,
        Some(CavityThrough::CutAgain),
        "an open floor is one with the outside"
    );
}

#[test]
fn a_relief_on_a_mould_cuts_the_cavity_again() {
    let (_, cavity) = relieved_cavity(hollow_cube_as(HollowMode::External, false), "mould");

    assert_eq!(
        cavity,
        Some(CavityThrough::CutAgain),
        "a mould's cavity is the model"
    );
}

#[test]
fn a_relief_on_a_model_resized_since_it_was_hollowed_cuts_the_cavity_again() {
    let mut document = hollow_cube();
    let doubled = core_geometry::Transform {
        scale: core_geometry::Vec3::splat(2.0),
        ..core_geometry::Transform::default()
    };
    document.set_transform(CUBE, doubled);

    let (_, cavity) = relieved_cavity(document, "resized");

    assert_eq!(
        cavity,
        Some(CavityThrough::CutAgain),
        "the wall would double with the model"
    );
}

/// The cube 5 mm up on its lift, on a 0.5 mm raft, moved by `by_mm` and pressed with its bottom
/// held; how high it stands then, mm.
fn pressed_on_a_raft(by_mm: f32, name: &str) -> f32 {
    let mut project = cube();
    project.manifest.objects[0].supports = core_engine::project::ObjectSupportState::default();
    project.manifest.objects[0].transform.translation = core_geometry::Vec3::new(0.0, 0.0, 5.0);
    project.manifest.supports.raft = Some(printer_profiles::Raft {
        enabled: true,
        thickness_mm: 0.5,
        ..printer_profiles::Raft::default()
    });
    let mut document = Document::from_project(project);
    let supports = Edit::Supports {
        object: CUBE,
        profile: Some("medium".to_owned()),
        at_mm: Vec::new(),
        only_at: false,
        cavity: false,
        shown_at: Vec::new(),
        clean_surface: false,
        anew: false,
    };
    apply(&mut document, &supports, Cancel::never()).expect("a lifted cube is supported");
    let by_hand = Edit::Move {
        object: CUBE,
        by_mm: core_geometry::Vec3::Z * by_mm,
    };
    apply(&mut document, &by_hand, Cancel::never()).expect("a cube moves");

    let mut relief = relief_of(checker_picture(name));
    if let Edit::Relief {
        hold_bottom_deg, ..
    } = &mut relief
    {
        *hold_bottom_deg = 45.0;
    }
    apply(&mut document, &relief, Cancel::never()).expect("a checker presses in");

    let (state, meshes) = document.object(CUBE).expect("the cube stays");
    let bounds = core_geometry::placed_aabb(&meshes.source, state.transform);
    bounds.expect("a pressed cube has vertices").mins.z
}

#[test]
fn a_relief_takes_the_model_off_the_raft_with_its_supports() {
    let low_mm = pressed_on_a_raft(0.0, "raft");
    assert!(
        (low_mm - 5.0).abs() < 1e-3,
        "its supports gone, the cube stands at its 5 mm again, got {low_mm}"
    );
}

#[test]
fn a_relief_on_a_model_lowered_into_its_raft_leaves_it_on_the_plate() {
    let low_mm = pressed_on_a_raft(-5.3, "low-on-raft");
    assert!(
        low_mm.abs() < 1e-3,
        "0.2 mm up, it comes down to the plate and not 0.5 under it, got {low_mm}"
    );
}
