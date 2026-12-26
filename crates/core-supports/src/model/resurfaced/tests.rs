use super::*;
use crate::fixtures::profile;
use core_geometry::{Bvh, Mesh, Transform, cuboid};

/// A 10 mm cube 20 mm over the plate.
fn high() -> Mesh {
    cuboid(Vec3::new(0.0, 0.0, 20.0), Vec3::new(10.0, 10.0, 30.0))
}

fn with(mut mesh: Mesh, other: &Mesh) -> Mesh {
    mesh.append(other);
    mesh
}

/// Supports under `was` at `contacts`, grown, and frozen where asked.
fn standing(was: &Mesh, contacts: &[Vec3], frozen: bool, at: Transform) -> ModelSupports {
    let mut supports = ModelSupports::default();
    for contact in contacts {
        supports.add(*contact, at, 0);
    }
    supports.refresh(was, &Bvh::build(was), at, &[profile()]);
    while frozen && !supports.points().is_empty() {
        supports.freeze(0, at).expect("a grown tree to freeze");
        supports.refresh(was, &Bvh::build(was), at, &[profile()]);
    }
    supports
}

fn carried(supports: &mut ModelSupports, was: &Mesh, now: &Mesh, at: Transform) -> Resurfaced {
    let table = [profile()];
    supports.resurfaced(
        &Placed::new(was, &Bvh::build(was), at),
        &Placed::new(now, &Bvh::build(now), at),
        Profiles::new(&table),
    )
}

const UNDER: Vec3 = Vec3::new(5.0, 5.0, 20.0);

#[test]
fn a_support_under_a_surface_left_as_it_was_stays_grown_or_frozen() {
    let mut open = high();
    // The top, away from the tip, is what the repair closes.
    open.faces
        .retain(|face| (face.iter()).any(|at| open.vertices[*at as usize].z < 30.0));
    for frozen in [false, true] {
        let mut supports = standing(&open, &[UNDER], frozen, Transform::default());
        let before = supports.revision();
        let done = carried(&mut supports, &open, &high(), Transform::default());
        assert_eq!(done, Resurfaced::default(), "frozen: {frozen}");
        assert_eq!(supports.point_count(), 1);
        assert_eq!(supports.frozen().len(), usize::from(frozen));
        assert_ne!(
            supports.revision(),
            before,
            "trees grown against the old mesh are stale"
        );
    }
}

#[test]
fn a_support_whose_shell_was_dropped_goes_and_its_neighbour_stays() {
    let beside = cuboid(Vec3::new(40.0, 0.0, 20.0), Vec3::new(50.0, 10.0, 30.0));
    let both = with(high(), &beside);
    for frozen in [false, true] {
        let contacts = [UNDER, Vec3::new(45.0, 5.0, 20.0)];
        let mut supports = standing(&both, &contacts, frozen, Transform::default());
        let done = carried(&mut supports, &both, &high(), Transform::default());
        assert_eq!((done.removed, done.regrown), (1, 0), "frozen: {frozen}");
        assert_eq!(supports.point_count(), 1);
    }
}

#[test]
fn a_frozen_support_the_new_surface_runs_through_grows_again() {
    let wall = cuboid(Vec3::new(4.0, 4.0, 8.0), Vec3::new(6.0, 6.0, 12.0));
    let walled = with(high(), &wall);
    let mut supports = standing(&high(), &[UNDER], true, Transform::default());
    let done = carried(&mut supports, &high(), &walled, Transform::default());
    assert_eq!((done.removed, done.regrown), (0, 1));
    assert!(supports.frozen().is_empty());
    assert_eq!(supports.points().len(), 1);
}

#[test]
fn a_frozen_support_whose_footing_is_gone_grows_again() {
    // Wide enough that the support stands on it and not on the plate beside.
    let slab = cuboid(Vec3::new(-30.0, -30.0, 0.0), Vec3::new(40.0, 40.0, 2.0));
    let both = with(high(), &slab);
    let mut supports = standing(&both, &[UNDER], true, Transform::default());
    assert!(
        supports.frozen()[0].landing().on_model,
        "it stands on the slab"
    );
    let done = carried(&mut supports, &both, &high(), Transform::default());
    assert_eq!((done.removed, done.regrown), (0, 1));
    assert!(supports.frozen().is_empty());
}

#[test]
fn a_seam_bent_by_less_than_a_tip_reaches_keeps_the_support_at_any_size() {
    let bent = |by: Scalar| cuboid(Vec3::new(0.0, 0.0, 20.0 + by), Vec3::new(10.0, 10.0, 30.0));
    let twice = Transform {
        scale: Vec3::new(2.0, 2.0, 2.0),
        ..Transform::default()
    };
    for (at, by, removed) in [
        (Transform::default(), 0.04, 0),
        (Transform::default(), 0.06, 1),
        (twice, 0.02, 0),
        (twice, 0.04, 1),
    ] {
        let contact = at.to_matrix().transform_point3(UNDER);
        let mut supports = standing(&high(), &[contact], false, at);
        let done = carried(&mut supports, &high(), &bent(by), at);
        assert_eq!(done.removed, removed, "{by} mm at scale {}", at.scale.x);
    }
}
