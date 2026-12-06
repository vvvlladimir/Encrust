//! A joint planned beside other cuts of the same model: their seams stop its fixings, the room
//! their fixings take moves its own or refuses one asked there, and halves that cannot be pushed
//! together take none.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::sync::Arc;

use core_geometry::{Mesh, Vec3, cuboid};
use core_joint::{Claim, JointError, JointKind, Joints, Nearby, Refusal, joinable, joinable_along};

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

#[test]
fn a_part_under_a_roof_of_the_rest_takes_no_joint() {
    // The rest stands a post up one side and a roof 2 mm over the part cut off it.
    let mut rest = cuboid(Vec3::ZERO, Vec3::new(10.0, 10.0, 5.0));
    rest.append(&cuboid(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(2.0, 10.0, 12.0),
    ));
    rest.append(&cuboid(
        Vec3::new(0.0, 0.0, 10.0),
        Vec3::new(10.0, 10.0, 12.0),
    ));
    let part = cuboid(Vec3::new(4.0, 0.0, 5.0), Vec3::new(8.0, 10.0, 8.0));
    let mut seam = cuboid(Vec3::new(4.0, 0.0, 4.0), Vec3::new(8.0, 10.0, 5.0));
    let up: Vec<bool> = seam
        .triangles()
        .map(|face| face.normal_unnormalized().z > 0.0)
        .collect();
    let mut kept = up.into_iter();
    seam.faces.retain(|_| kept.next().unwrap_or(false));
    let printed = Arc::new(Mesh::default());
    let on =
        joinable_along(printed, (rest, part), (Some(Vec3::Z), &seam)).expect("the seam is flat");
    let error = on
        .fit(&of_kind(JointKind::Pins), &Nearby::default())
        .map(|_| ());
    assert_eq!(error, Err(JointError::Blocked));
}
