use core_geometry::{Bvh, Mat3, Mesh, Quat, Scalar, Transform, Vec3, cuboid, signed_volume};

use super::*;
use crate::fixtures::{SHELL_SIDE_MM as SIDE_MM, SHELL_WALL_MM as WALL_MM, cube_shell, joined};

/// The cube with its top `depth_mm` lower over its whole face.
fn sunk(depth_mm: Scalar) -> Mesh {
    cuboid(Vec3::ZERO, Vec3::new(SIDE_MM, SIDE_MM, SIDE_MM - depth_mm))
}

/// A carry doubling every length.
fn doubling() -> Transform {
    Transform {
        scale: Vec3::splat(2.0),
        ..Transform::default()
    }
}

fn standing() -> Resurfacing {
    Resurfacing {
        carry: Transform::default(),
        shape: Mat3::IDENTITY,
    }
}

fn kept_by(shell: &Shell, surface: &Mesh, resurfacing: Resurfacing) -> Option<Shell> {
    kept_asked(shell, surface, resurfacing, shell.settings.clone())
}

fn kept_asked(
    shell: &Shell,
    surface: &Mesh,
    resurfacing: Resurfacing,
    settings: HollowSettings,
) -> Option<Shell> {
    let bvh = Bvh::build(surface);
    kept_under(
        shell,
        (surface, &bvh),
        resurfacing,
        settings,
        Cancel::never(),
    )
    .expect("a run never stopped is not cancelled")
}

fn kept(surface: &Mesh, resurfacing: Resurfacing) -> Option<Shell> {
    kept_by(&cube_shell(Mat3::IDENTITY), surface, resurfacing)
}

#[test]
fn a_raised_detail_keeps_the_cavity_as_it_was_after_the_new_outside() {
    let block = cuboid(
        Vec3::new(5.0, 5.0, SIDE_MM),
        Vec3::new(15.0, 15.0, SIDE_MM + 1.0),
    );
    let surface = joined(&[cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM)), block]);

    let kept = kept(&surface, standing()).expect("a raised detail keeps the cavity");

    let was = cube_shell(Mat3::IDENTITY);
    assert_eq!(kept.cavity, surface.faces.len()..surface.faces.len() + 12);
    assert_eq!(kept.mesh.faces[..surface.faces.len()], surface.faces[..]);
    assert_eq!(
        kept.mesh.vertices[..surface.vertices.len()],
        surface.vertices[..]
    );
    assert_eq!(kept.cavity_mm3, was.cavity_mm3, "16 mm cubed, as it was");
}

#[test]
fn a_detail_sunk_into_the_wall_keeps_the_cavity_where_it_was() {
    for depth_mm in [0.6, 1.5] {
        let kept = kept(&sunk(depth_mm), standing())
            .unwrap_or_else(|| panic!("{depth_mm} mm sunk keeps the cavity"));
        let cavity = &kept.mesh.vertices[sunk(depth_mm).vertices.len()..];
        let high = cavity
            .iter()
            .fold(Vec3::NEG_INFINITY, |high, at| high.max(*at));
        assert!(
            high.abs_diff_eq(Vec3::splat(SIDE_MM - WALL_MM), 1e-5),
            "{depth_mm} mm sunk: the cavity still tops out at 18 mm, got {high}"
        );
    }
}

#[test]
fn a_detail_cut_through_the_wall_opens_the_cavity_exactly() {
    // The top comes down to 17 mm, under the cavity's 18 mm ceiling: an open cup is left.
    let surface = sunk(3.0);

    let kept = kept(&surface, standing()).expect("a cut through the wall keeps the cavity");

    let top = kept
        .mesh
        .vertices
        .iter()
        .map(|at| at.z)
        .fold(Scalar::MIN, Scalar::max);
    assert!(
        top <= 17.0 + 1e-4,
        "nothing stands over the cut, got {top} mm"
    );
    let cup = 20.0 * 20.0 * 17.0 - 16.0 * 16.0 * 15.0;
    let volume = signed_volume(&kept.mesh);
    assert!(
        (volume - cup).abs() < 1e-2,
        "a 20 by 20 by 17 mm block less a 16 by 16 by 15 mm cavity is {cup} mm³, got {volume}"
    );
    assert!(
        !kept.cavity.is_empty(),
        "the cavity's own faces are still named"
    );
    let saved = 16.0 * 16.0 * 15.0;
    assert!(
        (kept.cavity_mm3 - saved).abs() < 1e-2,
        "the resin saved is the 16 by 16 by 15 mm left under the cut, {saved} mm³, got {}",
        kept.cavity_mm3
    );
}

#[test]
fn a_mould_or_an_open_floor_is_cut_again() {
    let surface = cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM));
    let shell = cube_shell(Mat3::IDENTITY);
    let mould = HollowSettings {
        mode: HollowMode::External,
        ..shell.settings.clone()
    };
    let open = HollowSettings {
        open_toward: Some(Vec3::NEG_Z),
        ..shell.settings.clone()
    };
    assert!(kept_asked(&shell, &surface, standing(), mould).is_none());
    assert!(kept_asked(&shell, &surface, standing(), open).is_none());
}

#[test]
fn a_size_pressed_into_the_mesh_carries_the_cavity_with_it() {
    let doubled = Mat3::from_diagonal(Vec3::splat(2.0));
    let shell = cube_shell(doubled);
    let surface = cuboid(Vec3::ZERO, Vec3::splat(2.0 * SIDE_MM));
    let pressed = Resurfacing {
        carry: doubling(),
        shape: Mat3::IDENTITY,
    };

    let kept =
        kept_by(&shell, &surface, pressed).expect("the doubling is pressed in, not added to it");

    let cavity = &kept.mesh.vertices[surface.vertices.len()..];
    let low = cavity.iter().fold(Vec3::INFINITY, |low, at| low.min(*at));
    assert!(
        low.abs_diff_eq(Vec3::splat(4.0), 1e-4),
        "the 2 mm corner doubles to 4 mm, got {low}"
    );
    assert_eq!(kept.shape, Mat3::IDENTITY);
}

#[test]
fn a_turn_and_a_move_pressed_into_the_mesh_keep_the_cavity_inside() {
    let turn = Quat::from_rotation_z(0.7);
    let carry = Transform {
        translation: Vec3::new(30.0, -5.0, 1.0),
        rotation: turn,
        ..Transform::default()
    };
    let surface = transform_mesh(&cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM)), carry);
    let placed = Resurfacing {
        carry,
        shape: Mat3::IDENTITY,
    };

    let kept = kept(&surface, placed).expect("a turn keeps every length");

    let centre = carry
        .to_matrix()
        .transform_point3(Vec3::splat(SIDE_MM / 2.0));
    let cavity = &kept.mesh.vertices[surface.vertices.len()..];
    assert!(
        cavity
            .iter()
            .all(|at| ((*at - centre).length() - 8.0 * 3.0_f32.sqrt()).abs() < 1e-3),
        "every corner of the 16 mm cavity stands its half diagonal from the centre"
    );
}

#[test]
fn a_carry_that_changes_the_plate_lengths_is_cut_again() {
    let doubled = Mat3::from_diagonal(Vec3::splat(2.0));
    let surface = cuboid(Vec3::ZERO, Vec3::splat(2.0 * SIDE_MM));
    let grown = Resurfacing {
        carry: doubling(),
        shape: doubled,
    };
    assert!(kept(&surface, grown).is_none(), "the wall would stand 4 mm");
}
