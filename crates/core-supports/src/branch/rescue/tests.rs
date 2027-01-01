use super::{heads, tries};
use crate::Profiles;
use crate::SupportPoint;
use crate::column::{column, has_head, head_has_air};
use crate::fixtures::{box_mesh, profile, shelf_beside_a_wall, slab_with_lip, trees_on};
use crate::placed::Placed;
use core_geometry::{Bvh, Transform, Vec3, ball};
use printer_profiles::SupportProfile;

#[test]
fn a_tip_by_a_lip_over_open_air_is_moved_along_its_face_to_where_a_head_fits() {
    // 0.1 mm short of the lip no head fits, turned or not, within the 0.3 mm a contact first
    // steps, and no small pillar has a part under it to stand on.
    let contact = Vec3::new(9.9, 0.0, 10.0);
    let table = [profile()];
    let profiles = Profiles::new(&table).expect("one profile");
    let points = [SupportPoint::new(contact)];
    let trees = trees_on(&points, &slab_with_lip(), Transform::default(), profiles);

    let tree = trees
        .iter()
        .find(|tree| tree.points().any(|point| point == 0))
        .expect("the tip is carried");
    let tip = tree
        .nodes()
        .iter()
        .find(|node| node.is_leaf())
        .expect("a tip");
    let neck = tree.nodes()[tip.parent.expect("a head under the tip")].position;
    assert!(
        has_head(tip.position, neck),
        "a head, not a bare strut: to {neck}"
    );
    let moved = tip.position - contact;
    assert!(
        moved.x < -0.3 && moved.length() <= 1.0 + 1e-4 && moved.z.abs() < 0.05 + 1e-4,
        "moved away from the lip, over 0.3 mm and within 1 mm at its height, by {moved}"
    );
}

fn clear_by_half_a_millimetre() -> SupportProfile {
    let mut slim = profile();
    slim.tip.contact_diameter_mm = 0.3;
    slim.middle.diameter_mm = 0.8;
    slim.clearance_mm = 0.5;
    slim
}

#[test]
fn heads_with_their_clearance_are_tried_before_those_without() {
    let model = shelf_beside_a_wall();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let profile = clear_by_half_a_millimetre();

    let airy: Vec<bool> = heads(&placed, Vec3::new(2.5, 2.5, 13.0), &profile)
        .map(|head| head_has_air(&placed, head, &profile, profile.clearance_mm))
        .collect();

    assert!(airy.contains(&true) && airy.contains(&false), "{airy:?}");
    assert!(airy.is_sorted_by(|one, next| one >= next), "{airy:?}");
}

#[test]
fn a_head_off_the_island_is_not_tried_before_one_on_it() {
    // A bead hangs 0.6 mm off the wall; past it a slab begins at the height of its low point.
    let mut model = shelf_beside_a_wall();
    let low = Vec3::new(2.6, 2.5, 12.7);
    model.append(&ball(low + Vec3::Z * 0.3, 0.3, 16, 32));
    model.append(&box_mesh(
        Vec3::new(3.0, 0.0, 12.7),
        Vec3::new(8.0, 5.0, 13.0),
    ));
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());

    let tried: Vec<Vec3> = heads(&placed, low, &clear_by_half_a_millimetre())
        .map(|(contact, _)| contact)
        .collect();

    assert!(
        tried.iter().any(|at| *at != low),
        "a moved one is tried too"
    );
    assert_eq!(tried.first(), Some(&low), "the bead's own contact is first");
}

#[test]
fn a_support_stepped_for_air_is_tried_where_it_was_asked_too() {
    let model = shelf_beside_a_wall();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let profile = clear_by_half_a_millimetre();
    let asked = Vec3::new(2.81, 2.5, 13.0);

    let stepped = column(&placed, 0, 0, asked, &profile).expect("a head fits");

    assert!(
        stepped.contact.distance(asked) > 0.05,
        "stepped off the wall"
    );
    let straight = |(contact, neck): (Vec3, Vec3)| {
        contact.abs_diff_eq(asked, 1e-4) && (neck - contact).normalize().abs_diff_eq(-Vec3::Z, 1e-4)
    };
    assert!(
        tries(&placed, &stepped, &profile).any(straight),
        "the head it was stepped from is never tried"
    );
}
