use core_edit::PartsPrecision;
use core_edit::{Edit, PartCuts};
use core_geometry::{Mesh, Vec3, diagnose, signed_volume, transform_mesh};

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

/// What the Joints step shows each seam of `read` takes of `joints_of` its loop's place, read
/// beside the others, by that place.
fn fits_beside<'j>(read: &CutSeams, joints_of: impl Fn(usize) -> &'j Joints) -> Vec<Fit> {
    let mut fits = vec![Fit::default(); read.seams.len()];
    read.beside().plan_in_turn(&joints_of, |_, at, nearby| {
        let seam = read.seams[at].as_ref().and_then(|seam| seam.as_ref().ok());
        let seam = seam.expect("a loop the plan is asked of cut a seam that takes a joint");
        let (fit, _) = seam
            .fit(joints_of(at), nearby)
            .expect("the joint has sizes");
        fits[at] = fit.clone();
        fit.claims
    });
    fits
}

fn placed(document: &Document, id: ObjectId) -> Mesh {
    let (state, meshes) = document.object(id).expect("an added object is there");
    transform_mesh(&meshes.source, state.transform)
}

#[test]
fn a_dumbbell_comes_apart_in_two_parts_holding_all_it_held() {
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
        "the fewest parts of a dumbbell are a ball and the rest"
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
fn a_cut_into_parts_found_reports_the_loops_it_cut_along() {
    let mut document = Document::from_project(dumbbell());
    let found = loops_of(&document, OBJECT, PartsPrecision::Low, Cancel::never())
        .expect("the dumbbell is on the plate");

    let applied = apply(
        &mut document,
        &parts_at(PartsPrecision::Low),
        Cancel::never(),
    )
    .expect("the dumbbell's rod is cut across");

    let Report::Parts { loops, .. } = &applied.report else {
        panic!("a cut into parts reports parts, not {:?}", applied.report);
    };
    let found: Vec<Vec<Vec3>> = (found.iter())
        .map(|rings| rings[0].points.clone())
        .collect();
    assert!(!found.is_empty(), "the dumbbell's rod is a loop");
    assert_eq!(loops, &found, "each loop as painting found it, in order");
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
    let read = joinable_parts(
        &model,
        &loops,
        &CutSeams::default(),
        Cancel::never(),
        OBJECT,
    )
    .expect("the rod is cut");
    assert_eq!(read.seams.len(), 2, "one a loop");
    assert!(read.seams[1].is_none(), "the second cuts nothing");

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
    let fits = fits_beside(&read, |_| &joints);
    assert!(placed > 0, "a 6 mm rod takes a dowel");
    assert_eq!((fits[0].placed, failed), (placed, vec![1]));
}

#[test]
fn seams_given_up_on_are_a_cancelled_edit() {
    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let given_up = || true;
    let before = CutSeams::default();
    let held = joinable_parts(
        &model,
        &[Vec::new()],
        &before,
        Cancel::when(&given_up),
        OBJECT,
    );
    assert!(matches!(held, Err(ApplyError::Cancelled)));
}

#[test]
fn a_moved_loop_is_cut_again_and_the_others_are_kept() {
    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let printed = parts_mesh(&model, OBJECT).expect("it has faces");
    let found = found_loops(&printed, PartsPrecision::Low, Cancel::never(), OBJECT)
        .expect("the dumbbell has faces");
    let across = found[0][0].clone();
    // The rod runs 30 mm along X; its found loop goes round its middle.
    let ring = |x_mm: f32| {
        let points = (across.points.iter())
            .map(|point| *point + core_geometry::Vec3::X * x_mm)
            .collect();
        vec![CutLine {
            points,
            shape: LineShape::Loop,
        }]
    };
    let rod = |seams: &CutSeams, at: usize| {
        let seam = seams.seams[at].as_ref().expect("the ring cuts the rod");
        Arc::clone(seam.as_ref().expect("across the rod is a flat seam"))
    };
    let cut = |loops: &[Vec<CutLine>], before: &CutSeams| {
        joinable_parts(&model, loops, before, Cancel::never(), OBJECT).expect("the rod is cut")
    };
    let first = cut(&[ring(-8.0)], &CutSeams::default());
    let again = cut(&[ring(-8.0), ring(8.0)], &first);
    assert!(
        Arc::ptr_eq(&rod(&first, 0), &rod(&again, 0)),
        "the first loop is the same, so its seam is kept"
    );
    // The first loop is cut first, and the second on what it leaves: 16 mm away, past the span
    // of a 6 mm rod's ring, so the second keeps its seam.
    let moved = cut(&[ring(-7.0), ring(8.0)], &again);
    assert!(
        !Arc::ptr_eq(&rod(&again, 0), &rod(&moved, 0)),
        "the moved loop is cut again"
    );
    assert!(
        Arc::ptr_eq(&rod(&again, 1), &rod(&moved, 1)),
        "the loop far from it keeps its seam"
    );
    let near = cut(&[ring(6.0), ring(8.0)], &moved);
    assert!(
        !Arc::ptr_eq(&rod(&moved, 1), &rod(&near, 1)),
        "a loop moved up to one cut after it cuts that one again"
    );
    let exact = cut(&[ring(6.0), ring(8.0)], &CutSeams::default());
    for at in 0..2 {
        let (area, want) = (
            rod(&near, at).face().surface_area(),
            rod(&exact, at).face().surface_area(),
        );
        // A seam across the 6 mm rod is a disc of 28.3 mm².
        assert!(
            (area - want).abs() < 0.01 * want,
            "seam {at}: {area} mm² against {want} mm² cut in turn"
        );
    }
}

#[test]
fn each_seam_is_joined_as_the_joints_step_reads_it() {
    use core_joint::JointKind;

    let document = Document::from_project(dumbbell());
    let model = line_model(&document, OBJECT).expect("the dumbbell is on the plate");
    let printed = parts_mesh(&model, OBJECT).expect("it has faces");
    let found = found_loops(&printed, PartsPrecision::Low, Cancel::never(), OBJECT)
        .expect("the dumbbell has faces");
    // Two rings round the rod 1 mm apart: the second is cut through the first one's joint.
    let ring = |x_mm: f32| {
        let points = (found[0][0].points.iter())
            .map(|point| *point + core_geometry::Vec3::X * x_mm)
            .collect();
        vec![CutLine {
            points,
            shape: LineShape::Loop,
        }]
    };
    let loops = vec![ring(-4.0), ring(-3.0)];
    let read = joinable_parts(
        &model,
        &loops,
        &CutSeams::default(),
        Cancel::never(),
        OBJECT,
    )
    .expect("the rod is cut twice");
    let cuts = PartCuts::Drawn {
        loops: loops.clone(),
    };
    for kind in [JointKind::Frustum, JointKind::Dowels, JointKind::Pins] {
        let joints = Joints {
            kind: Some(kind),
            ..Joints::default()
        };
        let shown: usize = fits_beside(&read, |_| &joints)
            .iter()
            .map(|fit| fit.placed)
            .sum();
        let asked = PartsAsked {
            cuts: &cuts,
            joints,
            own_joints: &[],
        };
        let (pieces, report) =
            cut_into_parts(&model, &asked, Cancel::never(), OBJECT).expect("the rod is cut");
        let Report::Parts { placed, .. } = report else {
            panic!("a cut into parts reports parts");
        };
        assert_eq!(placed, shown, "{kind:?}: the fixings shown are those cut");
        for piece in &pieces {
            assert!(
                diagnose(&piece.mesh).is_closed(),
                "{kind:?}: {:?}",
                piece.role
            );
        }
    }
}

#[test]
fn the_loops_found_are_those_a_cut_into_parts_cuts_along() {
    let document = Document::from_project(dumbbell());
    let loops = loops_of(&document, OBJECT, PartsPrecision::Low, Cancel::never())
        .expect("the dumbbell paints");
    assert_eq!(
        loops.len(),
        1,
        "one loop round the rod parts a ball from the rest"
    );

    let missing = loops_of(
        &document,
        ObjectId(99),
        PartsPrecision::Low,
        Cancel::never(),
    );
    assert_eq!(missing.map(|_| ()), Err(ApplyError::NoObject(ObjectId(99))));
}

mod nearby;
