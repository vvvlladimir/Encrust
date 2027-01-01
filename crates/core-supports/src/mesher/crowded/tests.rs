use crate::fixtures::{box_mesh, profile, shelf_beside_a_wall};
use crate::{Placed, Profiles, SupportPoint, columns, crowded, grow};
use core_geometry::{Bvh, Mesh, Scalar, Transform, Vec3};
use printer_profiles::SupportProfile;

/// The contacts reported of a support asked for at `contact` under `model`.
fn reported(model: &Mesh, contact: Vec3, profile: &SupportProfile) -> Vec<Vec3> {
    let bvh = Bvh::build(model);
    let placed = Placed::new(model, &bvh, Transform::default());
    let profiles = Profiles::single(profile);
    let trees = grow(
        &columns(&[SupportPoint::new(contact)], &placed, profiles),
        &placed,
        profiles,
    );
    assert_eq!(trees.len(), 1, "the support stands");
    crowded(&trees, &placed, profiles)
}

fn clear_by(clearance_mm: Scalar) -> SupportProfile {
    SupportProfile {
        clearance_mm,
        ..profile()
    }
}

#[test]
fn a_support_whose_clearance_does_not_fit_stands_and_is_reported() {
    // No spot within a millimetre is 3 mm off the wall.
    let near = reported(
        &shelf_beside_a_wall(),
        Vec3::new(2.81, 2.5, 13.0),
        &clear_by(3.0),
    );
    assert_eq!(near.len(), 1, "one support, one contact");
}

#[test]
fn a_support_stepped_off_a_wall_by_its_clearance_is_not_reported() {
    let near = reported(
        &shelf_beside_a_wall(),
        Vec3::new(2.81, 2.5, 13.0),
        &clear_by(0.6),
    );
    assert!(near.is_empty(), "reported at {near:?}");
}

#[test]
fn a_support_in_the_open_is_not_reported_whatever_its_clearance() {
    let slab = box_mesh(Vec3::new(-5.0, -5.0, 10.0), Vec3::new(5.0, 5.0, 12.0));
    let near = reported(&slab, Vec3::new(0.0, 0.0, 10.0), &clear_by(3.0));
    assert!(near.is_empty(), "reported at {near:?}");
}

#[test]
fn a_support_standing_on_the_part_is_not_near_what_it_stands_on() {
    let mut model = box_mesh(Vec3::new(-5.0, -5.0, 20.0), Vec3::new(5.0, 5.0, 22.0));
    model.append(&box_mesh(
        Vec3::new(-5.0, -5.0, 0.0),
        Vec3::new(5.0, 5.0, 8.0),
    ));
    let near = reported(&model, Vec3::new(0.0, 0.0, 20.0), &clear_by(1.0));
    assert!(near.is_empty(), "reported at {near:?}");
}
