use std::sync::Arc;

use core_geometry::{Mat3, Mat4, Mesh, Quat, Scalar, Vec3, cuboid};

use super::*;
use crate::fixtures::{joined, sealed};

const SIDE_MM: Scalar = 20.0;
const WALL_MM: Scalar = 2.0;
const VOXEL_MM: Scalar = 0.1;
/// What sampling may miss of the thinnest wall, mm: an eighth of the limit over the root of three.
const SAMPLED_MM: Scalar = (WALL_MM - VOXEL_MM) / 8.0 / 1.732;

/// A 20 mm cube with a 2 mm wall about a 16 mm cubic cavity, as a run would keep it.
fn cube_shell(shape: Mat3) -> Shell {
    let low = Vec3::splat(WALL_MM);
    let high = Vec3::splat(SIDE_MM - WALL_MM);
    let outer = cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM));
    let faces = outer.faces.len();
    Shell {
        mesh: Arc::new(sealed((Vec3::ZERO, Vec3::splat(SIDE_MM)), &[(low, high)])),
        cavity: faces..2 * faces,
        cavity_mm3: (SIDE_MM - 2.0 * WALL_MM).powi(3),
        voxel_mm: VOXEL_MM,
        coarsened: false,
        shape,
        settings: HollowSettings::for_wall(WALL_MM),
    }
}

/// The cube with its top `depth_mm` lower over its whole face.
fn sunk(depth_mm: Scalar) -> Mesh {
    cuboid(Vec3::ZERO, Vec3::new(SIDE_MM, SIDE_MM, SIDE_MM - depth_mm))
}

fn standing() -> Resurfacing {
    Resurfacing {
        carry: Mat4::IDENTITY,
        shape: Mat3::IDENTITY,
    }
}

fn kept(surface: &Mesh, resurfacing: Resurfacing) -> Option<KeptShell> {
    let shell = cube_shell(Mat3::IDENTITY);
    kept_under(&shell, surface, resurfacing, shell.settings.clone())
}

#[test]
fn a_raised_detail_keeps_the_cavity_as_it_was_after_the_new_outside() {
    let block = cuboid(
        Vec3::new(5.0, 5.0, SIDE_MM),
        Vec3::new(15.0, 15.0, SIDE_MM + 1.0),
    );
    let surface = joined(&[cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM)), block]);

    let kept = kept(&surface, standing()).expect("a raised detail leaves the wall whole");

    let was = cube_shell(Mat3::IDENTITY);
    assert_eq!(kept.thinnest_mm, None, "the wall is the 2 mm asked for");
    assert_eq!(
        kept.shell.cavity,
        surface.faces.len()..surface.faces.len() + 12
    );
    assert_eq!(
        kept.shell.mesh.faces[..surface.faces.len()],
        surface.faces[..]
    );
    assert_eq!(
        kept.shell.mesh.vertices[..surface.vertices.len()],
        surface.vertices[..]
    );
    assert_eq!(
        kept.shell.cavity_mm3, was.cavity_mm3,
        "16 mm cubed, as it was"
    );
}

#[test]
fn a_shallow_sunk_detail_keeps_the_cavity_and_says_how_thin_the_wall_came() {
    let kept = kept(&sunk(0.6), standing()).expect("1.4 mm is over half the wall");

    let thinnest = kept
        .thinnest_mm
        .expect("the top wall is thinner than asked");
    assert!(
        (thinnest - 1.4).abs() <= SAMPLED_MM,
        "2 mm less 0.6 mm sunk is 1.4 mm, got {thinnest}"
    );
}

#[test]
fn a_detail_sunk_past_half_the_wall_asks_for_the_cavity_cut_again() {
    assert!(
        kept(&sunk(1.2), standing()).is_none(),
        "0.8 mm is under half of 2 mm"
    );
}

#[test]
fn a_detail_sunk_through_into_the_cavity_asks_for_it_cut_again() {
    assert!(
        kept(&sunk(3.0), standing()).is_none(),
        "the top is inside the cavity"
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
    assert!(kept_under(&shell, &surface, standing(), mould).is_none());
    assert!(kept_under(&shell, &surface, standing(), open).is_none());
}

#[test]
fn a_size_pressed_into_the_mesh_carries_the_cavity_with_it() {
    let doubled = Mat3::from_diagonal(Vec3::splat(2.0));
    let shell = cube_shell(doubled);
    let surface = cuboid(Vec3::ZERO, Vec3::splat(2.0 * SIDE_MM));
    let pressed = Resurfacing {
        carry: Mat4::from_mat3(doubled),
        shape: Mat3::IDENTITY,
    };

    let kept = kept_under(&shell, &surface, pressed, shell.settings.clone())
        .expect("the doubling is pressed in, not added to it");

    let cavity = &kept.shell.mesh.vertices[surface.vertices.len()..];
    let low = cavity.iter().fold(Vec3::INFINITY, |low, at| low.min(*at));
    assert!(
        low.abs_diff_eq(Vec3::splat(4.0), 1e-4),
        "the 2 mm corner doubles to 4 mm, got {low}"
    );
    assert_eq!(kept.shell.shape, Mat3::IDENTITY);
}

#[test]
fn a_turn_and_a_move_pressed_into_the_mesh_keep_the_cavity_inside() {
    let turn = Quat::from_rotation_z(0.7);
    let carry = Mat4::from_rotation_translation(turn, Vec3::new(30.0, -5.0, 1.0));
    let outer = cuboid(Vec3::ZERO, Vec3::splat(SIDE_MM));
    let surface = Mesh::new(
        outer
            .vertices
            .iter()
            .map(|at| carry.transform_point3(*at))
            .collect(),
        outer.faces.clone(),
    );
    let placed = Resurfacing {
        carry,
        shape: Mat3::IDENTITY,
    };

    let kept = kept(&surface, placed).expect("a turn keeps every length");

    let centre = carry.transform_point3(Vec3::splat(SIDE_MM / 2.0));
    let cavity = &kept.shell.mesh.vertices[surface.vertices.len()..];
    assert!(
        cavity
            .iter()
            .all(|at| ((*at - centre).length() - 8.0 * 3.0_f32.sqrt()).abs() < 1e-3),
        "every corner of the 16 mm cavity stands its half diagonal from the centre"
    );
    assert_eq!(kept.thinnest_mm, None);
}

#[test]
fn a_carry_that_changes_the_plate_lengths_is_cut_again() {
    let doubled = Mat3::from_diagonal(Vec3::splat(2.0));
    let surface = cuboid(Vec3::ZERO, Vec3::splat(2.0 * SIDE_MM));
    let grown = Resurfacing {
        carry: Mat4::from_mat3(doubled),
        shape: doubled,
    };
    assert!(kept(&surface, grown).is_none(), "the wall would stand 4 mm");
}

#[test]
fn a_wide_face_is_sampled_inside_not_only_at_its_corners() {
    let triangle = [
        Vec3::ZERO,
        Vec3::new(10.0, 0.0, 0.0),
        Vec3::new(0.0, 10.0, 0.0),
    ];
    let middles = split_until(triangle, 1.0);
    assert!(!middles.is_empty());
    assert!(
        middles
            .iter()
            .any(|at| at.distance(Vec3::new(3.3, 3.3, 0.0)) < 1.0),
        "a point near the middle of the face is sampled"
    );
    assert!(
        split_until(triangle, 20.0).is_empty(),
        "its corners cover a narrow face"
    );
}
