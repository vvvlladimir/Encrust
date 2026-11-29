use proptest::prelude::*;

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

fn cut_by(points: Vec<Vec3>, shape: LineShape) -> Result<Cutter, CutLineError> {
    cutter(&CutLine { points, shape }, &box_bounds())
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
        line,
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
        line,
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
        line,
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
        square,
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
fn a_flat_loop_cuts_off_the_side_the_model_reaches_least_past() {
    let high = cut_by(circle(3.0, 8.0, 32), LineShape::Loop { bulge: 0.0 }).expect("a circle cuts");
    assert_closed(&high);
    assert_eq!(
        high.toward_part,
        Some(Vec3::Z),
        "2 mm above the loop against 8 below"
    );
    assert!(holds(&high, Vec3::new(5.0, 5.0, 9.0)) && !holds(&high, Vec3::new(5.0, 5.0, 7.0)));
    let low = cut_by(circle(3.0, 2.0, 32), LineShape::Loop { bulge: 0.0 }).expect("a circle cuts");
    assert_eq!(
        low.toward_part,
        Some(Vec3::NEG_Z),
        "2 mm below the loop against 8 above"
    );
}

#[test]
fn a_flat_loop_spans_a_flat_film() {
    let cutter =
        cut_by(circle(3.0, 8.0, 32), LineShape::Loop { bulge: 0.0 }).expect("a circle cuts");
    assert!(cutter.film_faces > 0, "a loop has a film");
    for face in &cutter.seam.faces[..cutter.film_faces] {
        for corner in face {
            let z = cutter.seam.vertices[*corner as usize].z;
            assert!((z - 8.0).abs() < 1e-4, "the film lies on z = 8, got {z}");
        }
    }
}

#[test]
fn a_bulge_domes_the_film_by_its_share_of_the_loops_reach() {
    let radius = 3.0;
    let cutter =
        cut_by(circle(radius, 8.0, 64), LineShape::Loop { bulge: 0.5 }).expect("a circle cuts");
    assert_closed(&cutter);
    let peak = (cutter.seam.faces[..cutter.film_faces].iter())
        .flatten()
        .map(|corner| cutter.seam.vertices[*corner as usize].z)
        .fold(Scalar::MIN, Scalar::max);
    let expected = 8.0 + 0.5 * radius;
    assert!(
        (peak - expected).abs() < 0.05 * radius,
        "half of a {radius} mm reach domes the film to z = {expected}, got {peak}"
    );
}

#[test]
fn a_tilted_loop_carries_its_heights_into_the_film() {
    // The loop lies in the plane z = 4 + 0.5 (x - 5): the film must lie in it too.
    let loop_points: Vec<Vec3> = circle(3.0, 0.0, 48)
        .into_iter()
        .map(|point| Vec3::new(point.x, point.y, 4.0 + 0.5 * (point.x - 5.0)))
        .collect();
    let cutter = cut_by(loop_points, LineShape::Loop { bulge: 0.0 }).expect("a tilted circle cuts");
    for corner in cutter.seam.faces[..cutter.film_faces].iter().flatten() {
        let point = cutter.seam.vertices[*corner as usize];
        let plane = 4.0 + 0.5 * (point.x - 5.0);
        assert!(
            (point.z - plane).abs() < 1e-3,
            "the film lies on its loop's plane at {point}"
        );
    }
}

#[test]
fn a_line_of_one_point_is_too_few() {
    let error =
        cut_by(vec![Vec3::ONE], LineShape::Knife { toward: Vec3::Z }).expect_err("one point");
    assert!(
        matches!(error, CutLineError::TooFewPoints { needed: 2, got: 1 }),
        "{error:?}"
    );
}

#[test]
fn a_knife_with_no_direction_cuts_nothing() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = cut_by(line, LineShape::Knife { toward: Vec3::ZERO }).expect_err("no direction");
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
        line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect_err("crosses");
    assert!(matches!(error, CutLineError::SelfCrossing), "{error:?}");
}

#[test]
fn a_loop_along_a_straight_line_encloses_nothing() {
    let line = (0..5)
        .map(|step| Vec3::new(step as Scalar, 5.0, 5.0))
        .collect();
    let error = cut_by(line, LineShape::Loop { bulge: 0.0 }).expect_err("flat");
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
    let error = cut_by(line, LineShape::Loop { bulge: 0.0 }).expect_err("twisted");
    assert!(matches!(error, CutLineError::SelfCrossing), "{error:?}");
}

#[test]
fn a_cut_through_of_two_points_is_too_few() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = cut_by(line, LineShape::Through { toward: Vec3::Z }).expect_err("two points");
    assert!(
        matches!(error, CutLineError::TooFewPoints { needed: 3, got: 2 }),
        "{error:?}"
    );
}

proptest! {
    #[test]
    fn any_loop_round_a_ball_gives_a_closed_cutter(
        tilt in -0.8f32..0.8,
        turn in 0.0f32..std::f32::consts::TAU,
        height in -0.6f32..0.6,
        bulge in -0.5f32..0.5,
        wobble in 0.0f32..0.3,
    ) {
        let centre = Vec3::splat(5.0);
        let axis = Vec3::new(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
        let (u, v) = axes_across(axis);
        let radius = 4.0 * (1.0 - height * height).sqrt();
        let points: Vec<Vec3> = (0..40)
            .map(|step| {
                let angle = std::f32::consts::TAU * step as Scalar / 40.0;
                let reach = radius * (1.0 + wobble * (3.0 * angle).sin());
                centre + axis * (4.0 * height) + (u * angle.cos() + v * angle.sin()) * reach
            })
            .collect();
        let cutter = cut_by(points, LineShape::Loop { bulge }).expect("a loop round a ball cuts");
        let report = diagnose(&cutter.mesh);
        prop_assert!(report.is_sound(), "closed: {:?}", report);
        prop_assert!(signed_volume(&cutter.mesh) > 0.0, "wound outward");
    }
}
