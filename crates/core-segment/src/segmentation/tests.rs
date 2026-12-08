use std::ops::ControlFlow;
use std::sync::Mutex;

use core_geometry::{Mesh, Vec3, ball, cuboid};

use super::{PartCount, Segmentation, Segments};
use crate::fixtures::{dumbbell, dumbbell_roughened, star, united};
use crate::{SegmentError, UNWATCHED, cut_loops, segment};

fn parts_of(mesh: &Mesh, count: PartCount) -> Segments {
    (segment(mesh, UNWATCHED))
        .and_then(|read| read.parts(count, UNWATCHED))
        .expect("a closed body has faces")
}

fn parted(read: &Segmentation, count: PartCount) -> Segments {
    (read.parts(count, UNWATCHED)).expect("nothing gives it up")
}

/// Where each part's faces lie, by their mean centroid.
fn middles(mesh: &Mesh, segments: &Segments) -> Vec<Vec3> {
    let mut sums = vec![(Vec3::ZERO, 0.0f32); segments.count];
    for (face, part) in segments.part_of_face.iter().enumerate() {
        let [a, b, c] = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
        sums[*part as usize].0 += (a + b + c) / 3.0;
        sums[*part as usize].1 += 1.0;
    }
    sums.into_iter().map(|(sum, count)| sum / count).collect()
}

#[test]
fn a_mesh_with_no_faces_cannot_be_painted() {
    assert_eq!(
        segment(&Mesh::default(), UNWATCHED).map(|_| ()),
        Err(SegmentError::NoFaces)
    );
}

#[test]
fn a_cube_stays_one_part_at_every_step() {
    let cube =
        segment(&cuboid(Vec3::ZERO, Vec3::splat(20.0)), UNWATCHED).expect("a cube has faces");
    assert_eq!(cube.totals(), [1, 1, 1]);
    assert!((PartCount::ALL.iter()).all(|count| parted(&cube, *count).count == 1));
}

/// Where the rod of radius 3 mm leaves a ball of radius 10 mm: `x² + 3² = 10²`.
const FOLD_X_MM: f32 = 10.46;

#[test]
fn a_dumbbell_loses_a_ball_at_its_fold_at_the_fewest_however_its_faces_lie() {
    for seed in [10, 13, 16, 19] {
        let body = dumbbell_roughened(seed);
        let segments = parts_of(&body, PartCount::Fewest);
        assert_eq!(
            segments.count, 2,
            "a ball and the rest, roughened by {seed}"
        );
        let ball_x = middles(&body, &segments)[1].x;
        assert!(
            (ball_x.abs() - 20.0).abs() < 0.5,
            "the smaller part is a ball centred at x = ±20, not {ball_x}, roughened by {seed}"
        );
    }
}

#[test]
fn a_dumbbell_is_cut_round_its_rod_where_it_leaves_a_ball() {
    let body = dumbbell();
    let loops = cut_loops(&body, &parts_of(&body, PartCount::Fewest)).expect("painted on the body");
    assert_eq!(loops.len(), 1);
    let found = &loops[0];
    assert!(found.closed, "round the rod");
    for point in &found.line {
        let off_rod_mm = (point.y.hypot(point.z) - 3.0).abs();
        let off_fold_mm = (point.x.abs() - FOLD_X_MM).abs();
        assert!(
            off_rod_mm < 0.1 && off_fold_mm < 0.5,
            "a point {point} is not round the rod at its fold, |x| = {FOLD_X_MM}"
        );
    }
    let steps = found.line.windows(2).map(|pair| pair[0].distance(pair[1]));
    let longest_mm = steps.fold(0.0, f32::max);
    assert!(
        longest_mm <= 1.01,
        "a point at every corner on the border, the rod's rings 1 mm apart; got {longest_mm}"
    );
    let round_mm = std::f32::consts::TAU * 3.0;
    assert!(
        (found.handles.len() as f32 - round_mm / 2.0).abs() <= 2.0,
        "a point to move it by every 2 mm of 18.8 mm round; got {}",
        found.handles.len()
    );
}

#[test]
fn every_part_of_every_step_comes_off_along_one_loop() {
    for body in [dumbbell(), star()] {
        let painted = segment(&body, UNWATCHED).expect("a closed body has faces");
        for count in PartCount::ALL {
            let parts = parted(&painted, count);
            let mut loops_of = vec![0; parts.count];
            for found in cut_loops(&body, &parts).expect("painted on the body") {
                loops_of[found.parts[0] as usize] += 1;
            }
            assert!(
                loops_of.iter().all(|count| *count <= 1),
                "{count:?}: {loops_of:?}"
            );
        }
    }
}

#[test]
fn each_step_counts_at_least_as_many_parts_as_the_one_before() {
    for body in [dumbbell(), star()] {
        let painted = segment(&body, UNWATCHED).expect("a closed body has faces");
        let totals = painted.totals();
        assert!(
            totals.windows(2).all(|pair| pair[0] <= pair[1]),
            "{totals:?}"
        );
    }
}

#[test]
fn a_crumb_beside_the_body_is_counted_as_the_part_it_is_painted() {
    let crumb = cuboid(Vec3::new(60.0, 0.0, 0.0), Vec3::new(60.5, 0.5, 0.5));
    let painted = segment(&united(&[dumbbell(), crumb]), UNWATCHED).expect("both have faces");
    for count in PartCount::ALL {
        let (_, parts) = painted.spectrum.parts(count, painted.patches);
        assert_eq!(
            painted.totals()[count.index()],
            parts,
            "{count:?} counts the crumb, painted a part of its own"
        );
    }
}

#[test]
fn every_face_is_painted_the_same_way_twice_biggest_part_first() {
    let body = star();
    let first = parts_of(&body, PartCount::Middle);
    assert_eq!(first.part_of_face.len(), body.faces.len());
    assert_eq!(
        parts_of(&body, PartCount::Middle),
        first,
        "the same painting twice"
    );
    let mut faces = vec![0usize; first.count];
    for part in &first.part_of_face {
        faces[*part as usize] += 1;
    }
    assert!(faces.windows(2).all(|pair| pair[0] >= pair[1]), "{faces:?}");
}

#[test]
fn a_watched_reading_and_painting_only_moves_on() {
    let told = Mutex::new(Vec::new());
    let watch = |share: f32| {
        told.lock().expect("no telling panics").push(share);
        ControlFlow::Continue(())
    };
    let read = segment(&dumbbell(), &watch).expect("a closed body has faces");
    let shares = std::mem::take(&mut *told.lock().expect("no telling panics"));
    assert!(shares.is_sorted() && shares.len() > 3, "{shares:?}");
    assert!(shares.iter().all(|share| (0.0..=1.0).contains(share)));

    read.parts(PartCount::Fewest, &watch)
        .expect("nothing gives it up");
    let shares = told.lock().expect("no telling panics");
    let most = shares.iter().copied().fold(0.0, f32::max);
    assert!((most - 1.0).abs() < 1e-6, "every band is done: {most}");
}

#[test]
fn a_reading_or_painting_given_up_stops() {
    let give_up = |_: f32| ControlFlow::Break(());
    let read = segment(&dumbbell(), &give_up).map(|_| ());
    assert_eq!(read, Err(SegmentError::GivenUp));

    let read = segment(&dumbbell(), UNWATCHED).expect("a closed body has faces");
    assert_eq!(
        read.parts(PartCount::Fewest, &give_up),
        Err(SegmentError::GivenUp)
    );
}

#[test]
fn a_painting_of_another_mesh_finds_no_loops_on_this_one() {
    let body = ball(Vec3::ZERO, 10.0, 16, 24);
    let painted = Segments::new(vec![0, 1]);
    let refused = cut_loops(&body, &painted);
    assert!(
        matches!(refused, Err(SegmentError::OtherMesh { labelled: 2, .. })),
        "{refused:?}"
    );
}

#[test]
fn a_painting_counts_its_parts_from_its_highest_number() {
    let painted = Segments::new(vec![0, 2, 1, 2]);
    assert_eq!(painted.count(), 3);
    assert_eq!(
        Segments::new(Vec::new()).count(),
        0,
        "nothing painted, no part"
    );
}
