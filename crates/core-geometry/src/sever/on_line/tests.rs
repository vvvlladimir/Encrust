use std::ops::ControlFlow;

use crate::fixtures::{knee, on_knee};
use crate::{
    Adjacency, Mat4, Scalar, SurfacePoint, Vec2, diagnose, revolve, signed_volume, surface_path,
    turns,
};

use super::super::severed;
use super::*;

const RADIUS_MM: Scalar = 3.0;

/// A bar of radius 3 mm and 30 mm along Z, in rings 0.5 mm apart and 48 flats round.
fn bar() -> Mesh {
    let rings: Vec<(Scalar, Scalar)> = (0..=60)
        .map(|step| (step as Scalar / 2.0, RADIUS_MM))
        .collect();
    let round: Vec<Vec2> = turns(48).collect();
    revolve(Vec3::ZERO, Vec3::Z, &rings, &round)
}

/// A loop round the bar at 15 mm, rising and falling `wave_mm` twice round, as one round a bent
/// knee does, walked over the surface from each of 32 points to the next.
fn saddle(mesh: &Mesh, wave_mm: Scalar) -> Vec<Vec3> {
    let bvh = Bvh::build(mesh);
    let adjacency = Adjacency::of(mesh);
    let on: Vec<SurfacePoint> = (0..32)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 32.0;
            let at = Vec3::new(
                turn.cos() * 4.0,
                turn.sin() * 4.0,
                15.0 + wave_mm * (2.0 * turn).sin(),
            );
            let closest = bvh.closest(at).expect("a bar has faces");
            SurfacePoint {
                face: closest.face,
                point: closest.point,
            }
        })
        .collect();
    let mut walked = Vec::new();
    for (at, from) in on.iter().enumerate() {
        let to = on[(at + 1) % on.len()];
        let mut watch = |_: Scalar| ControlFlow::Continue(());
        let path = surface_path(mesh, &adjacency, Mat4::IDENTITY, *from, to, &mut watch)
            .expect("the bar is one surface");
        walked.extend(&path.points[..path.points.len() - 1]);
    }
    walked
}

/// The loop `line` makes, seen along its normal.
fn ring_of(line: &[Vec3], mesh: &Mesh) -> LoopRing {
    let bounds = mesh.aabb().expect("a bar has a box");
    LoopRing::of(line, &bounds).expect("a loop round a bar has a ring")
}

/// How far `point` is from the closed line through `line`, mm.
fn off_line(point: Vec3, line: &[Vec3]) -> Scalar {
    (0..line.len())
        .map(|at| {
            let (from, to) = (line[at], line[(at + 1) % line.len()]);
            let along = ((point - from).dot(to - from) / (to - from).length_squared().max(1e-12))
                .clamp(0.0, 1.0);
            from.lerp(to, along).distance(point)
        })
        .fold(Scalar::INFINITY, Scalar::min)
}

/// The corners of `seam` on its rim: those of edges only one of its faces has.
fn rim(seam: &Mesh) -> Vec<Vec3> {
    let mut count: FastMap<(u32, u32), u32> = FastMap::default();
    for face in &seam.faces {
        for side in 0..3 {
            let (a, b) = (face[side], face[(side + 1) % 3]);
            *count.entry((a.min(b), a.max(b))).or_default() += 1;
        }
    }
    (count.into_iter())
        .filter(|(_, faces)| *faces == 1)
        .flat_map(|((a, b), _)| [a, b])
        .map(|at| seam.vertices[at as usize])
        .collect()
}

#[test]
fn a_saddle_round_a_bar_is_cut_where_it_was_walked() {
    let mesh = bar();
    let line = saddle(&mesh, 6.0);
    let cut = severed(&mesh, &Bvh::build(&mesh), &line).expect("a loop round a bar cuts");

    let far_mm = rim(&cut.seam)
        .iter()
        .map(|at| off_line(*at, &line))
        .fold(0.0, Scalar::max);
    assert!(
        far_mm < 1e-3,
        "the cut's rim on the line walked, 0 mm off; got {far_mm}"
    );
    for (side, piece) in [("part", &cut.part), ("rest", &cut.rest)] {
        let report = diagnose(piece);
        assert!(report.is_closed(), "the {side} is closed: {report:?}");
        assert!(signed_volume(piece) > 0.0, "the {side} is wound outward");
    }
    let whole = std::f32::consts::PI * RADIUS_MM * RADIUS_MM * 30.0;
    let shared = signed_volume(&cut.part) + signed_volume(&cut.rest);
    assert!(
        (shared - whole).abs() < 0.02 * whole,
        "the bar's {whole} mm³ shared; got {shared}"
    );
}

#[test]
fn a_line_split_puts_every_face_on_one_side_of_it() {
    let mesh = bar();
    let line = saddle(&mesh, 6.0);
    let split = split_along(&mesh, &Bvh::build(&mesh), (&line, &ring_of(&line, &mesh)))
        .expect("the line parts the bar");
    let over = split.over.iter().filter(|over| **over).count();
    assert!(over > 0 && over < split.over.len(), "both sides have faces");
    for segment in &split.segments {
        assert!(split.over[segment.over as usize] && !split.over[segment.under as usize]);
    }
}

#[test]
fn a_line_off_the_surface_splits_nothing() {
    let mesh = bar();
    let mut line = saddle(&mesh, 2.0);
    line[3] += Vec3::X * 5.0;
    assert!(split_along(&mesh, &Bvh::build(&mesh), (&line, &ring_of(&line, &mesh))).is_none());
}

#[test]
fn a_hollow_bar_or_an_open_one_is_not_split_along_the_line() {
    let mesh = bar();
    let line = saddle(&mesh, 2.0);
    let ring = ring_of(&line, &mesh);
    let mut hollow = mesh.clone();
    let mut inside = revolve(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::Z,
        &[(0.0, 1.5), (20.0, 1.5)],
        &turns(16).collect::<Vec<_>>(),
    );
    inside.faces.iter_mut().for_each(|face| face.swap(1, 2));
    hollow.append(&inside);
    assert!(
        split_along(&hollow, &Bvh::build(&hollow), (&line, &ring)).is_none(),
        "its inside crosses the loop"
    );

    let mut open = mesh;
    open.faces.pop();
    assert!(
        split_along(&open, &Bvh::build(&open), (&line, &ring)).is_none(),
        "it has a hole"
    );
}

/// The bar's corners round it at `z_mm`, in turn.
fn ring_corners(mesh: &Mesh, z_mm: Scalar) -> Vec<u32> {
    let mut corners: Vec<u32> = (0..mesh.vertices.len() as u32)
        .filter(|at| {
            let point = mesh.vertices[*at as usize];
            (point.z - z_mm).abs() < 1e-4 && point.truncate().length() > 1.0
        })
        .collect();
    let turn = |at: &u32| {
        mesh.vertices[*at as usize]
            .y
            .atan2(mesh.vertices[*at as usize].x)
    };
    corners.sort_by(|a, b| turn(a).total_cmp(&turn(b)));
    corners
}

#[test]
fn a_line_round_a_faces_corner_along_its_edges_cuts_sound_sides_through_its_corners() {
    let mesh = bar();
    let ring = ring_corners(&mesh, 15.0);
    let (from, up) = (ring[0], ring_corners(&mesh, 15.5)[0]);
    let notch = (mesh.faces.iter())
        .find(|face| face.contains(&from) && face.contains(&up))
        .and_then(|face| {
            face.iter()
                .find(|at| **at != from && **at != up && ring.contains(at))
        })
        .copied()
        .expect("a face has a side up and a corner on the ring");
    // Up a side from the ring and down the face's slant, round the face's corner.
    let mut corners = ring.clone();
    if notch == ring[1] {
        corners.insert(1, up);
    } else {
        corners.push(up);
    }
    let line: Vec<Vec3> = corners
        .iter()
        .map(|at| mesh.vertices[*at as usize])
        .collect();

    let cut = severed(&mesh, &Bvh::build(&mesh), &line).expect("a loop round a bar cuts");
    for (side, piece) in [("part", &cut.part), ("rest", &cut.rest)] {
        let report = diagnose(piece);
        assert!(report.is_sound(), "the {side} is sound: {report:?}");
    }
    let rim = rim(&cut.seam);
    for corner in ring {
        let at = mesh.vertices[corner as usize];
        let off_mm = (rim.iter())
            .map(|point| point.distance(at))
            .fold(Scalar::INFINITY, Scalar::min);
        assert!(
            off_mm < 1e-5,
            "the cut through each corner of the ring, 0 mm off; got {off_mm}"
        );
    }
}

/// A loop round the [`knee`] where its bend starts, swinging `swing_mm` along it each way round
/// the bar, walked over the surface from each of 48 points to the next.
fn round_the_knee(mesh: &Mesh, swing_mm: Scalar) -> Vec<Vec3> {
    let bvh = Bvh::build(mesh);
    let adjacency = Adjacency::of(mesh);
    let on: Vec<SurfacePoint> = (0..48)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 48.0;
            let (across, up) = (3.2 * turn.cos(), 3.2 * turn.sin());
            let at = on_knee(
                3.0 + swing_mm * turn.sin(),
                across.clamp(-3.0, 3.0),
                up.clamp(-3.0, 3.0),
            );
            let closest = bvh.closest(at).expect("a knee has faces");
            SurfacePoint {
                face: closest.face,
                point: closest.point,
            }
        })
        .collect();
    let mut walked = Vec::new();
    for (at, from) in on.iter().enumerate() {
        let to = on[(at + 1) % on.len()];
        let mut watch = |_: Scalar| ControlFlow::Continue(());
        let path = surface_path(mesh, &adjacency, Mat4::IDENTITY, *from, to, &mut watch)
            .expect("the knee is one surface");
        walked.extend(&path.points[..path.points.len() - 1]);
    }
    walked
}

#[test]
fn a_cap_round_a_bent_knee_keeps_inside_it_and_its_rim_on_the_line() {
    let mesh = knee();
    let line = round_the_knee(&mesh, 6.0);
    let cut = severed(&mesh, &Bvh::build(&mesh), &line).expect("a loop round a knee cuts");

    assert!(
        cut.proud_mm <= super::super::CLEAN_MM,
        "the cap passes through the knee by {} mm",
        cut.proud_mm
    );
    let far_mm = (rim(&cut.seam).iter())
        .map(|at| off_line(*at, &line))
        .fold(0.0, Scalar::max);
    assert!(far_mm < 1e-3, "the rim on the line, 0 mm off; got {far_mm}");
    let whole = signed_volume(&mesh);
    let shared = signed_volume(&cut.part) + signed_volume(&cut.rest);
    assert!(
        (shared - whole).abs() < 0.01 * whole,
        "the knee's {whole} mm³ shared once; got {shared}"
    );
}
