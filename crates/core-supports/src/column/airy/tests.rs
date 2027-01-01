use crate::column::{Column, has_head};
use crate::fixtures::{box_mesh, columns_on, profile, shelf_beside_a_wall, shelves_beside_a_wall};
use crate::{Profiles, SupportPoint};
use core_geometry::{Mesh, Scalar, Transform, Vec3};
use printer_profiles::SupportProfile;

/// The profile the crowded walls were reported with: a 0.3 mm tip on a 0.8 mm pillar.
fn slim(clearance_mm: Scalar) -> SupportProfile {
    let mut slim = profile();
    slim.tip.contact_diameter_mm = 0.3;
    slim.middle.diameter_mm = 0.8;
    slim.clearance_mm = clearance_mm;
    slim
}

fn column_at(model: &Mesh, contact: Vec3, profile: &SupportProfile) -> Column {
    let points = [SupportPoint::new(contact)];
    let found = columns_on(
        &points,
        model,
        Transform::default(),
        Profiles::single(profile),
    );
    *found.first().expect("the contact is held")
}

/// How far the head stands off the wall x = 2, mm: its contact's rim or its neck's.
fn gap_mm(column: &Column, profile: &SupportProfile) -> Scalar {
    let tip = column.contact.x - profile.contact_radius_mm();
    let neck = column.neck.x - profile.pillar_radius_mm();
    tip.min(neck) - 2.0
}

#[test]
fn a_head_beside_a_wall_stands_its_clearance_off_it() {
    // Straight down from 0.81 mm off the wall a 0.8 mm neck leaves 0.41 mm (issue 374).
    for (model, z) in [
        (shelf_beside_a_wall(), 13.0),
        (shelves_beside_a_wall(), 9.5),
    ] {
        for clearance_mm in [0.5, 0.6, 1.2] {
            let profile = slim(clearance_mm);
            let contact = Vec3::new(2.81, 2.5, z);
            let column = column_at(&model, contact, &profile);
            let gap_mm = gap_mm(&column, &profile);
            assert!(has_head(column.contact, column.neck));
            assert!(
                gap_mm >= clearance_mm - 0.01,
                "{clearance_mm} mm asked, {gap_mm} mm left"
            );
            assert!(
                column.contact.distance(contact) <= 1.0 + 1e-4,
                "stepped no further than a millimetre, to {}",
                column.contact
            );
        }
    }
}

#[test]
fn a_head_never_leans_for_air() {
    // From up against the wall to well past its clearance, as far as 3 mm asks.
    for clearance_mm in [0.5, 1.2, 3.0] {
        let profile = slim(clearance_mm);
        for step in 0..20 {
            let contact = Vec3::new(2.5 + 0.2 * step as Scalar, 2.5, 13.0);
            let column = column_at(&shelf_beside_a_wall(), contact, &profile);
            let head = (column.neck - column.contact).normalize();
            assert!(
                head.abs_diff_eq(-Vec3::Z, 1e-4),
                "{clearance_mm} mm asked at {contact}: the head leaves along {head}"
            );
        }
    }
}

#[test]
fn a_clearance_that_fits_nowhere_leaves_the_support_where_it_was_asked() {
    let contact = Vec3::new(2.81, 2.5, 13.0);
    let column = column_at(&shelf_beside_a_wall(), contact, &slim(3.0));
    assert!(
        column.contact.abs_diff_eq(contact, 1e-4),
        "0.41 mm is more than the least air, so nothing is gained by a step, to {}",
        column.contact
    );
}

#[test]
fn a_head_in_the_open_hangs_straight_down_whatever_its_clearance() {
    let slab = box_mesh(Vec3::new(-5.0, -5.0, 10.0), Vec3::new(5.0, 5.0, 12.0));
    let contact = Vec3::new(4.5, 0.0, 10.0);
    let profile = slim(3.0);
    let column = column_at(&slab, contact, &profile);
    let below = contact - Vec3::Z * profile.top.length_mm;
    assert!(column.contact.abs_diff_eq(contact, 1e-4));
    assert!(
        column.neck.abs_diff_eq(below, 1e-4),
        "straight down, got {}",
        column.neck
    );
}

#[test]
fn a_contact_on_an_islands_low_point_is_not_stepped_off_it() {
    // A bead 0.6 mm across hangs 0.6 mm off the wall; 0.7 mm on, a slab begins at its height.
    let mut model = shelf_beside_a_wall();
    let low = Vec3::new(2.6, 2.5, 12.7);
    model.append(&core_geometry::ball(low + Vec3::Z * 0.3, 0.3, 16, 32));
    model.append(&box_mesh(
        Vec3::new(3.3, 0.0, 12.7),
        Vec3::new(8.0, 5.0, 13.0),
    ));
    let column = column_at(&model, low, &slim(0.5));
    assert!(
        column.contact.distance(low) <= slim(0.5).contact_radius_mm(),
        "the tip leaves the bead's low point, where it begins on nothing, for {}",
        column.contact
    );
}
