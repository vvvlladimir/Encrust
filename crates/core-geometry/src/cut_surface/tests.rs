use super::loop_ring::LoopRing;
use super::sheet::Sheet;
use super::*;
use crate::{Aabb, cuboid, diagnose, signed_volume, winding_number};

/// Wound outward and closed: every point inside counts once.
const INSIDE: Scalar = 0.5;

fn box_bounds() -> Aabb {
    cuboid(Vec3::ZERO, Vec3::splat(10.0))
        .aabb()
        .expect("a cuboid has bounds")
}

/// `count` points round a circle of `radius` about the vertical through (5, 5), at height `z`.
fn circle(radius: Scalar, z: Scalar, count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / count as Scalar;
            Vec3::new(5.0 + radius * turn.cos(), 5.0 + radius * turn.sin(), z)
        })
        .collect()
}

fn cut_by(points: &[Vec3], shape: LineShape) -> Result<Cutter, CutLineError> {
    match shape {
        LineShape::Knife { toward } => knife_cutter(points, toward, &box_bounds()),
        LineShape::Through { toward } => through_cutter(points, toward, &box_bounds()),
        LineShape::Loop => panic!("a loop has a sheet, not a cutter"),
    }
}

fn ring_of(points: &[Vec3]) -> Result<LoopRing, CutLineError> {
    LoopRing::of(points, &box_bounds())
}

fn assert_closed(cutter: &Cutter) {
    let report = diagnose(&cutter.mesh);
    assert!(report.is_sound(), "the cutter is closed: {report:?}");
    assert!(
        signed_volume(&cutter.mesh) > 0.0,
        "the cutter is wound outward"
    );
}

fn holds(cutter: &Cutter, point: Vec3) -> bool {
    winding_number(&cutter.mesh, point) > INSIDE
}

#[test]
fn a_straight_knife_holds_one_side_of_its_plane() {
    let line = vec![Vec3::new(5.0, -1.0, 5.0), Vec3::new(5.0, 11.0, 5.0)];
    let cutter = cut_by(
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("a straight line cuts");
    assert_closed(&cutter);
    let toward = cutter.toward_part.expect("a knife has a side");
    let part = Vec3::splat(5.0) + toward * 3.0;
    let rest = Vec3::splat(5.0) - toward * 3.0;
    assert!(
        toward.x.abs() > 0.999,
        "the part comes off square to the x = 5 plane, got {toward}"
    );
    assert!(
        holds(&cutter, part) && !holds(&cutter, rest),
        "one side of x = 5 alone"
    );
    for z in [0.5, 9.5] {
        let deep = Vec3::new(5.0, 5.0, z) + toward * 3.0;
        assert!(
            holds(&cutter, deep),
            "the sheet goes through the whole depth, at z = {z}"
        );
    }
}

#[test]
fn a_knife_holds_the_right_of_its_line_as_seen() {
    // Seen from above, the line runs up the page at x = 5: its right is x > 5.
    let line = vec![Vec3::new(5.0, 0.0, 10.0), Vec3::new(5.0, 10.0, 10.0)];
    let cutter = cut_by(
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("a straight line cuts");
    assert!(
        holds(&cutter, Vec3::new(8.0, 5.0, 5.0)),
        "x = 8 is right of the line"
    );
    assert!(
        !holds(&cutter, Vec3::new(2.0, 5.0, 5.0)),
        "x = 2 is left of it"
    );
}

#[test]
fn a_bent_knife_holds_the_inside_of_its_bend() {
    let line = vec![
        Vec3::new(2.0, -1.0, 5.0),
        Vec3::new(2.0, 8.0, 5.0),
        Vec3::new(11.0, 8.0, 5.0),
    ];
    let cutter = cut_by(
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("an L cuts");
    assert_closed(&cutter);
    assert!(holds(&cutter, Vec3::new(5.0, 4.0, 5.0)), "inside the bend");
    assert!(
        !holds(&cutter, Vec3::new(1.0, 4.0, 5.0)),
        "left of the upright"
    );
    assert!(
        !holds(&cutter, Vec3::new(5.0, 9.0, 5.0)),
        "above the crossbar"
    );
}

#[test]
fn a_cut_through_holds_its_loop_the_whole_way_down() {
    let square = vec![
        Vec3::new(3.0, 3.0, 10.0),
        Vec3::new(7.0, 3.0, 10.0),
        Vec3::new(7.0, 7.0, 10.0),
        Vec3::new(3.0, 7.0, 10.0),
    ];
    let cutter = cut_by(
        &square,
        LineShape::Through {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("a square cuts");
    assert_closed(&cutter);
    assert!(
        holds(&cutter, Vec3::new(5.0, 5.0, 0.5)),
        "the middle, low down"
    );
    assert!(
        !holds(&cutter, Vec3::new(2.0, 5.0, 5.0)),
        "beside the square"
    );
    let depth = 10.0 + 2.0 * margin_mm(&box_bounds());
    let expected = 16.0 * depth;
    let volume = signed_volume(&cutter.mesh);
    assert!(
        (volume - expected).abs() < 1e-2,
        "4 × 4 mm through {depth} mm is {expected} mm³, got {volume}"
    );
    assert_eq!(
        cutter.toward_part, None,
        "a cut through comes off no one way"
    );
}

#[test]
fn a_loops_normal_looks_the_way_the_model_reaches_least() {
    let high = ring_of(&circle(3.0, 8.0, 32)).expect("a circle is a loop");
    assert_eq!(high.frame.along, Vec3::Z, "2 mm above it against 8 below");
    let low = ring_of(&circle(3.0, 2.0, 32)).expect("a circle is a loop");
    assert_eq!(
        low.frame.along,
        Vec3::NEG_Z,
        "2 mm below it against 8 above"
    );
}

#[test]
fn a_loop_in_a_tilted_plane_is_spanned_flat() {
    let points: Vec<Vec3> = circle(3.0, 0.0, 48)
        .into_iter()
        .map(|point| Vec3::new(point.x, point.y, 4.0 + 0.5 * (point.x - 5.0)))
        .collect();
    let looped = ring_of(&points).expect("a tilted circle is a loop");
    let level: Vec<Vec3> = looped
        .ring
        .iter()
        .map(|corner| looped.frame.u * corner.x)
        .collect();
    let sheet = Sheet::over(&looped, &level, 1.0);
    for corner in &looped.ring {
        for share in [0.0, 0.5, 1.0] {
            let height = sheet.at(*corner * share);
            assert!(
                height.abs() < 1e-2,
                "the sheet lies in the loop's own plane, {height} mm off it"
            );
        }
    }
}

#[test]
fn a_waved_loop_is_followed_by_its_sheet() {
    let wave = |turn: Scalar| 0.4 * (2.0 * turn).sin();
    let points: Vec<Vec3> = (circle(4.0, 8.0, 96).into_iter())
        .map(|point| {
            let turn = (point.y - 5.0).atan2(point.x - 5.0);
            point + Vec3::Z * wave(turn)
        })
        .collect();
    let looped = ring_of(&points).expect("a waved circle is a loop");
    let sheet = Sheet::over(&looped, &[], 1.0);
    for (corner, height) in looped.ring.iter().zip(&looped.heights) {
        let off = sheet.at(*corner) - height;
        assert!(
            off.abs() < 0.1,
            "the sheet passes within 0.1 mm of a 0.4 mm wave, {off} mm off it"
        );
    }
}

#[test]
fn a_line_of_one_point_is_too_few() {
    let error = cut_by(&[Vec3::ONE], LineShape::Knife { toward: Vec3::Z }).expect_err("one point");
    assert!(
        matches!(error, CutLineError::TooFewPoints { needed: 2, got: 1 }),
        "{error:?}"
    );
}

#[test]
fn a_knife_with_no_direction_cuts_nothing() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = cut_by(&line, LineShape::Knife { toward: Vec3::ZERO }).expect_err("no direction");
    assert!(matches!(error, CutLineError::NoDirection), "{error:?}");
}

#[test]
fn a_knife_that_doubles_back_across_itself_is_refused() {
    let line = vec![
        Vec3::new(1.0, 5.0, 5.0),
        Vec3::new(9.0, 5.0, 5.0),
        Vec3::new(9.0, 8.0, 5.0),
        Vec3::new(5.0, 2.0, 5.0),
    ];
    let error = cut_by(
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect_err("crosses");
    assert!(matches!(error, CutLineError::SelfCrossing), "{error:?}");
}

#[test]
fn a_loop_along_a_straight_line_encloses_nothing() {
    let line: Vec<Vec3> = (0..5)
        .map(|step| Vec3::new(step as Scalar, 5.0, 5.0))
        .collect();
    let error = ring_of(&line).expect_err("flat");
    assert!(matches!(error, CutLineError::FlatLoop), "{error:?}");
}

#[test]
fn a_twisted_loop_is_refused() {
    // A figure of eight with one lobe larger, so it still encloses some area.
    let line = vec![
        Vec3::new(1.0, 1.0, 5.0),
        Vec3::new(9.0, 9.0, 5.0),
        Vec3::new(9.0, 1.0, 5.0),
        Vec3::new(3.0, 3.0 + 1.0, 5.0),
        Vec3::new(1.0, 4.0, 5.0),
    ];
    let error = ring_of(&line).expect_err("twisted");
    assert!(matches!(error, CutLineError::SelfCrossing), "{error:?}");
}

#[test]
fn a_small_knot_in_a_loop_is_cut_out_of_it() {
    // A circle that once steps half a millimetre back on itself.
    let mut line = circle(4.0, 8.0, 64);
    line.insert(10, line[8] + Vec3::new(0.1, 0.1, 0.0));
    let looped = ring_of(&line).expect("a small knot is no twist");
    assert!(
        looped.perimeter_mm() < 2.0 * std::f32::consts::PI * 4.0 + 1.0,
        "the loop is the circle again, {} mm round",
        looped.perimeter_mm()
    );
}

#[test]
fn a_loop_of_two_points_is_too_few() {
    let error = ring_of(&[Vec3::ZERO, Vec3::X]).expect_err("two points");
    assert!(
        matches!(error, CutLineError::TooFewPoints { needed: 3, got: 2 }),
        "{error:?}"
    );
}

#[test]
fn a_cut_through_of_two_points_is_too_few() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = cut_by(&line, LineShape::Through { toward: Vec3::Z }).expect_err("two points");
    assert!(
        matches!(error, CutLineError::TooFewPoints { needed: 3, got: 2 }),
        "{error:?}"
    );
}

#[test]
fn a_loop_whose_points_all_fall_together_encloses_nothing() {
    let point = Vec3::new(30.0, 30.0, 11.0);
    let error = ring_of(&[point; 4]).expect_err("one point four times");
    assert!(matches!(error, CutLineError::FlatLoop), "{error:?}");
}
