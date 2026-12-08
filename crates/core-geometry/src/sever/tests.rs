use proptest::prelude::*;

use super::*;
use crate::{ball, cuboid, cylinder, diagnose, signed_volume};

const BALL_MM: Scalar = 10.0;

/// `count` points of a circle about `axis` on a ball at the origin, `height` mm along it.
fn round_ball(axis: Vec3, height: Scalar, count: usize) -> Vec<Vec3> {
    let across = axis.any_orthonormal_vector();
    let up = axis.cross(across);
    let radius = (BALL_MM * BALL_MM - height * height).sqrt();
    (0..count)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / count as Scalar;
            axis * height + (across * turn.cos() + up * turn.sin()) * radius
        })
        .collect()
}

fn assert_closed(cut: &Severed) {
    for (side, mesh) in [("part", &cut.part), ("rest", &cut.rest)] {
        let report = diagnose(mesh);
        assert!(report.is_closed(), "the {side} is closed: {report:?}");
        assert!(signed_volume(mesh) > 0.0, "the {side} is wound outward");
    }
}

#[test]
fn a_level_loop_cuts_a_balls_cap_off() {
    let globe = ball(Vec3::ZERO, BALL_MM, 64, 96);
    let cut = severed(
        &globe,
        &Bvh::build(&globe),
        &round_ball(Vec3::Z, 4.0, 48),
        &[],
    )
    .expect("a loop round a ball cuts");
    assert_closed(&cut);
    // A cap `h` high of a ball holds π h² (3r − h) / 3.
    let height: Scalar = BALL_MM - 4.0;
    let expected = std::f32::consts::PI * height * height * (3.0 * BALL_MM - height) / 3.0;
    let volume = signed_volume(&cut.part);
    assert!(
        (volume - expected).abs() < 0.02 * expected,
        "a 6 mm cap holds {expected} mm³, got {volume}"
    );
    assert!(cut.toward_part.dot(Vec3::Z) > 0.999, "{}", cut.toward_part);
}

#[test]
fn both_sides_meet_over_the_one_seam() {
    let globe = ball(Vec3::ZERO, BALL_MM, 48, 64);
    let cut = severed(
        &globe,
        &Bvh::build(&globe),
        &round_ball(Vec3::Z, 4.0, 48),
        &[],
    )
    .expect("a loop round a ball cuts");
    let corners = |mesh: &Mesh| -> Vec<[[u32; 3]; 3]> {
        let caps = &mesh.faces[mesh.faces.len() - cut.seam.faces.len()..];
        let mut faces: Vec<_> = (caps.iter())
            .map(|face| {
                let mut at = face.map(|at| mesh.vertices[at as usize].to_array().map(f32::to_bits));
                at.sort_unstable();
                at
            })
            .collect();
        faces.sort_unstable();
        faces
    };
    assert_eq!(corners(&cut.part), corners(&cut.rest), "to the bit");
}

#[test]
fn a_waved_loop_round_a_low_poly_bar_bends_inside_its_faces() {
    let bar = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 60.0));
    let side = |at: Scalar| 10.0 * at;
    let mut points = Vec::new();
    for step in 0..16 {
        let along = step as Scalar / 16.0;
        let z = 45.0 + 2.0 * (std::f32::consts::TAU * along).sin();
        points.push((step, side(along), z));
    }
    let ring: Vec<Vec3> = [
        |at: Scalar| Vec3::new(at, 0.0, 0.0),
        |at: Scalar| Vec3::new(10.0, at, 0.0),
        |at: Scalar| Vec3::new(10.0 - at, 10.0, 0.0),
        |at: Scalar| Vec3::new(0.0, 10.0 - at, 0.0),
    ]
    .into_iter()
    .flat_map(|side| {
        points
            .iter()
            .map(move |(_, at, z)| side(*at) + Vec3::Z * *z)
    })
    .collect();
    let cut = severed(&bar, &Bvh::build(&bar), &ring, &[]).expect("a loop round a bar cuts");
    assert_closed(&cut);
    let seam = cut.seam.aabb().expect("the seam has bounds");
    let height = seam.maxs.z - seam.mins.z;
    assert!(
        height > 3.0,
        "a 4 mm wave inside one face is followed, not cut straight: {height} mm"
    );
}

#[test]
fn a_loop_cuts_only_the_limb_it_goes_round() {
    let mut pair = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let beside = Vec3::new(14.0, 0.0, 0.0);
    pair.append(&cylinder(beside, beside + Vec3::Z * 40.0, 5.0, 64));
    let ring: Vec<Vec3> = (0..24)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 24.0;
            Vec3::new(5.0 * turn.cos(), 5.0 * turn.sin(), 30.0)
        })
        .collect();
    let cut = severed(&pair, &Bvh::build(&pair), &ring, &[]).expect("a loop round one bar cuts");
    assert_closed(&cut);
    let part = cut.part.aabb().expect("the part has bounds");
    assert!(part.maxs.x < 6.0, "the bar beside it is whole, {part:?}");
}

#[test]
fn a_cavity_is_cut_with_the_body_round_it() {
    let mut shell = ball(Vec3::ZERO, BALL_MM, 48, 64);
    let mut cavity = ball(Vec3::ZERO, 6.0, 32, 48);
    cavity.faces.iter_mut().for_each(|face| face.swap(1, 2));
    shell.append(&cavity);
    let cut = severed(
        &shell,
        &Bvh::build(&shell),
        &round_ball(Vec3::Z, 0.5, 48),
        &[],
    )
    .expect("a hollow ball cuts");
    assert_closed(&cut);
    let both = signed_volume(&cut.part) + signed_volume(&cut.rest);
    let whole = signed_volume(&shell);
    assert!(
        (both - whole).abs() < 1e-3 * whole,
        "the halves hold the shell's {whole} mm³, got {both}"
    );
}

#[test]
fn a_bubble_inside_the_part_goes_with_it() {
    let mut globe = ball(Vec3::ZERO, BALL_MM, 48, 64);
    let mut bubble = ball(Vec3::new(0.0, 0.0, 7.0), 1.0, 16, 16);
    bubble.faces.iter_mut().for_each(|face| face.swap(1, 2));
    globe.append(&bubble);
    let cut = severed(
        &globe,
        &Bvh::build(&globe),
        &round_ball(Vec3::Z, 4.0, 48),
        &[],
    )
    .expect("a ball cuts");
    assert!(
        (cut.part.vertices.iter()).any(|at| at.distance(Vec3::new(0.0, 0.0, 7.0)) < 1.01),
        "the bubble is in the cap it was in"
    );
}

#[test]
fn a_part_cut_is_cut_again_and_again() {
    let mut rest = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 60.0), 5.0, 96);
    let whole = signed_volume(&rest);
    let mut parts = 0.0;
    for height in [50.0, 40.0, 30.0, 20.0] {
        let ring: Vec<Vec3> = (0..32)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as Scalar / 32.0;
                let z = height + (2.0 * turn).sin();
                Vec3::new(5.0 * turn.cos(), 5.0 * turn.sin(), z)
            })
            .collect();
        let cut =
            severed(&rest, &Bvh::build(&rest), &ring, &[]).expect("what a cut left is cut again");
        assert_closed(&cut);
        parts += signed_volume(&cut.part);
        rest = cut.rest;
    }
    let both = parts + signed_volume(&rest);
    assert!(
        (both - whole).abs() < 1e-3 * whole,
        "five pieces hold the bar's {whole} mm³, got {both}"
    );
}

#[test]
fn a_loop_beside_the_model_misses_it() {
    let globe = ball(Vec3::ZERO, BALL_MM, 24, 32);
    let away: Vec<Vec3> = (round_ball(Vec3::Z, 4.0, 24).into_iter())
        .map(|point| point + Vec3::X * 100.0)
        .collect();
    assert_eq!(
        severed(&globe, &Bvh::build(&globe), &away, &[]).map(|_| ()),
        Err(SeverError::Missed)
    );
}

#[test]
fn a_model_with_a_hole_on_the_line_is_open() {
    let mut bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let wall = (bar.faces.iter())
        .position(|face| {
            let heights = face.map(|at| bar.vertices[at as usize].z);
            heights.contains(&0.0) && heights.contains(&40.0)
        })
        .expect("a bar has walls");
    bar.faces.remove(wall);
    let ring: Vec<Vec3> = (0..24)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 24.0;
            Vec3::new(5.0 * turn.cos(), 5.0 * turn.sin(), 20.0)
        })
        .collect();
    assert_eq!(
        severed(&bar, &Bvh::build(&bar), &ring, &[]).map(|_| ()),
        Err(SeverError::Open)
    );
}

#[test]
fn a_line_that_is_no_loop_is_named() {
    let globe = ball(Vec3::ZERO, BALL_MM, 24, 32);
    let error = severed(&globe, &Bvh::build(&globe), &[Vec3::X, Vec3::Y], &[]).map(|_| ());
    assert_eq!(
        error,
        Err(SeverError::Line(CutLineError::TooFewPoints {
            needed: 3,
            got: 2
        }))
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn any_loop_round_a_ball_parts_it_into_two_closed_bodies(
        tilt in -1.4f32..1.4,
        turn in 0.0f32..std::f32::consts::TAU,
        height in -6.0f32..6.0,
        wave in 0.0f32..1.5,
    ) {
        let globe = ball(Vec3::ZERO, BALL_MM, 32, 48);
        let axis = Vec3::new(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
        let points: Vec<Vec3> = (round_ball(axis, height, 48).into_iter().enumerate())
            .map(|(step, point)| {
                let turn = std::f32::consts::TAU * step as Scalar / 48.0;
                (point + axis * wave * (2.0 * turn).sin()).normalize() * BALL_MM
            })
            .collect();
        let cut = severed(&globe, &Bvh::build(&globe), &points, &[]).expect("a loop round a ball cuts");
        prop_assert!(diagnose(&cut.part).is_closed());
        prop_assert!(diagnose(&cut.rest).is_closed());
        let whole = signed_volume(&globe);
        let both = signed_volume(&cut.part) + signed_volume(&cut.rest);
        prop_assert!((both - whole).abs() < 1e-3 * whole, "{both} of {whole} mm³");
    }
}

/// A loop waving 3 mm three times round the top of a faceted ball: the cap's flat triangles
/// came 0.018 mm out of the ball beside the rim, where both sides then held them.
#[test]
fn a_cap_beside_a_rim_it_leaves_at_a_graze_keeps_inside_the_model() {
    let globe = ball(Vec3::ZERO, BALL_MM, 24, 32);
    let bvh = Bvh::build(&globe);
    let line: Vec<Vec3> = (0..96)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 96.0;
            let z = (9.0 + 3.0 * (3.0 * turn).sin()).clamp(-9.5, 9.5);
            let radius = (BALL_MM * BALL_MM - z * z).sqrt();
            let at = Vec3::new(radius * turn.cos(), radius * turn.sin(), z);
            bvh.closest(at).expect("a ball has faces").point
        })
        .collect();

    let cut = severed(&globe, &Bvh::build(&globe), &line, &[]).expect("a loop round a ball cuts");

    assert_closed(&cut);
    assert!(cut.proud_mm <= CLEAN_MM, "{} mm out", cut.proud_mm);
    let sum = signed_volume(&cut.part) + signed_volume(&cut.rest);
    let whole = signed_volume(&globe);
    assert!(
        (sum - whole).abs() < 1e-4 * whole,
        "the sides hold all the ball held, {whole} mm³, got {sum}"
    );
}

#[test]
fn a_small_loop_is_cut_on_its_region_as_on_the_whole_ball() {
    // The fifth ring of points from the top of a 40 mm ball, 6.5 mm round: on the surface, as
    // a walked line is, and its region under a fifth of the ball.
    let globe = ball(Vec3::ZERO, 4.0 * BALL_MM, 96, 128);
    let mut heights: Vec<Scalar> = globe.vertices.iter().map(|at| at.z).collect();
    heights.sort_by(|a, b| b.total_cmp(a));
    heights.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let mut ring: Vec<Vec3> = (globe.vertices.iter())
        .filter(|at| (at.z - heights[5]).abs() < 1e-4)
        .copied()
        .collect();
    ring.sort_by(|a, b| a.y.atan2(a.x).total_cmp(&b.y.atan2(b.x)));
    let line = Line {
        points: &ring,
        crossed: &[],
    };
    let bvh = Bvh::build(&globe);
    let on_region =
        region::on_region(&globe, &bvh, line).expect("the loop's region is a cap of it");
    let whole = severed_with(&globe, &bvh, line, None, &Ok).expect("a loop round a ball cuts");

    assert_closed(&on_region);
    assert_eq!(on_region.part_faces, whole.part_faces);
    for (side, region_mesh, whole_mesh) in [
        ("part", &on_region.part, &whole.part),
        ("rest", &on_region.rest, &whole.rest),
    ] {
        let (region_mm3, whole_mm3) = (signed_volume(region_mesh), signed_volume(whole_mesh));
        assert!(
            (region_mm3 - whole_mm3).abs() <= 1e-3 * whole_mm3.abs(),
            "the {side}: the whole ball cuts {whole_mm3} mm³, its region {region_mm3} mm³"
        );
    }
}

#[test]
fn a_lean_that_misses_gives_way_to_the_next() {
    let cut = leaned(|lean| {
        (lean < LEANS[0])
            .then(|| Severed {
                proud_mm: lean,
                ..Severed::default()
            })
            .ok_or(SeverError::Missed)
    });
    let proud_mm = cut.expect("the second lean cuts").proud_mm;
    assert_eq!(
        proud_mm, 0.0,
        "the cleanest lean, 0.0, is kept: got {proud_mm}"
    );
}

#[test]
fn no_lean_cutting_keeps_the_first_error() {
    let cut = leaned(|lean| {
        Err(if lean == LEANS[0] {
            SeverError::Open
        } else {
            SeverError::Missed
        })
    });
    assert!(matches!(cut, Err(SeverError::Open)), "got {cut:?}");
}
