use core_geometry::{Vec2, revolve, turns};

use super::*;

/// A round bar along X, 40 mm long and 10 mm across, a ring every half millimetre.
fn bar() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=80).map(|step| (step as f32 / 2.0, 5.0)).collect();
    let circle: Vec<Vec2> = turns(32).collect();
    revolve(Vec3::ZERO, Vec3::X, &rings, &circle)
}

fn middle(mesh: &Mesh, face: usize) -> Vec3 {
    let [a, b, c] = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
    (a + b + c) / 3.0
}

/// The line round the bar `x` along it, through the faces, a point every half degree.
fn ring(mesh: &Mesh, x: f32) -> Vec<Vec3> {
    let bvh = Bvh::build(mesh);
    (0..720)
        .filter_map(|step| {
            let (sin, cos) = (step as f32 / 720.0 * std::f32::consts::TAU).sin_cos();
            Some(bvh.closest(Vec3::new(x, cos * 5.0, sin * 5.0))?.point)
        })
        .collect()
}

fn painted(mesh: &Mesh, part: impl Fn(f32) -> u32) -> Vec<u32> {
    (0..mesh.faces.len())
        .map(|face| part(middle(mesh, face).x))
        .collect()
}

fn moved(mesh: &Mesh, (part, gone): (u32, Vec<u32>), was: f32, now: f32) -> MovedCut {
    MovedCut {
        part,
        gone,
        was: ring(mesh, was),
        line: ring(mesh, now),
        closed: true,
    }
}

fn after(mesh: &Mesh, before: &[u32], cut: &MovedCut) -> Option<Vec<u32>> {
    let read = (mesh, &Adjacency::of(mesh), &Bvh::build(mesh));
    let mut painted = before.to_vec();
    for (face, part) in recut(read, before, cut)? {
        painted[face] = part;
    }
    Some(painted)
}

fn assert_painted(mesh: &Mesh, painted: &[u32], expected: impl Fn(f32) -> Option<u32>) {
    for (face, part) in painted.iter().enumerate() {
        let x = middle(mesh, face).x;
        if let Some(expected) = expected(x) {
            assert_eq!(*part, expected, "face {face}, {x} mm along");
        }
    }
}

#[test]
fn a_cut_moved_either_way_takes_the_paint_with_it() {
    let mesh = bar();
    let before = painted(&mesh, |x| u32::from(x > 10.0));
    for now in [4.25, 16.25, 30.25] {
        let cut = moved(&mesh, (0, Vec::new()), 10.0, now);
        let painted = after(&mesh, &before, &cut).expect("the line goes round the bar");
        // Within a ring of the line a face is crossed, and may go to either side.
        assert_painted(&mesh, &painted, |x| {
            ((x - now).abs() > 0.5).then(|| u32::from(x > now))
        });
    }
}

#[test]
fn another_cut_of_the_part_and_a_part_gone_stay_as_they_were() {
    let mesh = bar();
    let parts = |x: f32| u32::from(x > 10.0) + u32::from(x > 20.0) + u32::from(x > 30.0);
    let before = painted(&mesh, parts);
    let cut = moved(&mesh, (1, vec![3]), 10.0, 6.25);
    let painted = after(&mesh, &before, &cut).expect("the line goes round the bar");
    assert_painted(&mesh, &painted, |x| match x {
        _ if (x - 6.25).abs() <= 0.5 => None,
        _ if x > 6.25 && x < 10.0 => Some(1),
        _ => Some(parts(x)),
    });
}

#[test]
fn a_line_that_parts_nothing_leaves_the_painting_alone() {
    let mesh = bar();
    let before = painted(&mesh, |x| u32::from(x > 10.0));
    let mut cut = moved(&mesh, (0, Vec::new()), 10.0, 14.25);
    cut.line.truncate(360);
    cut.closed = false;
    assert_eq!(after(&mesh, &before, &cut), None);
}

#[test]
fn an_arc_is_carried_on_to_the_part_gone() {
    let mesh = bar();
    // Part 2 runs the length of the bar, so the cut between 0 and 1 is an arc.
    let side = |face: usize| middle(&mesh, face).z < -1.0;
    let before: Vec<u32> = (0..mesh.faces.len())
        .map(|face| {
            if side(face) {
                2
            } else {
                u32::from(middle(&mesh, face).x > 10.0)
            }
        })
        .collect();
    let mut cut = moved(&mesh, (0, vec![2]), 10.0, 16.25);
    // Short of part 2 at both ends.
    cut.line.retain(|point| point.z > 1.0);
    cut.was.retain(|point| point.z > 1.0);
    cut.closed = false;
    let painted = after(&mesh, &before, &cut).expect("the arc parts what is left");
    for (face, part) in painted.iter().enumerate() {
        let at = middle(&mesh, face);
        if side(face) {
            assert_eq!(*part, 2, "part 2 is gone already: {at}");
        } else if (at.x - 16.25).abs() > 2.0 {
            assert_eq!(*part, u32::from(at.x > 16.25), "face at {at}");
        }
    }
}
