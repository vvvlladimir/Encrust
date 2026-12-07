//! A joint planned beside other cuts of the same model: their seams stop its fixings, the room
//! their fixings take moves its own or refuses one asked there, and halves that cannot be pushed
//! together take none.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::sync::Arc;

use core_geometry::{Mesh, Vec3, cuboid};
use core_joint::{
    Change, Claim, Fit, JointError, JointKind, Joints, Nearby, Refusal, joinable, joinable_along,
};

#[path = "shared/block.rs"]
#[expect(dead_code, reason = "the joined halves it shares are other tests'")]
mod block;

use block::*;

/// The block's cut face, 40 by 20 mm at 10 mm up.
fn face() -> Mesh {
    cuboid(Vec3::new(0.0, 0.0, 10.0), Vec3::new(40.0, 20.0, 10.0))
}

/// Cut 5's fixing standing upright through the block at `at` on its cut, 3 mm round.
fn standing_at(at: Vec3) -> (usize, Claim) {
    let axis = [at - Vec3::Z * 6.0, at + Vec3::Z * 6.0];
    (
        4,
        Claim {
            axis,
            radius_mm: 3.0,
        },
    )
}

#[test]
fn a_seam_3_mm_over_the_cut_leaves_no_room_for_a_6_mm_pin() {
    let (mesh, plane) = block();
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let pins = of_kind(JointKind::Pins);
    let (alone, _) = on.fit(&pins, &Nearby::default()).expect("it can be built");
    assert_eq!(
        alone.placed, 1,
        "20 mm of block over the cut holds a 6 mm pin"
    );
    let over = cuboid(Vec3::new(0.0, 0.0, 13.0), Vec3::new(40.0, 20.0, 13.01));
    let beside = Nearby::new(&face(), &[&over], &[]);
    let (fit, _) = on.fit(&pins, &beside).expect("it can be built");
    assert_eq!(
        fit.placed, 0,
        "3 mm to the next seam, less the wall, is under half of 6 mm"
    );
}

#[test]
fn a_pin_moves_off_room_another_cut_takes() {
    let (mesh, plane) = block();
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let pins = of_kind(JointKind::Pins);
    let (alone, _) = on.fit(&pins, &Nearby::default()).expect("it can be built");
    let taken = standing_at(alone.spots[0].at_mm);
    let (fit, _) = on
        .fit(&pins, &Nearby::new(&face(), &[], &[taken]))
        .expect("it can be built");
    assert_eq!(fit.placed, 1, "the face has room off the middle");
    assert!(
        !fit.claims[0].meets(&taken.1),
        "the pin keeps clear of the other cut's"
    );
}

#[test]
fn a_pin_asked_in_room_another_cut_takes_is_refused_naming_it() {
    let (mesh, plane) = block();
    let on = joinable(mesh, None, plane).expect("the plane crosses it");
    let joints = Joints {
        at: vec![Vec3::new(20.0, 10.0, 10.0)],
        ..of_kind(JointKind::Pins)
    };
    let beside = Nearby::new(&face(), &[], &[standing_at(Vec3::new(20.0, 10.0, 10.0))]);
    let (fit, _) = on.fit(&joints, &beside).expect("it can be built");
    assert_eq!(fit.placed, 0);
    assert_eq!(fit.spots[0].refused, Some(Refusal::Taken { cut: 4 }));
}

/// A part 10 mm tall cut off a rest whose roof stands `over_mm` above it: the rest, the part,
/// their seam and the column through the cut, one closed solid the pin is sounded in.
fn roofed(over_mm: f32) -> (Mesh, Mesh, Mesh, Mesh) {
    let roof = 15.0 + over_mm;
    let mut rest = cuboid(Vec3::ZERO, Vec3::new(12.0, 10.0, 5.0));
    rest.append(&cuboid(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(2.0, 10.0, roof + 2.0),
    ));
    rest.append(&cuboid(
        Vec3::new(0.0, 0.0, roof),
        Vec3::new(12.0, 10.0, roof + 2.0),
    ));
    let part = cuboid(Vec3::new(3.0, 1.0, 5.0), Vec3::new(11.0, 9.0, 15.0));
    let mut seam = cuboid(Vec3::new(3.0, 1.0, 4.0), Vec3::new(11.0, 9.0, 5.0));
    let up: Vec<bool> = seam
        .triangles()
        .map(|face| face.normal_unnormalized().z > 0.0)
        .collect();
    let mut kept = up.into_iter();
    seam.faces.retain(|_| kept.next().unwrap_or(false));
    let printed = cuboid(Vec3::new(3.0, 1.0, 0.0), Vec3::new(11.0, 9.0, 15.0));
    (rest, part, seam, printed)
}

/// What `joints` comes to on [`roofed`]'s seam.
fn under_a_roof(over_mm: f32, joints: &Joints) -> Result<Fit, JointError> {
    let (rest, part, seam, printed) = roofed(over_mm);
    let on = joinable_along(Arc::new(printed), (rest, part), (Some(Vec3::Z), &seam))
        .expect("the seam is flat");
    Ok(on.fit(joints, &Nearby::default())?.0)
}

#[test]
fn a_pin_under_a_roof_of_the_rest_is_no_longer_than_the_part_goes_on_by() {
    let pins = of_kind(JointKind::Pins);
    let room = under_a_roof(12.0, &pins).expect("pins have sizes");
    assert_eq!(
        room.placed, 1,
        "12 mm under the roof takes the whole 6 mm pin"
    );
    assert!(room.changes.is_empty(), "{:?}", room.changes);
    let short = under_a_roof(4.0, &pins).expect("pins have sizes");
    let built = short.spots[0].size_mm.expect("a shorter pin stands")[1];
    // Straight up the part goes 4.2 mm: the roof and what may sink; leant, a little further.
    assert!(
        (4.1..6.0).contains(&built),
        "expected 4.2 mm up to under the 6 mm asked, got {built} mm"
    );
    let smaller = |change: &Change| matches!(change, Change::Smaller { .. });
    assert!(short.changes.iter().any(smaller), "{:?}", short.changes);
}

#[test]
fn a_key_taller_than_the_part_goes_on_by_is_blocked() {
    let mut key = of_kind(JointKind::Key);
    key.key.height_mm = 3.0;
    assert_eq!(
        under_a_roof(2.0, &key).map(|_| ()),
        Err(JointError::Blocked)
    );
}
