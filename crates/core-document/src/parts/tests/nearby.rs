//! Joints on cuts near one another, planned beside each other as the Joints step reads them.

use core_geometry::{Vec3, revolve, turns};
use core_joint::{JointKind, Refusal};

use super::*;

/// A cylinder 8 mm round and 30 mm tall, standing on the plate.
fn cylinder() -> CutModel {
    let rings: Vec<_> = (0..=30).map(|height| (height as f32, 8.0)).collect();
    CutModel {
        printed: Arc::new(revolve(
            Vec3::ZERO,
            Vec3::Z,
            &rings,
            &turns(48).collect::<Vec<_>>(),
        )),
        cuts: None,
        solid: None,
        transform: core_geometry::Transform::default(),
    }
}

/// A loop round the cylinder at `height_mm`.
fn ring(height_mm: f32) -> Vec<CutLine> {
    let points = turns(48)
        .map(|p| Vec3::new(8.0 * p.x, 8.0 * p.y, height_mm))
        .collect();
    vec![CutLine {
        shape: LineShape::Loop,
        points,
    }]
}

/// One 4 mm pin 6 mm long a seam, flipped as `flipped` says, at `at` where given.
fn pins(flipped: bool, at: &[Vec3]) -> Joints {
    let mut pins = Joints {
        kind: Some(JointKind::Pins),
        flipped,
        at: at.to_vec(),
        ..Joints::default()
    };
    pins.pegs.per_piece = 1;
    pins.pegs.auto_size = false;
    pins.pegs.keyed = false;
    pins
}

/// The parts of the cylinder cut at `heights`, each loop joined as `own` says, the report, and
/// what the Joints step showed of each.
fn cut_beside(heights: &[f32], own: &[Joints]) -> (Vec<Piece>, Report, Vec<Fit>) {
    let model = cylinder();
    let loops: Vec<_> = heights.iter().map(|height| ring(*height)).collect();
    let read = joinable_parts(
        &model,
        &loops,
        &CutSeams::default(),
        Cancel::never(),
        OBJECT,
    )
    .expect("each loop cuts the cylinder");
    let shown = fits_beside(&read, |at| &own[at]);
    let cuts = PartCuts::Drawn { loops };
    let own_joints: Vec<_> = own.iter().cloned().map(Some).collect();
    let asked = PartsAsked {
        cuts: &cuts,
        joints: Joints::default(),
        own_joints: &own_joints,
    };
    let (pieces, report) =
        cut_into_parts(&model, &asked, Cancel::never(), OBJECT).expect("each loop cuts it");
    (pieces, report, shown)
}

fn assert_apart(pieces: &[Piece], why: &str) {
    for (at, piece) in pieces.iter().enumerate() {
        for other in &pieces[..at] {
            let both = [piece.mesh.clone(), other.mesh.clone()];
            match core_volume::combine_exact(&both, core_volume::Boolean::Intersection) {
                Ok(mesh) => assert!(
                    signed_volume(&mesh).abs() < 0.01,
                    "{why}: expected no overlap to 0.01 mm³"
                ),
                Err(core_volume::VolumeError::NothingLeft) => (),
                Err(error) => panic!("{why}: closed cylinder parts intersect exactly: {error}"),
            }
        }
    }
}

#[test]
fn pins_on_cuts_4_mm_apart_leave_the_parts_room_to_meet_and_are_shown_as_cut() {
    for first in [false, true] {
        for second in [false, true] {
            let own = [pins(first, &[]), pins(second, &[])];
            let (pieces, report, shown) = cut_beside(&[13.0, 17.0], &own);
            let why = format!("flipped {first}, {second}");
            let Report::Parts {
                parts: 3,
                placed,
                unjoined,
                ..
            } = report
            else {
                panic!("{why}: two loops cut the cylinder in three, {report:?}");
            };
            let bare = shown.iter().filter(|fit| fit.placed == 0).count();
            assert_eq!(
                placed,
                shown.iter().map(|fit| fit.placed).sum::<usize>(),
                "{why}: as shown"
            );
            assert_eq!(unjoined, bare, "{why}: a seam with no pin counts as plain");
            assert_apart(&pieces, &why);
        }
    }
}

/// Each way round the two seams' pins may stand, cut 10 mm apart, as `pins_of` sets them.
fn either_way(pins_of: impl Fn(bool, bool) -> [Joints; 2]) -> Vec<(Report, Vec<Fit>, String)> {
    let mut cut = Vec::new();
    for first in [false, true] {
        for second in [false, true] {
            let (pieces, report, shown) = cut_beside(&[10.0, 20.0], &pins_of(first, second));
            let why = format!("flipped {first}, {second}");
            assert_apart(&pieces, &why);
            cut.push((report, shown, why));
        }
    }
    cut
}

#[test]
fn pins_spread_into_one_part_from_its_two_seams_stand_apart() {
    // Both pins stand on the axis alone; one way round, both reach 6 mm into the middle.
    for (report, shown, why) in either_way(|first, second| [pins(first, &[]), pins(second, &[])]) {
        assert!(
            matches!(
                report,
                Report::Parts {
                    parts: 3,
                    placed: 2,
                    ..
                }
            ),
            "{why}: {report:?}"
        );
        assert!(
            !shown[0].claims[0].meets(&shown[1].claims[0]),
            "{why}: apart"
        );
    }
}

#[test]
fn a_pin_asked_by_hand_where_another_seams_stands_is_refused_naming_that_cut() {
    let middle = |height| [Vec3::new(0.0, 0.0, height)];
    let by_hand = |first, second| [pins(first, &middle(10.0)), pins(second, &middle(20.0))];
    let mut refused = 0;
    for (report, shown, why) in either_way(by_hand) {
        assert_eq!(
            shown[0].placed, 1,
            "{why}: the first cut claims its room first"
        );
        match shown[1].spots[0].refused {
            None => assert!(
                !shown[0].claims[0].meets(&shown[1].claims[0]),
                "{why}: apart"
            ),
            Some(Refusal::Taken { cut: 0 }) => {
                refused += 1;
                assert!(
                    matches!(
                        report,
                        Report::Parts {
                            placed: 1,
                            unjoined: 1,
                            ..
                        }
                    ),
                    "{why}"
                );
            }
            other => panic!("{why}: refused as {other:?}"),
        }
    }
    assert_eq!(refused, 1, "one way round both pins stand in the middle");
}

#[test]
fn a_pin_spread_keeps_clear_of_one_asked_by_hand_on_a_later_cut() {
    let later = |first, second| [pins(first, &[]), pins(second, &[Vec3::new(0.0, 0.0, 20.0)])];
    for (report, shown, why) in either_way(later) {
        assert_eq!(
            shown[1].spots[0].refused, None,
            "{why}: the pin by hand claims room first"
        );
        assert!(
            !shown[0].claims[0].meets(&shown[1].claims[0]),
            "{why}: apart"
        );
        assert!(
            matches!(report, Report::Parts { placed: 2, .. }),
            "{why}: {report:?}"
        );
    }
}

#[test]
fn reordering_loops_reorders_the_preview_planning() {
    let model = cylinder();
    let mut loops = [ring(10.0), ring(20.0)];
    let read = |loops: &[Vec<CutLine>], before: &CutSeams| {
        joinable_parts(&model, loops, before, Cancel::never(), OBJECT)
            .expect("both loops cut the cylinder")
    };
    let before = read(&loops, &CutSeams::default());
    loops.swap(0, 1);
    let after = read(&loops, &before);
    let joints = pins(false, &[]);
    let mut order = Vec::new();
    after.beside().plan_in_turn(
        |_| &joints,
        |_, at, _| {
            order.push(at);
            Vec::new()
        },
    );
    assert_eq!(order, [0, 1], "the preview starts with the new first loop");
}
