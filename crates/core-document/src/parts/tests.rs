use core_edit::PartsPrecision;
use core_edit::{Edit, PartCuts};
use core_geometry::{Mesh, diagnose, signed_volume, transform_mesh};

use super::*;
use crate::apply::apply;
use crate::fixtures::{cube, dumbbell};

const OBJECT: ObjectId = ObjectId(1);

fn parts_at(precision: PartsPrecision) -> Edit {
    Edit::Parts {
        object: OBJECT,
        cuts: PartCuts::Found { precision },
        joints: Joints::default(),
        own_joints: Vec::new(),
    }
}

fn placed(document: &Document, id: ObjectId) -> Mesh {
    let (state, meshes) = document.object(id).expect("an added object is there");
    transform_mesh(&meshes.source, state.transform)
}

#[test]
fn a_dumbbell_comes_apart_in_two_halves_holding_all_it_held() {
    let mut document = Document::from_project(dumbbell());
    let whole = signed_volume(&placed(&document, OBJECT));

    let applied = apply(
        &mut document,
        &parts_at(PartsPrecision::Low),
        Cancel::never(),
    )
    .expect("the dumbbell's rod is cut across");

    let Report::Parts { parts, failed, .. } = &applied.report else {
        panic!("a cut into parts reports parts, not {:?}", applied.report);
    };
    assert_eq!(
        (*parts, failed.as_slice()),
        (2, &[][..]),
        "the fewest parts of a symmetric body are its halves"
    );
    assert_eq!(applied.removed, [OBJECT]);
    let mut sum = 0.0;
    for (id, role) in &applied.added {
        assert!(
            matches!(role, Role::Part(_)),
            "only parts come of plain seams, not {role:?}"
        );
        let mesh = placed(&document, *id);
        assert!(diagnose(&mesh).is_closed(), "part {id:?} is closed");
        sum += signed_volume(&mesh);
    }
    // The film meets the surface across a fold: a few thousandths of the whole may move.
    assert!(
        (sum - whole).abs() < 1e-3 * whole,
        "the parts hold {sum} mm³, the dumbbell {whole}"
    );
}

#[test]
fn a_cube_comes_to_one_part_and_is_left_as_it_was() {
    let mut document = Document::from_project(cube());

    let refused = apply(
        &mut document,
        &parts_at(PartsPrecision::Low),
        Cancel::never(),
    );

    assert_eq!(refused.map(|_| ()), Err(ApplyError::NoParts(OBJECT)));
    assert!(document.object(OBJECT).is_some(), "the cube is still there");
}

#[test]
fn loops_given_by_hand_are_cut_in_their_order() {
    let mut document = Document::from_project(dumbbell());
    let (printed, _) = line_model(&document, OBJECT)
        .and_then(|model| model.placed(OBJECT))
        .expect("the dumbbell is on the plate");
    let welded = weld(&printed, DEFAULT_WELD_TOLERANCE).mesh;
    let loops = found_loops(&welded, PartsPrecision::Middle, Cancel::never(), OBJECT)
        .expect("the dumbbell has faces");
    let edit = Edit::Parts {
        object: OBJECT,
        cuts: PartCuts::Drawn {
            loops: loops.into_iter().take(1).collect(),
        },
        joints: Joints::default(),
        own_joints: Vec::new(),
    };

    let applied = apply(&mut document, &edit, Cancel::never()).expect("the first loop is cut");

    assert!(
        matches!(applied.report, Report::Parts { parts: 2, .. }),
        "{:?}",
        applied.report
    );
}

#[test]
fn a_watched_cut_into_parts_counts_every_loop_it_cuts() {
    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let progress = core_volume::Progress::default();
    let cuts = PartCuts::Found {
        precision: PartsPrecision::Low,
    };
    let asked = PartsAsked {
        cuts: &cuts,
        joints: Joints::default(),
        own_joints: &[],
    };

    cut_into_parts(&model, &asked, Cancel::never().reporting(&progress), OBJECT)
        .expect("the dumbbell's rod is cut across");

    assert_eq!(
        progress.read(),
        Some((Step::Parting, 1, 1)),
        "the one loop round the rod cut"
    );
}

#[test]
fn a_painting_given_up_is_a_cancelled_edit() {
    let given_up = || true;
    let found = found_loops(
        &core_geometry::cuboid(core_geometry::Vec3::ZERO, core_geometry::Vec3::ONE),
        PartsPrecision::Middle,
        Cancel::when(&given_up),
        OBJECT,
    );
    assert!(matches!(found, Err(ApplyError::Cancelled)), "{found:?}");
}

#[test]
fn the_seams_held_are_those_the_cut_into_parts_joins() {
    use core_joint::JointKind;

    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let printed = parts_mesh(&model, OBJECT).expect("it has faces");
    let mut loops = found_loops(&printed, PartsPrecision::Low, Cancel::never(), OBJECT)
        .expect("the dumbbell has faces");
    // A loop with no ring cuts nothing.
    loops.push(Vec::new());
    let held = joinable_parts(&model, &loops, Cancel::never(), OBJECT).expect("the rod is cut");
    assert_eq!(held.len(), 2, "one a loop");
    assert!(held[1].is_none(), "the second cuts nothing");

    let joints = Joints {
        kind: Some(JointKind::Dowels),
        ..Joints::default()
    };
    let cuts = PartCuts::Drawn { loops };
    let asked = PartsAsked {
        cuts: &cuts,
        joints: joints.clone(),
        own_joints: &[],
    };
    let (_, report) =
        cut_into_parts(&model, &asked, Cancel::never(), OBJECT).expect("the rod is cut across");
    let Report::Parts { placed, failed, .. } = report else {
        panic!("a cut into parts reports parts");
    };
    let joinable = held[0].as_ref().expect("the first cuts the rod");
    let joinable = joinable.as_ref().expect("across the rod is a flat seam");
    let (fit, _) = joinable.fit(&joints).expect("dowels have sizes");
    assert!(placed > 0, "a 6 mm rod takes a dowel");
    assert_eq!((fit.placed, failed), (placed, vec![1]));
}

#[test]
fn seams_given_up_on_are_a_cancelled_edit() {
    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let given_up = || true;
    let held = joinable_parts(&model, &[Vec::new()], Cancel::when(&given_up), OBJECT);
    assert!(matches!(held, Err(ApplyError::Cancelled)));
}
