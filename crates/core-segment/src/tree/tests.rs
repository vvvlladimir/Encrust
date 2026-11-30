use core_geometry::{Mesh, Vec3, cuboid};

use crate::fixtures::{dumbbell, star};
use crate::{SegmentError, cut_loops, merge_tree};

use super::Segments;

fn parts_of(mesh: &Mesh, precision: f32) -> Segments {
    merge_tree(mesh)
        .expect("a closed body has faces")
        .parts(precision)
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
fn a_mesh_with_no_faces_has_no_tree() {
    assert_eq!(
        merge_tree(&Mesh::default()).map(|_| ()),
        Err(SegmentError::NoFaces)
    );
}

#[test]
fn a_cube_stays_one_part_at_the_fewest() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    assert_eq!(parts_of(&cube, 0.0).count, 1);
}

#[test]
fn a_ball_stays_one_part_at_the_middle() {
    let ball = core_geometry::ball(Vec3::ZERO, 10.0, 32, 48);
    assert_eq!(parts_of(&ball, 0.5).count, 1);
}

#[test]
fn a_dumbbell_comes_apart_at_its_two_necks() {
    let body = dumbbell();
    let segments = parts_of(&body, 0.5);
    assert_eq!(segments.count, 3, "two balls and the rod");
    let mut xs: Vec<f32> = middles(&body, &segments).iter().map(|at| at.x).collect();
    xs.sort_by(f32::total_cmp);
    assert!(
        xs[0] < -15.0 && xs[2] > 15.0 && xs[1].abs() < 2.0,
        "parts centred at {xs:?}"
    );
}

#[test]
fn a_dumbbell_is_cut_round_its_rod_where_it_meets_each_ball() {
    let body = dumbbell();
    let loops = cut_loops(&body, &parts_of(&body, 0.5));
    assert_eq!(loops.len(), 2);
    // A ball meets the rod where x² + 3² = 10², x = ±9.54 from its centre: |x| = 10.46. The
    // border runs along face edges, so a point may sit a ball's face, about 1.3 mm, off it.
    for found in &loops {
        for point in &found.points {
            let off_mm = (point.x.abs() - 10.46).hypot(point.y.hypot(point.z) - 3.0);
            assert!(
                off_mm < 1.5,
                "a point {point} lies {off_mm} mm off the fold, not within a face"
            );
        }
    }
    // The rod, the smallest part, borders both balls: a ball, which borders it alone, comes off first.
    assert_eq!(loops[0].parts[1], 2, "{:?}", loops[0].parts);
}

#[test]
fn a_star_comes_apart_into_its_hub_and_four_arms() {
    let body = star();
    let segments = parts_of(&body, 0.5);
    assert_eq!(segments.count, 5);
    let middles = middles(&body, &segments);
    assert!(
        middles[0].length() < 2.0,
        "the hub is the biggest part, at {}",
        middles[0]
    );
    for arm in &middles[1..] {
        assert!(
            arm.length() > 12.0,
            "an arm lies out along its axis, not at {arm}"
        );
    }
    let loops = cut_loops(&body, &segments);
    assert_eq!(loops.len(), 4);
    assert!(
        loops.iter().all(|found| found.parts[1] == 0),
        "each arm comes off the hub"
    );
}

#[test]
fn more_precision_never_makes_fewer_parts() {
    let body = star();
    let tree = merge_tree(&body).expect("the star has faces");
    let counts: Vec<usize> = (0..=10)
        .map(|step| tree.parts(step as f32 / 10.0).count)
        .collect();
    assert!(
        counts.windows(2).all(|pair| pair[0] <= pair[1]),
        "{counts:?}"
    );
}
