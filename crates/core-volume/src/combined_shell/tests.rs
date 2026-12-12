use core_geometry::{Mat3, Scalar, Transform, Vec3, cuboid, signed_volume};

use super::*;
use crate::HollowMode;
use crate::combine_exact;
use crate::fixtures::{SHELL_SIDE_MM as SIDE_MM, cube_shell};

/// What f32 sums over a few boxes' faces drift by, mm³.
const VOLUME_MM3: Scalar = 0.5;
/// The 16 mm square across [`cube_shell`]'s cavity, mm².
const CAVITY_SECTION_MM2: Scalar = 16.0 * 16.0;

/// Standing `x_mm` along X.
fn at(x_mm: Scalar) -> Transform {
    Transform {
        translation: Vec3::new(x_mm, 0.0, 0.0),
        ..Transform::default()
    }
}

fn cube_at(x_mm: Scalar) -> Mesh {
    cuboid(
        Vec3::new(x_mm, 0.0, 0.0),
        Vec3::new(x_mm + SIDE_MM, SIDE_MM, SIDE_MM),
    )
}

/// [`cube_shell`]'s cube at the origin and a second half over it at 10 mm, `op` over them,
/// each hollow as `hollow` says.
fn combined(op: Boolean, hollow: [bool; 2]) -> Option<Shell> {
    let shell = cube_shell(Mat3::IDENTITY);
    let outsides = [cube_at(0.0), cube_at(10.0)];
    let operands: Vec<Operand<'_>> = (outsides.iter().zip([at(0.0), at(10.0)]))
        .zip(hollow)
        .map(|((outside, placement), hollow)| Operand {
            outside,
            shell: hollow.then_some((&shell, placement)),
        })
        .collect();
    let outside = combine_exact(&outsides, op).expect("two cubes combine exactly");
    let outside = Outside {
        mesh: &outside,
        sampled: false,
    };
    combined_shell(
        outside,
        &operands,
        op,
        shell.settings.clone(),
        Cancel::never(),
    )
    .expect("a run never stopped is not cancelled")
}

fn assert_volumes(shell: &Shell, (printed_mm3, cavity_mm3): (Scalar, Scalar)) {
    let volume = signed_volume(&shell.mesh);
    assert!(
        (volume - printed_mm3).abs() < VOLUME_MM3,
        "{printed_mm3} mm³ printed, got {volume}"
    );
    assert!(
        (shell.cavity_mm3 - cavity_mm3).abs() < VOLUME_MM3,
        "{cavity_mm3} mm³ of cavity, got {}",
        shell.cavity_mm3
    );
}

#[test]
fn a_solid_joined_to_a_hollow_model_fills_the_cavity_it_stands_in() {
    let shell = combined(Boolean::Union, [true, false]).expect("the first cube is hollow");

    // The cavity is left from x 2 to 10 mm; the 20 × 20 × 30 mm union prints the rest.
    let cavity = 8.0 * CAVITY_SECTION_MM2;
    assert_volumes(&shell, (12_000.0 - cavity, cavity));
}

#[test]
fn two_hollow_models_joined_keep_both_cavities_and_the_walls_between_them() {
    let shell = combined(Boolean::Union, [true, true]).expect("both cubes are hollow");

    // Empty from x 2 to 10, 12 to 18 and 20 to 28 mm: each wall stands in the other's cavity.
    let cavity = 22.0 * CAVITY_SECTION_MM2;
    assert_volumes(&shell, (12_000.0 - cavity, cavity));
}

#[test]
fn a_solid_taken_out_of_a_hollow_model_opens_its_cavity() {
    let shell = combined(Boolean::Difference, [true, false]).expect("the first cube is hollow");

    // A cup 10 mm deep open at x = 10 mm: its cavity reaches the cut, no skin across it.
    let cavity = 8.0 * CAVITY_SECTION_MM2;
    assert_volumes(&shell, (10.0 * SIDE_MM * SIDE_MM - cavity, cavity));
    let far = (shell.mesh.vertices.iter()).fold(Scalar::MIN, |far, at| far.max(at.x));
    assert!(
        far <= 10.0 + 1e-4,
        "nothing stands past the cut at 10 mm, got {far}"
    );
}

#[test]
fn a_hollow_model_taken_out_of_a_solid_cuts_by_its_outside() {
    assert!(combined(Boolean::Difference, [false, true]).is_none());
}

#[test]
fn two_hollow_models_intersected_are_empty_wherever_either_was() {
    let shell = combined(Boolean::Intersection, [true, true]).expect("both cubes are hollow");

    // The 10 mm overlap is empty wherever either cavity is, which is across all of it.
    let cavity = 10.0 * CAVITY_SECTION_MM2;
    assert_volumes(&shell, (10.0 * SIDE_MM * SIDE_MM - cavity, cavity));
}

#[test]
fn a_mould_is_not_carried() {
    let mut mould = cube_shell(Mat3::IDENTITY);
    mould.settings.mode = HollowMode::External;
    let outside = cube_at(0.0);
    let operands = [
        Operand {
            outside: &outside,
            shell: Some((&mould, at(0.0))),
        },
        Operand {
            outside: &outside,
            shell: None,
        },
    ];
    let outside = Outside {
        mesh: &outside,
        sampled: false,
    };
    let kept = combined_shell(
        outside,
        &operands,
        Boolean::Union,
        mould.settings.clone(),
        Cancel::never(),
    )
    .expect("a run never stopped is not cancelled");
    assert!(kept.is_none());
}

#[test]
fn a_model_resized_since_it_was_hollowed_is_not_carried() {
    let shell = cube_shell(Mat3::IDENTITY);
    let outside = cube_at(0.0);
    let doubled = Transform {
        scale: Vec3::splat(2.0),
        ..Transform::default()
    };
    let operands = [
        Operand {
            outside: &outside,
            shell: Some((&shell, doubled)),
        },
        Operand {
            outside: &outside,
            shell: None,
        },
    ];
    let outside = Outside {
        mesh: &outside,
        sampled: false,
    };
    let kept = combined_shell(
        outside,
        &operands,
        Boolean::Union,
        shell.settings.clone(),
        Cancel::never(),
    )
    .expect("a run never stopped is not cancelled");
    assert!(kept.is_none());
}

#[test]
fn a_sampled_combination_appends_the_cavities_after_its_outside() {
    let shell = cube_shell(Mat3::IDENTITY);
    let outsides = [cube_at(0.0), cube_at(10.0)];
    let operands = [
        Operand {
            outside: &outsides[0],
            shell: Some((&shell, at(0.0))),
        },
        Operand {
            outside: &outsides[1],
            shell: None,
        },
    ];
    let union = combine_exact(&outsides, Boolean::Union).expect("two cubes combine exactly");
    let outside = Outside {
        mesh: &union,
        sampled: true,
    };

    let kept = combined_shell(
        outside,
        &operands,
        Boolean::Union,
        shell.settings.clone(),
        Cancel::never(),
    )
    .expect("a run never stopped is not cancelled")
    .expect("the first cube is hollow");

    let faces = union.faces.len();
    assert_eq!(
        kept.cavity,
        faces..faces + 12,
        "the cavity's 12 faces after the outside"
    );
    assert_eq!(kept.mesh.faces[..faces], union.faces[..]);
}
