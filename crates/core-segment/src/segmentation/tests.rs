use core_geometry::{Mesh, Vec3, cuboid};

use super::Segments;
use crate::fixtures::{dumbbell, star};
use crate::{SegmentError, cut_loops, segment};

fn parts_of(mesh: &Mesh, step: usize) -> Segments {
    segment(mesh).expect("a closed body has faces").parts(step)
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
    assert_eq!(segment(&Mesh::default()).map(|_| ()), Err(SegmentError::NoFaces));
}

#[test]
fn a_cube_stays_one_part_at_every_step() {
    let cube = segment(&cuboid(Vec3::ZERO, Vec3::splat(20.0))).expect("a cube has faces");
    assert_eq!(cube.totals(), [1, 1, 1]);
    assert!((0..3).all(|step| cube.parts(step).count == 1));
}

#[test]
fn a_dumbbell_comes_apart_in_mirrored_halves_at_the_fewest() {
    let body = dumbbell();
    let segments = parts_of(&body, 0);
    assert_eq!(segments.count, 2, "the spectrum's first cut splits a symmetric body in two");
    let mut xs: Vec<f32> = middles(&body, &segments).iter().map(|at| at.x).collect();
    xs.sort_by(f32::total_cmp);
    assert!((xs[0] + xs[1]).abs() < 1.0 && xs[1] > 15.0, "halves centred at {xs:?}");
}

#[test]
fn a_dumbbell_is_cut_round_its_rod_between_the_balls() {
    let body = dumbbell();
    let loops = cut_loops(&body, &parts_of(&body, 0));
    assert_eq!(loops.len(), 1);
    // The rod has radius 3 mm; it leaves the balls at |x| = 10.46, where x² + 3² = 10².
    for point in &loops[0].points {
        let off_rod_mm = (point.y.hypot(point.z) - 3.0).abs();
        assert!(off_rod_mm < 0.1 && point.x.abs() < 10.0, "a point {point} is not on the rod between the balls");
    }
}

#[test]
fn each_step_makes_at_least_as_many_parts_as_the_one_before() {
    for body in [dumbbell(), star()] {
        let painted = segment(&body).expect("a closed body has faces");
        let counts: Vec<usize> = (0..3).map(|step| painted.parts(step).count).collect();
        assert!(counts.windows(2).all(|pair| pair[0] <= pair[1]), "{counts:?}");
        let totals = painted.totals();
        assert!(totals.windows(2).all(|pair| pair[0] <= pair[1]), "{totals:?}");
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
    let painted = segment(&dumbbell()).expect("a closed body has faces");
    assert_eq!(painted.parts(7), painted.parts(2));
}
