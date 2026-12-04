use std::ops::ControlFlow;
use std::sync::Mutex;

use core_geometry::{Mesh, Vec3, cuboid};

use super::{Segmentation, Segments};
use crate::fixtures::{dumbbell, star};
use crate::{SegmentError, UNWATCHED, cut_loops, segment};

fn parts_of(mesh: &Mesh, step: usize) -> Segments {
    (segment(mesh, UNWATCHED))
        .and_then(|read| read.parts(step, UNWATCHED))
        .expect("a closed body has faces")
}

fn parted(read: &Segmentation, step: usize) -> Segments {
    (read.parts(step, UNWATCHED)).expect("nothing gives it up")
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
    assert!((0..3).all(|step| parted(&cube, step).count == 1));
}

#[test]
fn a_dumbbell_comes_apart_in_mirrored_halves_at_the_fewest() {
    let body = dumbbell();
    let segments = parts_of(&body, 0);
    assert_eq!(
        segments.count, 2,
        "the spectrum's first cut splits a symmetric body in two"
    );
    let mut xs: Vec<f32> = middles(&body, &segments).iter().map(|at| at.x).collect();
    xs.sort_by(f32::total_cmp);
    assert!(
        (xs[0] + xs[1]).abs() < 1.0 && xs[1] > 15.0,
        "halves centred at {xs:?}"
    );
}

#[test]
fn a_dumbbell_is_cut_round_its_rod_between_the_balls() {
    let body = dumbbell();
    let loops = cut_loops(&body, &parts_of(&body, 0));
    assert_eq!(loops.len(), 1);
    // The rod has radius 3 mm; it leaves the balls at |x| = 10.46, where x² + 3² = 10².
    let found = &loops[0];
    assert!(found.closed, "round the rod");
    for point in &found.line {
        let off_rod_mm = (point.y.hypot(point.z) - 3.0).abs();
        assert!(
            off_rod_mm < 0.1 && point.x.abs() < 10.0,
            "a point {point} is not on the rod between the balls"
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
        for step in 0..3 {
            let parts = parted(&painted, step);
            let mut loops_of = vec![0; parts.count];
            for found in cut_loops(&body, &parts) {
                loops_of[found.parts[0] as usize] += 1;
            }
            assert!(
                loops_of.iter().all(|count| *count <= 1),
                "step {step}: {loops_of:?}"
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
fn every_face_is_painted_the_same_way_twice_biggest_part_first() {
    let body = star();
    let first = parts_of(&body, 1);
    assert_eq!(first.part_of_face.len(), body.faces.len());
    assert_eq!(parts_of(&body, 1), first, "the same painting twice");
    let mut faces = vec![0usize; first.count];
    for part in &first.part_of_face {
        faces[*part as usize] += 1;
    }
    assert!(faces.windows(2).all(|pair| pair[0] >= pair[1]), "{faces:?}");
}

#[test]
fn a_step_past_the_most_paints_as_the_most() {
    let painted = segment(&dumbbell(), UNWATCHED).expect("a closed body has faces");
    assert_eq!(parted(&painted, 7), parted(&painted, 2));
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

    read.parts(0, &watch).expect("nothing gives it up");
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
    assert_eq!(read.parts(0, &give_up), Err(SegmentError::GivenUp));
}
