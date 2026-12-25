use core_geometry::{Transform, Vec3, cuboid};

use super::*;
use crate::ModelHollow;
use crate::drain::{HoleKind, HoleSize};

/// [`holds_resin`] of a block whose floor [`hole`] is drilled up into.
fn holds(settings: &HollowSettings, shape: Mat3, holes: &[DrainHole]) -> bool {
    let block = cuboid(Vec3::new(-10.0, -10.0, 0.0), Vec3::splat(20.0));
    holds_resin((&block, &Bvh::build(&block)), settings, shape, holes)
}

fn hole(kind: HoleKind) -> DrainHole {
    DrainHole {
        kind,
        ..DrainHole::sized(Vec3::ZERO, Vec3::Z, HoleSize::round(3.0, 3.0, 1.0), 0.0)
    }
}

#[test]
fn a_closed_cavity_without_a_drain_hole_holds_resin_and_walled_or_support_holes_do_not_drain_it() {
    let closed = HollowSettings::default();
    assert!(holds(&closed, Mat3::IDENTITY, &[]));
    let undrained = [hole(HoleKind::Walled), hole(HoleKind::Support)];
    assert!(holds(&closed, Mat3::IDENTITY, &undrained));
    assert!(!holds(&closed, Mat3::IDENTITY, &[hole(HoleKind::Drain)]));
}

#[test]
fn a_hole_set_at_a_depth_drains_the_cavity_only_past_the_wall_as_printed() {
    let two_mm_wall = HollowSettings {
        thickness_mm: 2.0,
        ..HollowSettings::default()
    };
    for scale in [0.5, 1.0, 7.5] {
        let kept = |depth_mm: Scalar, lift_mm: Scalar| {
            let own = DrainHole {
                depth_mm: depth_mm / scale,
                lift_mm: lift_mm / scale,
                ..hole(HoleKind::AtDepth)
            };
            holds(
                &two_mm_wall,
                Mat3::from_diagonal(Vec3::splat(scale)),
                &[own],
            )
        };
        assert!(!kept(3.0, 0.0), "3 mm is past the 2 mm wall at {scale}");
        assert!(kept(1.5, 0.0), "1.5 mm stops inside the wall at {scale}");
        assert!(
            kept(3.0, 1.5),
            "a mouth lifted 1.5 mm leaves 1.5 mm of reach at {scale}, short of the 2 mm wall"
        );
    }
}

#[test]
fn a_hole_square_to_a_slanted_face_of_a_stretched_model_drains_past_the_wall() {
    // As printed the face rises 1 in 3, so its normal is (-1, 0, 3); in the model it is 1 in 9.
    let wedge = Mesh::new(
        vec![
            Vec3::new(-90.0, -90.0, -10.0),
            Vec3::new(90.0, -90.0, 10.0),
            Vec3::new(90.0, 90.0, 10.0),
            Vec3::new(-90.0, 90.0, -10.0),
        ],
        vec![[0, 1, 2], [0, 2, 3]],
    );
    let bvh = Bvh::build(&wedge);
    let stretched = Transform {
        scale: Vec3::new(1.0, 1.0, 3.0),
        ..Transform::default()
    };
    let kept = |drilled_at: Transform, normal: Vec3, depth_mm: Scalar| {
        let size = HoleSize::round(3.0, depth_mm, 1.0);
        let hole = ModelHollow::drain_at(&wedge, &bvh, Vec3::ZERO, normal, size, drilled_at)
            .expect("the face is drilled");
        let two_mm_wall = HollowSettings::for_wall(2.0);
        holds_resin((&wedge, &bvh), &two_mm_wall, stretched.unturned(), &[hole])
    };
    let on_plate = Vec3::new(-1.0, 0.0, 3.0);
    assert!(!kept(stretched, on_plate, 2.1), "2.1 mm is past 2 mm");
    assert!(kept(stretched, on_plate, 1.9), "1.9 mm is short of 2 mm");

    // Drilled before the stretch, a millimetre reaches 9.055 / 3.162 = 2.863 mm under the face.
    let as_modelled = Vec3::new(-1.0, 0.0, 9.0);
    let before = Transform::default();
    assert!(!kept(before, as_modelled, 0.72), "2.06 mm is past 2 mm");
    assert!(kept(before, as_modelled, 0.68), "1.95 mm is short of 2 mm");
}

#[test]
fn a_hole_from_the_floor_of_another_is_not_measured_under_a_slanted_face_near_it() {
    let wall = HollowSettings::for_wall(2.9);
    // A model kept in metres stands scaled a thousand times: the slope is as far as printed.
    for scale in [1.0, 1000.0] {
        let hole = DrainHole {
            diameter_mm: 3.0 / scale,
            depth_mm: 3.0 / scale,
            ..hole(HoleKind::AtDepth)
        };
        let corners = [
            Vec3::new(-9.0, -9.0, -10.0),
            Vec3::new(9.0, -9.0, 8.0),
            Vec3::new(9.0, 9.0, 8.0),
            Vec3::new(-9.0, 9.0, -10.0),
        ];
        let slope = Mesh::new(
            corners.map(|corner| corner / scale).to_vec(),
            vec![[0, 1, 2], [0, 2, 3]],
        );
        let shape = Mat3::from_diagonal(Vec3::splat(scale));
        assert!(
            !holds_resin((&slope, &Bvh::build(&slope)), &wall, shape, &[hole]),
            "3 mm along the hole is past 2.9 mm at {scale}, though 45 degrees to the slope 0.7 mm away"
        );
    }
}

#[test]
fn an_open_floor_or_a_mould_lets_its_resin_out() {
    let open = HollowSettings {
        open_toward: Some(Vec3::NEG_Z),
        ..HollowSettings::default()
    };
    let mould = HollowSettings {
        mode: HollowMode::External,
        ..HollowSettings::default()
    };
    assert!(!holds(&open, Mat3::IDENTITY, &[]));
    assert!(!holds(&mould, Mat3::IDENTITY, &[]));
}

#[test]
fn a_forty_millimetre_cube_saves_its_volume_less_its_surface_times_the_wall() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(40.0));
    let saved = hollowing_saves_mm3(&cube, Mat3::IDENTITY, 2.0).expect("70 % of 64 ml");
    assert!(
        (saved - 44_800.0).abs() < 1.0,
        "64000 - 9600 x 2 = 44800 mm³, got {saved}"
    );
}

#[test]
fn a_cube_scaled_twice_saves_what_one_twice_as_large_does() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let saved = hollowing_saves_mm3(&cube, Mat3::from_diagonal(Vec3::splat(2.0)), 2.0)
        .expect("placed, it is the forty millimetre cube");
    assert!(
        (saved - 44_800.0).abs() < 1.0,
        "expected 44800 mm³, got {saved}"
    );
}

#[test]
fn a_small_cube_and_a_thin_plate_are_not_worth_hollowing() {
    let small = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    assert_eq!(
        hollowing_saves_mm3(&small, Mat3::IDENTITY, 2.0),
        None,
        "8000 - 2400 x 2 = 3200 mm³ is under 10 ml"
    );
    let plate = cuboid(Vec3::ZERO, Vec3::new(200.0, 200.0, 4.0));
    assert_eq!(
        hollowing_saves_mm3(&plate, Mat3::IDENTITY, 2.0),
        None,
        "a 4 mm plate is all wall"
    );
}

#[test]
fn a_placed_cube_has_its_closed_form_volume_and_surface() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let (volume, area) = placed_volume_and_area(&cube, Mat3::from_diagonal(Vec3::splat(4.0)));
    assert!(
        (volume - 64_000.0).abs() < 1.0,
        "40³ = 64000 mm³, got {volume}"
    );
    assert!(
        (area - 9_600.0).abs() < 1.0,
        "6 x 40² = 9600 mm², got {area}"
    );
    let saved = raw_saving_mm3(volume, area, 2.0);
    assert!(
        (saved - 44_800.0).abs() < 1.0,
        "64000 - 9600 x 2, got {saved}"
    );
}

#[test]
fn a_saving_under_the_share_is_not_worth_hollowing() {
    let bar = cuboid(Vec3::ZERO, Vec3::new(300.0, 12.0, 12.0));
    let (volume, area) = placed_volume_and_area(&bar, Mat3::IDENTITY);
    let saved = volume - area * 2.0;
    assert!(
        saved >= f64::from(MIN_SAVED_MM3) && saved < f64::from(MIN_SAVED_SHARE) * volume,
        "43200 - 14688 x 2 = 13824 mm³: past 10 ml, under 40 % of 43.2 ml, got {saved}"
    );
    assert_eq!(hollowing_saves_mm3(&bar, Mat3::IDENTITY, 2.0), None);
}
