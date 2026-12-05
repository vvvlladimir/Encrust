//! A model cut along a drawn line. What has to hold is that a straight knife and a flat
//! loop cut as a plane does, that nothing is lost or doubled whatever the loop, that a
//! hollow model stays hollow either side, and that what the skirt round a loop catches stays
//! with the rest.

use core_csg::{CsgError, Solid};
use core_geometry::{
    CutLine, CutLineError, LineShape, Mesh, Plane, Scalar, Vec3, ball, cuboid, cut, cylinder,
    diagnose, signed_volume,
};
use core_volume::{Cancel, LineCut, VolumeError, cut_along};

fn volume(mesh: &Mesh) -> Scalar {
    signed_volume(mesh).abs()
}

fn near(actual: Scalar, expected: Scalar, share: Scalar, why: &str) {
    assert!(
        (actual - expected).abs() <= share * expected,
        "{why}: expected {expected}, got {actual}"
    );
}

fn along(mesh: &Mesh, points: Vec<Vec3>, shape: LineShape) -> Result<LineCut, VolumeError> {
    cut_along(mesh, &CutLine { points, shape }, Cancel::never())
}

fn assert_sound(cut: &LineCut) {
    for (side, mesh) in [("part", &cut.parted.part), ("rest", &cut.parted.rest)] {
        let report = diagnose(mesh);
        assert!(
            report.is_closed(),
            "the {side} comes out closed: {report:?}"
        );
    }
}

/// `count` points round the vertical through (`x`, `y`) at `radius` and height `z`.
fn round(x: Scalar, y: Scalar, radius: Scalar, z: Scalar, count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / count as Scalar;
            Vec3::new(x + radius * turn.cos(), y + radius * turn.sin(), z)
        })
        .collect()
}

#[test]
fn a_straight_knife_cuts_as_the_plane_through_it() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let line = vec![Vec3::new(4.0, -1.0, 10.0), Vec3::new(4.0, 11.0, 10.0)];
    let knifed = along(
        &block,
        line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("it cuts");
    let plane = Plane::at(Vec3::X, 4.0).expect("x is a direction");
    let halves = cut(&block, plane);
    assert_sound(&knifed);
    near(
        volume(&knifed.parted.part),
        volume(&halves.above),
        1e-4,
        "right of x = 4, 600 mm³",
    );
    near(
        volume(&knifed.parted.rest),
        volume(&halves.below),
        1e-4,
        "left of x = 4, 400 mm³",
    );
    let toward = knifed.toward_part.expect("a knife comes off one way");
    assert!(
        toward.dot(Vec3::X) > 0.999,
        "the part comes off along +x, got {toward}"
    );
}

#[test]
fn a_flat_loop_round_a_bar_cuts_as_the_plane_through_it() {
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let looped = along(&bar, round(0.0, 0.0, 5.0, 30.0, 16), LineShape::Loop)
        .expect("a loop round a bar cuts");
    let halves = cut(&bar, Plane::at(Vec3::Z, 30.0).expect("z is a direction"));
    assert_sound(&looped);
    near(
        volume(&looped.parted.part),
        volume(&halves.above),
        1e-3,
        "the top 10 mm",
    );
    near(
        volume(&looped.parted.rest),
        volume(&halves.below),
        1e-3,
        "the lower 30 mm",
    );
    let toward = looped.toward_part.expect("a loop comes off one way");
    assert!(
        toward.dot(Vec3::Z) > 0.9999,
        "the part is the shorter end, above: {toward}"
    );
}

#[test]
fn loops_tilted_any_way_round_a_ball_lose_nothing() {
    let globe = ball(Vec3::ZERO, 10.0, 32, 48);
    let whole = volume(&globe);
    for (tilt, height) in [(0.0, 3.0), (0.5, -2.0), (1.0, 5.0)] {
        let axis = Vec3::new((tilt as Scalar).sin(), 0.0, (tilt as Scalar).cos());
        let across = axis.any_orthonormal_vector();
        let up = axis.cross(across);
        let radius = (100.0 - height * height as Scalar).sqrt();
        let points = (0..24)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as Scalar / 24.0;
                axis * height + (across * turn.cos() + up * turn.sin()) * radius
            })
            .collect();
        let looped = along(&globe, points, LineShape::Loop).expect("it cuts");
        assert_sound(&looped);
        let both = volume(&looped.parted.part) + volume(&looped.parted.rest);
        near(
            both,
            whole,
            1e-3,
            &format!("a loop tilted {tilt} at {height} mm"),
        );
    }
}

#[test]
fn a_loop_cuts_the_same_seam_whatever_order_the_faces_are_in() {
    let globe = ball(Vec3::ZERO, 10.0, 32, 48);
    let mut shuffled = globe.clone();
    shuffled.faces.reverse();
    for face in &mut shuffled.faces {
        face.rotate_left(1);
    }
    let axis = Vec3::new(0.5, 0.2, 0.8).normalize();
    let (across, up) = axis.any_orthonormal_pair();
    let points: Vec<Vec3> = (0..24)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 24.0;
            axis * 3.0 + (across * turn.cos() + up * turn.sin()) * 91.0_f32.sqrt()
        })
        .collect();
    let first = along(&globe, points.clone(), LineShape::Loop).expect("it cuts");
    let again = along(&shuffled, points, LineShape::Loop).expect("it cuts");
    assert_eq!(
        first.seam, again.seam,
        "a boolean elsewhere reorders a piece; its next cut must not move"
    );
}

#[test]
fn a_hollow_ball_cut_round_its_middle_gives_two_hollow_halves() {
    let mut cavity = ball(Vec3::ZERO, 6.0, 24, 32);
    for face in &mut cavity.faces {
        face.swap(1, 2);
    }
    let mut shell = ball(Vec3::ZERO, 10.0, 32, 48);
    shell.append(&cavity);
    let looped = along(&shell, round(0.0, 0.0, 10.0, 0.0, 24), LineShape::Loop)
        .expect("a loop round a hollow ball cuts");
    assert_sound(&looped);
    let half = volume(&shell) / 2.0;
    near(
        volume(&looped.parted.part),
        half,
        1e-2,
        "half the shell's material",
    );
    near(volume(&looped.parted.rest), half, 1e-2, "the other half");
}

#[test]
fn what_the_skirt_catches_beside_the_loop_stays_with_the_rest() {
    // Two 6 mm posts 25 mm tall on a slab; the loop goes round the left one 5 mm from its top,
    // and the skirt round it passes through the right post too.
    let solid = |mesh: &Mesh| Solid::new(mesh).expect("a box is a solid");
    let slab = cuboid(Vec3::ZERO, Vec3::new(30.0, 10.0, 5.0));
    let left = cuboid(Vec3::new(2.0, 2.0, 4.0), Vec3::new(8.0, 8.0, 30.0));
    let right = cuboid(Vec3::new(22.0, 2.0, 4.0), Vec3::new(28.0, 8.0, 30.0));
    let model = solid(&slab)
        .union(&solid(&left))
        .and_then(|joined| joined.union(&solid(&right)))
        .expect("the posts join the slab")
        .mesh();
    let square = vec![
        Vec3::new(2.0, 2.0, 25.0),
        Vec3::new(8.0, 2.0, 25.0),
        Vec3::new(8.0, 8.0, 25.0),
        Vec3::new(2.0, 8.0, 25.0),
    ];
    let looped = along(&model, square, LineShape::Loop).expect("it cuts");
    assert_sound(&looped);
    near(
        volume(&looped.parted.part),
        180.0,
        1e-3,
        "the left post's top, 6 × 6 × 5 mm",
    );
    near(
        volume(&looped.parted.rest),
        volume(&model) - 180.0,
        1e-3,
        "everything else",
    );
}

#[test]
fn a_line_with_too_few_points_cannot_cut() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let error = along(
        &block,
        vec![Vec3::ONE],
        LineShape::Knife { toward: Vec3::Z },
    )
    .expect_err("one point");
    assert!(
        matches!(
            error,
            VolumeError::CutLine(CutLineError::TooFewPoints { .. })
        ),
        "{error:?}"
    );
}

#[test]
fn a_knife_beside_the_model_misses_it() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let line = vec![Vec3::new(20.0, 0.0, 5.0), Vec3::new(20.0, 10.0, 5.0)];
    let error = along(
        &block,
        line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect_err("beside");
    assert!(matches!(error, VolumeError::CutMissed), "{error:?}");
}

#[test]
fn an_empty_mesh_cannot_be_cut() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = along(&Mesh::default(), line, LineShape::Knife { toward: Vec3::Z })
        .expect_err("nothing to cut");
    assert!(matches!(error, VolumeError::EmptyMesh), "{error:?}");
}

#[test]
fn an_open_mesh_is_refused_by_the_exact_cut() {
    let mut open = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    open.faces.truncate(10);
    let line = vec![Vec3::new(4.0, -1.0, 10.0), Vec3::new(4.0, 11.0, 10.0)];
    let error = along(
        &open,
        line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect_err("open");
    assert!(
        matches!(error, VolumeError::Csg(CsgError::NotSolid(_))),
        "{error:?}"
    );
}

#[test]
fn an_open_mesh_is_refused_by_a_loop_across_its_hole() {
    let mut bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let wall = (bar.faces.iter())
        .position(|face| {
            let heights = face.map(|at| bar.vertices[at as usize].z);
            heights.contains(&0.0) && heights.contains(&40.0)
        })
        .expect("a bar has walls");
    bar.faces.remove(wall);
    let error = along(&bar, round(0.0, 0.0, 5.0, 30.0, 16), LineShape::Loop).expect_err("open");
    assert!(
        matches!(error, VolumeError::Csg(CsgError::NotSolid(_))),
        "{error:?}"
    );
}

#[test]
fn a_cut_given_up_on_is_cancelled() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let line = vec![Vec3::new(4.0, -1.0, 10.0), Vec3::new(4.0, 11.0, 10.0)];
    let asked = || true;
    let error = cut_along(
        &block,
        &CutLine {
            points: line,
            shape: LineShape::Knife {
                toward: Vec3::NEG_Z,
            },
        },
        Cancel::when(&asked),
    )
    .expect_err("given up");
    assert!(matches!(error, VolumeError::Cancelled), "{error:?}");
}
