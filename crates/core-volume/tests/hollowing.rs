//! A solid becomes a shell. What has to hold is that the shell encloses the wall the
//! thickness asked for, that the cavity never reaches outside the model, and that what
//! fills it takes its own volume back.
#![expect(
    clippy::expect_used,
    reason = "a shared check fails loudly on a body that will not hollow"
)]

use core_geometry::{
    Bvh, Mat3, Mesh, Quat, Scalar, Transform, Vec3, ball, cuboid, diagnose, signed_volume, split,
};
use core_volume::{
    Blocker, CUT_WEIGHT, Cancel, Channel, DrainHole, FieldSettings, HoleKind, HoleSize, HollowMode,
    HollowSettings, Hollowed, InfillPattern, InfillSettings, Progress, SignMode, Step, VolumeError,
    build, carve, cavity_field, drill, extract, hole_at, hollow, hollow_at_scale, pierce,
    plate_down, sleeves,
};

const PI: Scalar = std::f32::consts::PI;

/// A cube of `size`, standing at `base` on Z and nudged off the lattice: a face landing
/// exactly on a plane of lattice points is a separate question from this one.
fn cube(size: Scalar, base: Scalar) -> Mesh {
    {
        let nudge = Vec3::new(0.017, 0.023, base);
        core_geometry::cuboid(nudge, nudge + Vec3::splat(size))
    }
}

/// Two shells with the same faces, cavity and saving. The exact cut may split one flat
/// polygon along other diagonals from one run to the next, so the faces are counted
/// rather than compared one by one.
fn assert_same_shell(left: &Hollowed, right: &Hollowed, why: &str) {
    assert_eq!(left.mesh.faces.len(), right.mesh.faces.len(), "{why}");
    assert_eq!(left.cavity, right.cavity, "{why}");
    assert_eq!(
        (left.voxel_mm, left.coarsened),
        (right.voxel_mm, right.coarsened),
        "{why}"
    );
    assert!(
        (left.cavity_mm3 - right.cavity_mm3).abs() <= right.cavity_mm3 * 1e-4,
        "{why}: {} mm3 against {} mm3",
        left.cavity_mm3,
        right.cavity_mm3
    );
}

fn settings(thickness_mm: Scalar, mode: HollowMode) -> HollowSettings {
    HollowSettings {
        thickness_mm,
        mode,
        precision: 0.5,
        ..HollowSettings::default()
    }
}

/// How far off the mesh the cavity of a `thickness_mm` wall was cut: half a voxel past the
/// wall, so that the wall asked for is its thinnest (ADR 0449).
fn cut_mm(thickness_mm: Scalar, hollowed: &Hollowed) -> Scalar {
    thickness_mm + hollowed.voxel_mm / 2.0
}

/// What the whole hollowed mesh encloses: the outer surface less the cavity and the
/// drains wound the other way, which is exactly what the positive winding rule will fill.
fn enclosed(mesh: &Mesh) -> Scalar {
    signed_volume(mesh)
}

#[test]
fn a_run_given_up_on_stops_inside_the_field_rather_than_after_it() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let stopped = || true;
    let error = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::when(&stopped),
    )
    .expect_err("the run was given up on before a tile was filled");

    assert_eq!(error, VolumeError::Cancelled);
}

#[test]
fn a_watched_run_ends_on_its_last_step() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let progress = Progress::default();
    hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never().reporting(&progress),
    )
    .expect("a closed ball hollows");

    assert_eq!(
        progress.read().map(|(step, _, _)| step),
        Some(Step::Shaping),
        "the shell is the last thing made"
    );
}

#[test]
fn a_hollowed_ball_is_a_wall_of_the_thickness_it_asked_for() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    let inner = 10.0 - cut_mm(2.0, &hollowed);
    let wall = 4.0 / 3.0 * PI * ((10.0 as Scalar).powi(3) - inner.powi(3));
    let measured = enclosed(&hollowed.mesh);
    assert!(
        (measured - wall).abs() / wall < 0.03,
        "4/3 pi (10^3 - {inner}^3) is {wall} mm3, got {measured}"
    );
}

/// On the coarsest lattice meshing pulls a vertex half a voxel off the surface it was cut
/// on; the cut stands far enough past the wall that what is asked for is the thinnest.
#[test]
fn the_wall_asked_for_is_the_thinnest_even_on_the_coarsest_lattice() {
    let nudge = Vec3::new(0.017, 0.023, 0.031);
    let mesh = cuboid(nudge, nudge + Vec3::new(30.0, 30.0, 7.0));
    let bvh = Bvh::build(&mesh);
    let coarse = HollowSettings {
        precision: 0.0,
        ..settings(2.0, HollowMode::Internal)
    };
    let hollowed = hollow(&mesh, &bvh, &coarse, Cancel::never()).expect("a closed slab hollows");

    let cavity = cavity_of(&hollowed);
    let thinnest = cavity
        .faces
        .iter()
        .flatten()
        .filter_map(|corner| bvh.closest(cavity.vertices[*corner as usize]))
        .map(|found| found.distance)
        .fold(Scalar::INFINITY, Scalar::min);
    assert!(
        thinnest > 0.98 * 2.0,
        "a 2 mm wall on a {} mm lattice is at least 1.96 mm everywhere, got {thinnest}",
        hollowed.voxel_mm
    );
}

#[test]
fn the_cavity_is_the_ball_the_wall_left_room_for() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    let radius = 10.0 - cut_mm(2.0, &hollowed);
    let cavity = 4.0 / 3.0 * PI * radius.powi(3);
    assert!(
        (hollowed.cavity_mm3 - cavity).abs() / cavity < 0.03,
        "4/3 pi {radius}^3 is {cavity} mm3, got {}",
        hollowed.cavity_mm3
    );
}

/// A viewport paints the space that fills with resin out of the shell's own faces rather
/// than out of a second mesh, so the range has to be exactly the cavity: wound inward, and
/// holding what the wall left room for.
#[test]
fn the_cavity_range_is_the_space_the_wall_left_room_for() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    assert_eq!(
        hollowed.cavity.start,
        mesh.faces.len(),
        "the model's own faces come first and the cavity's follow them"
    );
    let cavity = Mesh::new(
        hollowed.mesh.vertices.clone(),
        hollowed.mesh.faces[hollowed.cavity.clone()].to_vec(),
    );
    let radius = 10.0 - cut_mm(2.0, &hollowed);
    let held = 4.0 / 3.0 * PI * radius.powi(3);
    let measured = signed_volume(&cavity);
    assert!(
        (measured + held).abs() / held < 0.03,
        "the cavity is wound inward around 4/3 pi {radius}^3 = {held} mm3, got {measured}"
    );
}

#[test]
fn hollowing_leaves_the_outside_of_the_model_alone() {
    let mesh = ball(Vec3::ZERO, 10.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    assert_eq!(
        &hollowed.mesh.vertices[..mesh.vertices.len()],
        &mesh.vertices[..],
        "the model's own vertices come through untouched"
    );
    assert_eq!(&hollowed.mesh.faces[..mesh.faces.len()], &mesh.faces[..]);
}

/// A 20 mm cube with a sheet of no thickness standing out of its top through its middle, as
/// a model carries a stray film: a seam no pseudonormal can sign.
fn cube_with_a_sheet() -> Mesh {
    let mut mesh = cube(20.0, 0.031);
    let nudge = Vec3::new(0.017, 0.023, 0.031);
    mesh.append(&cuboid(
        nudge + Vec3::new(10.0, 5.0, 15.0),
        nudge + Vec3::new(10.0, 15.0, 25.0),
    ));
    mesh
}

/// The faces of `hollowed` that bound its cavity, as a mesh of their own.
fn cavity_of(hollowed: &Hollowed) -> Mesh {
    Mesh::new(
        hollowed.mesh.vertices.clone(),
        hollowed.mesh.faces[hollowed.cavity.clone()].to_vec(),
    )
}

#[test]
fn a_stray_sheet_leaves_the_cavity_one_box_inside_the_model() {
    let mesh = cube_with_a_sheet();
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(1.3, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a cube with a sheet hollows");

    let cavity = cavity_of(&hollowed);
    assert_eq!(split(&cavity).len(), 1, "one cavity, nothing outside");
    let bounds = cube(20.0, 0.031).aabb().expect("the cube has faces");
    let room = bounds.mins + Vec3::splat(1.0)..=bounds.maxs - Vec3::splat(1.0);
    assert!(
        cavity.faces.iter().flatten().all(|corner| {
            let vertex = cavity.vertices[*corner as usize];
            vertex.cmpge(*room.start()).all() && vertex.cmple(*room.end()).all()
        }),
        "every cavity vertex stands at least 1 mm inside the cube"
    );
    let side = 20.0 - 2.0 * cut_mm(1.3, &hollowed);
    let held = side.powi(3);
    assert!(
        (hollowed.cavity_mm3 - held).abs() / held < 0.01,
        "{side}^3 is {held} mm3, got {}",
        hollowed.cavity_mm3
    );
}

/// Two boxes overlapping by half, as a model built of parts is: one cavity runs through
/// both, with no wall left along the faces each buries in the other.
#[test]
fn overlapping_bodies_share_one_cavity() {
    let nudge = Vec3::new(0.017, 0.023, 0.031);
    let mut mesh = cuboid(nudge, nudge + Vec3::splat(20.0));
    mesh.append(&cuboid(
        nudge + Vec3::new(10.0, 0.0, 0.0),
        nudge + Vec3::new(30.0, 20.0, 20.0),
    ));
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("two overlapping boxes hollow");

    assert_eq!(split(&cavity_of(&hollowed)).len(), 1, "one cavity");
    let cut = cut_mm(2.0, &hollowed);
    let held = (30.0 - 2.0 * cut) * (20.0 - 2.0 * cut).powi(2);
    assert!(
        (hollowed.cavity_mm3 - held).abs() / held < 0.03,
        "the 30 by 20 by 20 mm union holds {held} mm3, got {}",
        hollowed.cavity_mm3
    );
}

/// The pseudonormal is wrong somewhere along the sheet's rim; that answer must stay in its
/// own tile rather than be handed on until it wraps a second cavity round the model.
#[test]
fn a_wrong_side_in_one_tile_is_not_carried_into_a_second_cavity() {
    let mesh = cube_with_a_sheet();
    let bvh = Bvh::build(&mesh);
    let settings = FieldSettings {
        voxel_mm: 0.087,
        band_voxels: 2.0,
        iso_mm: -1.3,
        sign: SignMode::Pseudonormal,
        ..FieldSettings::default()
    };
    let field = build(&mesh, &bvh, &settings, Cancel::never()).expect("the field builds");
    assert_eq!(split(&extract(&field, Cancel::never())).len(), 1);
}

#[test]
fn a_wall_thicker_than_the_model_hollows_nothing() {
    let mesh = ball(Vec3::ZERO, 5.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(6.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    assert!(hollowed.cavity_mm3 < Scalar::EPSILON);
    assert_eq!(hollowed.mesh.faces.len(), mesh.faces.len());
}

#[test]
fn a_blocker_keeps_the_wall_solid() {
    let mesh = ball(Vec3::ZERO, 10.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.blockers = vec![Blocker::ball(Vec3::ZERO, 9.0)];

    let hollowed = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("a closed ball hollows");
    assert!(
        hollowed.cavity_mm3 < Scalar::EPSILON,
        "a blocker wider than the cavity leaves nothing to hollow, got {}",
        hollowed.cavity_mm3
    );
}

#[test]
fn a_blocker_only_fills_in_what_it_covers() {
    let mesh = ball(Vec3::ZERO, 10.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let open = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows")
    .cavity_mm3;

    let mut asked = settings(2.0, HollowMode::Internal);
    asked.blockers = vec![Blocker::ball(Vec3::ZERO, 4.0)];
    let blocked = hollow(&mesh, &bvh, &asked, Cancel::never())
        .expect("a closed ball hollows")
        .cavity_mm3;

    let ball_of_four = 4.0 / 3.0 * PI * (4.0 as Scalar).powi(3);
    let kept = open - blocked;
    assert!(
        (kept - ball_of_four).abs() / ball_of_four < 0.05,
        "a 4 mm blocker keeps 4/3 pi 4^3 = {ball_of_four} mm3 of resin, got {kept}"
    );
}

#[test]
fn a_channel_is_kept_out_of_the_cavity_as_a_pipe() {
    let mesh = ball(Vec3::ZERO, 10.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let open = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows")
    .cavity_mm3;

    // Straight through the middle, so the sleeve is a rod the ball's own width.
    let channel = Channel {
        points: vec![Vec3::new(0.0, 0.0, -12.0), Vec3::new(0.0, 0.0, 12.0)],
        diameter_mm: 2.0,
        ..Channel::default()
    };
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.blockers = sleeves(&[channel], &[], asked.thickness_mm);
    let piped = hollow(&mesh, &bvh, &asked, Cancel::never())
        .expect("a closed ball hollows")
        .cavity_mm3;

    // A rod of radius 1 + 2 mm through a cavity of radius 8, so pi r^2 times its chord.
    let rod = PI * 9.0 * 2.0 * ((8.0 * 8.0 - 9.0) as Scalar).sqrt();
    let kept = open - piped;
    assert!(
        (kept - rod).abs() / rod < 0.1,
        "the wall around the tube keeps {rod} mm3 of resin, got {kept}"
    );
}

#[test]
fn a_walled_hole_keeps_a_wall_between_it_and_the_cavity() {
    walled_hole_wall(1.0);
}

#[test]
fn a_walled_hole_in_a_scaled_model_keeps_the_wall_the_shell_was_asked_for() {
    walled_hole_wall(2.0);
}

/// A 20 mm ball on the plate, built at `1 / scale` and scaled up, hollowed to 2 mm around a
/// 4 mm hole 6 mm down from its top: the wall round the hole is 2 mm at any scale.
fn walled_hole_wall(scale: Scalar) {
    let mesh = ball(Vec3::ZERO, 10.0 / scale, 48, 48);
    let bvh = Bvh::build(&mesh);
    let hole = DrainHole {
        kind: HoleKind::Walled,
        ..hole_at(
            &mesh,
            &bvh,
            Vec3::new(0.0, 0.0, 12.0 / scale),
            HoleSize::round(4.0 / scale, 6.0 / scale, 1.0),
        )
        .expect("the ball has faces")
    };
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.blockers = sleeves(&[], &[hole], asked.thickness_mm);
    let shape = Mat3::from_diagonal(Vec3::splat(scale));
    let shell = hollow_at_scale(&mesh, &bvh, &asked, shape, Cancel::never())
        .expect("a closed ball hollows");
    let cavity: Vec<Vec3> = shell.mesh.faces[shell.cavity.clone()]
        .iter()
        .flatten()
        .map(|&index| shell.mesh.vertices[index as usize] * scale)
        .collect();

    // The hole is a 2 mm radius tube from the top down to a flat end at z = 4; the cavity
    // stands under and around it, so only its side and that end are measured.
    let tube = |point: &Vec3| {
        let radial = (point.truncate().length() - 2.0).max(0.0);
        let below = (4.0 - point.z).max(0.0);
        radial.hypot(below)
    };
    let nearest = cavity.iter().map(tube).fold(Scalar::MAX, Scalar::min);
    // Surface nets cut the crease where the sleeve meets the cavity, so a voxel and a half.
    let voxel_mm = shell.voxel_mm * scale;
    assert!(
        nearest > 2.0 - 1.5 * voxel_mm,
        "the cavity stands the 2 mm wall off the hole at scale {scale}, got {nearest}"
    );
    assert!(
        nearest < 2.0 + 1.5 * voxel_mm,
        "and no more than the 2 mm at scale {scale}, got {nearest}"
    );
    let under_the_end = cavity
        .iter()
        .filter(|vertex| vertex.truncate().length() < 1.0)
        .map(|vertex| vertex.z)
        .fold(Scalar::MIN, Scalar::max);
    assert!(
        (under_the_end - 2.0).abs() < 1.5 * voxel_mm,
        "past the hole's flat end at z = 4 the wall is 2 mm too, so the cavity tops out at \
         z = 2, got {under_the_end} at scale {scale}"
    );
}

#[test]
fn a_rod_blocker_is_its_wall_deep_past_its_side_and_its_flat_ends() {
    let rod = Blocker::rod(Vec3::ZERO, Vec3::new(0.0, 0.0, 6.0), 2.0, 1.0);
    let cases = [
        (
            Vec3::new(0.0, 0.0, 3.0),
            3.0,
            "on the axis, 2 mm from the side",
        ),
        (
            Vec3::new(2.5, 0.0, 3.0),
            0.5,
            "half a millimetre off the side",
        ),
        (
            Vec3::new(0.0, 0.0, 6.5),
            0.5,
            "half a millimetre past the flat end",
        ),
        (Vec3::new(5.0, 0.0, 3.0), -2.0, "2 mm beyond the wall"),
    ];
    for (point, expected, what) in cases {
        let depth = rod.depth_at(point);
        assert!(
            (depth - expected).abs() < 1e-5,
            "{what}: {expected} mm in, got {depth}"
        );
    }
}

#[test]
fn infill_takes_its_own_volume_back_out_of_the_cavity() {
    let mesh = ball(Vec3::ZERO, 12.0, 64, 64);
    let bvh = Bvh::build(&mesh);
    let empty = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    for pattern in InfillPattern::ALL {
        let mut asked = settings(2.0, HollowMode::Internal);
        asked.infill = Some(InfillSettings {
            pattern,
            ..InfillSettings::default()
        });
        let filled = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("a closed ball hollows");

        assert!(
            filled.cavity_mm3 < empty.cavity_mm3,
            "{} must stand in the cavity: {} mm3 against {} mm3 empty",
            pattern.label(),
            filled.cavity_mm3,
            empty.cavity_mm3
        );
        assert!(
            enclosed(&filled.mesh) > enclosed(&empty.mesh),
            "{} must add material to the shell",
            pattern.label()
        );
    }
}

#[test]
fn a_stretched_model_keeps_the_wall_it_asked_for_on_the_plate() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let stretch = Mat3::from_diagonal(Vec3::new(2.0, 1.0, 1.0));
    let hollowed = hollow_at_scale(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        stretch,
        Cancel::never(),
    )
    .expect("a closed cube hollows");

    let cavity = (40.0 - 4.0) * (20.0 - 4.0) * (20.0 - 4.0);
    assert!(
        (hollowed.cavity_mm3 - cavity).abs() / cavity < 0.05,
        "a 40 x 20 x 20 mm box with a 2 mm wall holds {cavity} mm3, got {}",
        hollowed.cavity_mm3
    );
}

#[test]
fn a_stretched_model_is_filled_as_if_it_had_been_built_that_size() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    // Mirrored on Z, which measures nothing, so the shape is the size alone.
    let stretch = Vec3::new(1.6, 1.0, -1.0);
    let shape = Transform {
        scale: stretch,
        ..Transform::default()
    }
    .unturned();
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.infill = Some(InfillSettings::default());
    asked.blockers = vec![Blocker::ball(Vec3::new(10.0, 10.0, 10.0), 3.0)];
    let scaled = hollow_at_scale(&mesh, &bvh, &asked, shape, Cancel::never())
        .expect("a closed cube hollows");

    let size = stretch.abs();
    let placed = Mesh::new(
        mesh.vertices.iter().map(|vertex| *vertex * size).collect(),
        mesh.faces.clone(),
    );
    asked.blockers = vec![Blocker::ball(Vec3::new(16.0, 10.0, 10.0), 3.0)];
    let built = hollow(&placed, &Bvh::build(&placed), &asked, Cancel::never())
        .expect("a closed box hollows");

    assert_same_shell(
        &scaled,
        &built,
        "the cells and the blocker of the box itself",
    );
    assert!(
        scaled
            .mesh
            .vertices
            .iter()
            .zip(&built.mesh.vertices)
            .all(|(scaled, built)| (*scaled * size).abs_diff_eq(*built, 1e-3)),
        "the shell comes back in the model's own space, to be scaled onto the plate"
    );
}

#[test]
fn a_kept_field_carves_the_shell_a_whole_run_would() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let shape = Transform {
        scale: Vec3::new(1.4, 1.0, 1.0),
        ..Transform::default()
    }
    .unturned();
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.infill = Some(InfillSettings {
        pattern: InfillPattern::Grid,
        ..InfillSettings::default()
    });
    let field = cavity_field(&mesh, &bvh, &asked, shape, Cancel::never())
        .expect("a closed cube has a cavity field");

    // One field, carved under two sets of blockers, as a window keeps it while they move.
    for blockers in [
        vec![Blocker::ball(Vec3::new(10.0, 10.0, 10.0), 3.0)],
        vec![Blocker::along(
            Vec3::new(4.0, 4.0, 4.0),
            Vec3::new(16.0, 4.0, 4.0),
            2.0,
        )],
    ] {
        asked.blockers = blockers;
        let kept = carve(&mesh, &field, &asked, Cancel::never()).expect("the kept field carves");
        let whole = hollow_at_scale(&mesh, &bvh, &asked, shape, Cancel::never())
            .expect("a closed cube hollows");
        assert_eq!(kept.mesh.vertices, whole.mesh.vertices);
        assert_same_shell(
            &kept,
            &whole,
            "the field holds nothing of the blockers or the infill, so carving it again is the run",
        );
    }
}

#[test]
fn a_turned_model_stretched_along_the_plate_keeps_its_wall_on_the_plate() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let placed = Transform {
        rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_4),
        ..Transform::default()
    }
    .stretched(Vec3::new(1.0, 1.0, 2.0));
    let hollowed = hollow_at_scale(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        placed.unturned(),
        Cancel::never(),
    )
    .expect("a closed cube hollows");

    // The cube stands as a parallelepiped. Each pair of its faces closes in by the wall on
    // both sides, so the cavity is its volume times (1 - 2t/h) for each face-to-face height h.
    let edges = placed.linear() * Mat3::from_diagonal(Vec3::splat(20.0));
    let volume = edges.determinant();
    let cavity = (0..3).fold(volume, |cavity, axis| {
        let across = edges.col((axis + 1) % 3).cross(edges.col((axis + 2) % 3));
        cavity * (1.0 - 4.0 / (volume / across.length()))
    });
    assert!(
        (hollowed.cavity_mm3 - cavity).abs() / cavity < 0.05,
        "the sheared box holds {cavity} mm3 inside a 2 mm wall, got {}",
        hollowed.cavity_mm3
    );
}

#[test]
fn a_model_flattened_to_nothing_cannot_be_hollowed() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let flat = Mat3::from_diagonal(Vec3::new(1.0, 0.0, 1.0));
    assert_eq!(
        hollow_at_scale(
            &mesh,
            &bvh,
            &settings(2.0, HollowMode::Internal),
            flat,
            Cancel::never()
        )
        .unwrap_err(),
        VolumeError::BadScale(flat)
    );
}

/// A box standing on the floor of the model and up through its wall, the way a stray part
/// left inside a sculpt does. A field over it read its outside as air and cut a wall
/// around it, open where it met the model's own.
#[test]
fn a_shell_inside_the_model_gets_no_wall_of_its_own() {
    let outer = cube(20.0, 0.0);
    let inner = cube(4.0, 0.0);
    let mut mesh = outer.clone();
    let offset = mesh.vertices.len() as u32;
    mesh.vertices.extend(
        inner
            .vertices
            .iter()
            .map(|vertex| *vertex + Vec3::new(8.0, 8.0, 0.0)),
    );
    mesh.faces.extend(
        inner
            .faces
            .iter()
            .map(|face| face.map(|corner| corner + offset)),
    );
    let bvh = Bvh::build(&mesh);

    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed cube hollows");

    let cavity = (20.0 - 2.0 * cut_mm(2.0, &hollowed)).powi(3);
    assert!(
        (hollowed.cavity_mm3 - cavity).abs() / cavity < 0.03,
        "the cavity of a 20 mm cube with a 2 mm wall is {cavity} mm3, with no wall cut around \
         the box inside it; got {}",
        hollowed.cavity_mm3
    );
    assert_eq!(
        &hollowed.mesh.faces[..mesh.faces.len()],
        &mesh.faces[..],
        "the box inside is still in the model, and still prints solid"
    );
}

#[test]
fn a_mould_grows_a_wall_outside_the_model() {
    let mesh = ball(Vec3::ZERO, 8.0, 64, 64);
    let bvh = Bvh::build(&mesh);
    let hollowed = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::External),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    let outer = 8.0 + cut_mm(2.0, &hollowed);
    let wall = 4.0 / 3.0 * PI * (outer.powi(3) - (8.0 as Scalar).powi(3));
    let measured = enclosed(&hollowed.mesh);
    assert!(
        (measured - wall).abs() / wall < 0.03,
        "4/3 pi ({outer}^3 - 8^3) is {wall} mm3, got {measured}"
    );

    let bounds = hollowed.mesh.aabb().expect("the mould has vertices");
    assert!(
        bounds.maxs.x > 9.5,
        "the mould reaches past the model it was grown from, got {}",
        bounds.maxs.x
    );
}

#[test]
fn a_wall_of_no_thickness_is_refused() {
    let mesh = ball(Vec3::ZERO, 5.0, 16, 16);
    let bvh = Bvh::build(&mesh);
    assert_eq!(
        hollow(
            &mesh,
            &bvh,
            &settings(0.0, HollowMode::Internal),
            Cancel::never()
        )
        .unwrap_err(),
        VolumeError::BadThickness(0.0)
    );
}

#[test]
fn a_mesh_with_no_faces_has_nothing_to_hollow() {
    let mesh = Mesh::default();
    let bvh = Bvh::build(&mesh);
    assert_eq!(
        hollow(
            &mesh,
            &bvh,
            &settings(1.0, HollowMode::Internal),
            Cancel::never()
        )
        .unwrap_err(),
        VolumeError::EmptyMesh
    );
}

#[test]
fn an_infill_cell_of_no_size_is_refused() {
    let mesh = ball(Vec3::ZERO, 10.0, 32, 32);
    let bvh = Bvh::build(&mesh);
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.infill = Some(InfillSettings {
        cell_mm: 0.0,
        ..InfillSettings::default()
    });
    assert_eq!(
        hollow(&mesh, &bvh, &asked, Cancel::never()).unwrap_err(),
        VolumeError::BadCell(0.0)
    );
}

#[test]
fn a_budget_too_small_for_the_lattice_coarsens_the_cavity_rather_than_failing() {
    let mesh = ball(Vec3::ZERO, 20.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.precision = 1.0;
    // Four megabytes is a few thousand tiles: far less than a 20 mm ball at the finest
    // lattice asks for, and enough for a coarse one.
    asked.budget_bytes = 4 << 20;

    let hollowed = hollow(&mesh, &bvh, &asked, Cancel::never())
        .expect("a budget is met by coarsening, not by failing");
    assert!(
        hollowed.coarsened,
        "the run had to give up the lattice precision asked for"
    );
    assert!(
        hollowed.voxel_mm > asked.voxel_mm(40.0),
        "the lattice it settled on, {} mm, is no coarser than the {} mm asked for",
        hollowed.voxel_mm,
        asked.voxel_mm(40.0)
    );
    assert!(
        hollowed.cavity_mm3 > 0.0,
        "a coarsened run still hollows the model"
    );
}

#[test]
fn no_surface_is_cut_into_more_squares_than_the_ceiling() {
    for area_mm2 in [1.0e5, 4.0e6, 1.0e8, 1.0e12] {
        for precision in [0.0, 0.5, 1.0] {
            let lattice_mm = core_volume::lattice_mm(2.0, precision, area_mm2);
            let squares = area_mm2 / (lattice_mm * lattice_mm);
            assert!(
                squares <= 7.0e6 * 1.001,
                "{squares} squares at {lattice_mm} mm over {area_mm2} mm2, expected 7e6 at most"
            );
        }
    }
}

#[test]
fn a_lattice_is_bounded_by_the_surface_it_pays_for() {
    // A field's cost is the surface over the square of the spacing, so sixteen times the
    // surface asks for four times the spacing. Both are past the point where the finest
    // spacing would have won.
    let small = core_volume::lattice_mm(2.0, 1.0, 1.0e5);
    let large = core_volume::lattice_mm(2.0, 1.0, 16.0e5);
    assert!(
        (large / small - 4.0).abs() < 0.01,
        "sixteen times the surface should ask for four times the spacing, \
         got {small} mm and {large} mm"
    );
    assert!(
        core_volume::lattice_mm(2.0, 1.0, 1.0e3) < small,
        "a small surface is still cut on the fine lattice precision asks for"
    );
}

/// A spire and a block of the same height are not the same surface, and the ceiling is
/// what says so: under the old one, both asked for the same spacing.
#[test]
fn a_slender_model_is_not_capped_like_a_bulky_one_of_its_height() {
    // 150 mm tall: a 5 mm rod against a cube of the same height.
    let rod = std::f32::consts::PI * 5.0 * 150.0;
    let block = 6.0 * 150.0 * 150.0;
    assert!(
        core_volume::lattice_mm(2.0, 1.0, rod) < core_volume::lattice_mm(2.0, 1.0, block),
        "the rod has a fortieth of the block's surface and should be cut finer"
    );
}

#[test]
fn the_same_model_hollows_to_the_same_mesh_twice() {
    // Tiles come out of a hash map, so extraction has to put them in an order of its own
    // before merging them; without that the vertices of a cavity come out numbered
    // differently on every run, and a mesh with a hole in it then slices differently too.
    let mesh = ball(Vec3::ZERO, 10.0, 48, 48);
    let bvh = Bvh::build(&mesh);
    let asked = settings(2.0, HollowMode::Internal);

    let one = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("a closed ball hollows");
    let other = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("a closed ball hollows");

    assert_eq!(one.mesh.vertices, other.mesh.vertices);
    assert_eq!(one.mesh.faces, other.mesh.faces);
}

#[test]
fn a_drain_hole_takes_its_own_tube_out_of_the_shell() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let solid = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    let hole = hole_at(
        &mesh,
        &bvh,
        Vec3::new(0.0, 0.0, 12.0),
        HoleSize::round(3.0, 4.0, 1.0),
    )
    .expect("the ball has faces");
    let mut drained = solid.mesh.clone();
    append(
        &mut drained,
        &drill(&[hole], &[]).expect("a 3 mm hole drills"),
    );

    // A ball curves away under the mouth, so the tube starts on the surface and runs four
    // millimetres in. What the rule fills is only the part of it inside the wall, but what
    // is appended, and so what the signed volume counts, is the whole tube.
    let tube = PI * 1.5 * 1.5 * 4.0;
    let taken = (enclosed(&solid.mesh) - enclosed(&drained)) / CUT_WEIGHT as Scalar;
    assert!(
        (taken - tube).abs() / tube < 0.05,
        "a 3 mm by 4 mm tube is {tube} mm3, got {taken}"
    );
}

#[test]
fn a_hole_shallower_than_the_wall_is_deepened_until_it_is_through_it() {
    let mesh = ball(Vec3::ZERO, 10.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let shell = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed ball hollows");

    // Half a millimetre into a two millimetre wall: a dimple, not a drain.
    let shallow = hole_at(
        &mesh,
        &bvh,
        Vec3::new(0.0, 0.0, 12.0),
        HoleSize::round(3.0, 0.5, 1.0),
    )
    .expect("the ball has faces");
    let through = pierce(&[shallow], 2.0, shell.voxel_mm);
    let mut drained = shell.mesh.clone();
    append(
        &mut drained,
        &drill(&through, &[]).expect("a 3 mm hole drills"),
    );

    let wall = PI * 1.5 * 1.5 * 2.0;
    let taken = (enclosed(&shell.mesh) - enclosed(&drained)) / CUT_WEIGHT as Scalar;
    assert!(
        taken > wall,
        "the hole has to reach past the {wall} mm3 of wall in front of it, got {taken}"
    );
}

/// The bodies a cut is made of are appended to whatever they cut; see ADR 0075.
fn append(whole: &mut Mesh, part: &Mesh) {
    let offset = whole.vertices.len() as u32;
    whole.vertices.extend_from_slice(&part.vertices);
    whole.faces.extend(
        part.faces
            .iter()
            .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
    );
}

#[test]
fn a_lattice_cut_exactly_costs_the_cavity_none_of_its_precision() {
    let mesh = ball(Vec3::ZERO, 20.0, 96, 96);
    let bvh = Bvh::build(&mesh);
    let mut asked = settings(2.0, HollowMode::Internal);
    asked.precision = 0.5;
    // Sixteen megabytes holds the empty cavity at the lattice asked for; a lattice cut from
    // its mesh rather than its field needs nothing more.
    asked.budget_bytes = 16 << 20;
    let empty = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("the empty cavity fits");

    asked.infill = Some(InfillSettings::default());
    let filled = hollow(&mesh, &bvh, &asked, Cancel::never()).expect("the hive fits");
    assert!(!filled.coarsened, "the cavity was built as asked");
    assert_eq!(filled.voxel_mm, empty.voxel_mm);
    assert!(filled.cavity_mm3 < empty.cavity_mm3);
}

#[test]
fn an_open_floor_is_cut_out_of_the_shell_and_nothing_else_is() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let shut = hollow(
        &mesh,
        &bvh,
        &settings(2.0, HollowMode::Internal),
        Cancel::never(),
    )
    .expect("a closed cube hollows");
    let open = hollow(
        &mesh,
        &bvh,
        &HollowSettings {
            open_toward: Some(Vec3::NEG_Z),
            ..settings(2.0, HollowMode::Internal)
        },
        Cancel::never(),
    )
    .expect("a closed cube hollows open");

    let report = diagnose(&open.mesh);
    assert!(
        report.is_sound() && report.unbalanced_edges == 0,
        "the shell is one closed surface, not a cavity laid over the floor; {report:?}"
    );
    let in_the_opening = open.mesh.faces.iter().any(|face| {
        let corners = face.map(|index| open.mesh.vertices[index as usize]);
        let middle = (corners[0] + corners[1] + corners[2]) / 3.0;
        corners.iter().all(|corner| corner.z.abs() < 1e-3)
            && (5.0..15.0).contains(&middle.x)
            && (5.0..15.0).contains(&middle.y)
    });
    assert!(
        !in_the_opening,
        "no face of the floor is left under the cavity"
    );

    // A 20 mm cube less a square void from its roof's underside down through the floor,
    // within what the lattice rounds the void's edges by.
    let cut = cut_mm(2.0, &open);
    let expected = 8000.0 - (20.0 - 2.0 * cut).powi(2) * (20.0 - cut);
    let got = enclosed(&open.mesh);
    assert!(
        (got - expected).abs() < 0.03 * expected,
        "the open shell holds {expected} mm3, got {got}"
    );
    let roof = |hollowed: &Hollowed| {
        hollowed.mesh.faces[hollowed.cavity.clone()]
            .iter()
            .flatten()
            .map(|index| hollowed.mesh.vertices[*index as usize].z)
            .fold(Scalar::MIN, Scalar::max)
    };
    assert!(
        (roof(&shut) - roof(&open)).abs() < 0.5,
        "the roof stays where it was: {} against {}",
        roof(&shut),
        roof(&open)
    );
}

#[test]
fn a_lattice_in_an_open_floor_stands_on_the_floor_and_not_under_it() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let open = hollow(
        &mesh,
        &bvh,
        &HollowSettings {
            open_toward: Some(Vec3::NEG_Z),
            infill: Some(InfillSettings {
                pattern: InfillPattern::Hive,
                ..InfillSettings::default()
            }),
            ..settings(2.0, HollowMode::Internal)
        },
        Cancel::never(),
    )
    .expect("a closed cube hollows open around a hive");

    let lowest = open
        .mesh
        .vertices
        .iter()
        .map(|vertex| vertex.z)
        .fold(Scalar::MAX, Scalar::min);
    assert!(
        lowest > -1e-3,
        "nothing stands under the cube's floor at z = 0, got {lowest}"
    );
    let on_the_floor = open.mesh.faces[open.cavity.end..]
        .iter()
        .flatten()
        .any(|index| open.mesh.vertices[*index as usize].z.abs() < 1e-3);
    assert!(on_the_floor, "the hive still stands down to the floor");
}

#[test]
fn the_plate_lies_the_way_a_turned_model_stands_on_it() {
    let turned = Transform {
        rotation: Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        scale: Vec3::new(1.4, 1.0, 1.0),
        ..Transform::default()
    };
    let down = plate_down(turned);
    assert!(
        down.abs_diff_eq(Vec3::NEG_Y, 1e-5),
        "a quarter turn about X stands the model on its own -Y side, got {down}"
    );
    assert!(plate_down(Transform::default()).abs_diff_eq(Vec3::NEG_Z, 1e-6));
}

/// The cavity's rounded corners keep about 39 mm3 more than the closed form on the 0.05 mm
/// lattice; the bug it guards kept 1667 more.
#[test]
fn a_cube_at_precision_one_keeps_the_material_its_wall_leaves() {
    let mesh = cube(20.0, 0.0);
    let bvh = Bvh::build(&mesh);
    let settings = HollowSettings {
        precision: 1.0,
        ..settings(2.0, HollowMode::Internal)
    };

    let hollowed = hollow(&mesh, &bvh, &settings, Cancel::never()).expect("a cube hollows");

    let material = enclosed(&hollowed.mesh);
    let wanted = 20.0_f32.powi(3) - 16.0_f32.powi(3);
    assert!(
        (material - wanted).abs() < 50.0,
        "20 mm cube, 2 mm wall, precision 1.0: expected {wanted} mm3 within 50, got {material} (lattice {} mm, coarsened {})",
        hollowed.voxel_mm,
        hollowed.coarsened
    );
}
