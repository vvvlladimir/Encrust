use core_geometry::{
    Mesh, Quat, Scalar, Triangle, Vec3, cuboid, point_triangle, solid_angle, sphere_directions,
};
use rayon::prelude::*;

use crate::drain::inward;

/// How many directions a loop's cap may be drawn together toward.
const POLES: usize = 32;

/// The widest step a cap takes round its sphere, radians: its flats then sag under 2 %.
const STEP: Scalar = 0.3;

/// The cap's first sphere against the furthest point of the patch; each loop's is a little
/// wider than the one before, so no two caps share a point.
const FIRST_SPHERE: Scalar = 2.0;
const SPHERES_SPREAD: Scalar = 0.5;

/// How far from whole a winding number may come and still be one, f32 faces summed.
const WHOLE_WITHIN: f64 = 0.05;

/// What is kept clear of a cap: a ball about `centre`, and the sphere the patch lies in.
#[derive(Debug, Clone, Copy)]
pub(super) struct Reach {
    pub centre: Vec3,
    /// The ball round the box the cutter lies in, mm.
    pub clear_mm: Scalar,
    /// How far from `centre` the patch goes, mm.
    pub patch_mm: Scalar,
}

impl Reach {
    /// Whether `point` is one a cap added rather than one of the patch or its cutter.
    pub(super) fn is_cap(&self, point: Vec3) -> bool {
        point.distance(self.centre) > self.patch_mm * (1.0 + FIRST_SPHERE) / 2.0
    }
}

/// `patch` closed over each of its rim's `loops`, away from the ball round the cutter; `None`
/// where a cap would pass through it. See `docs/design/csg.md`.
pub(super) fn capped(patch: &Mesh, loops: &[Vec<u32>], reach: Reach) -> Option<Mesh> {
    let mut closed = patch.clone();
    for (at, rim) in loops.iter().enumerate() {
        let wider = 1.0 + SPHERES_SPREAD * at as Scalar / loops.len() as Scalar;
        let radius = reach.patch_mm * FIRST_SPHERE * wider;
        let sphere = (reach.centre, radius);
        let first = closed.faces.len();
        cap(&mut closed, rim, sphere);
        // The first ring's faces run straight out from the rim, which the box already misses.
        let clear = closed.faces[first + 2 * rim.len()..].iter().all(|face| {
            let [a, b, c] = face.map(|corner| closed.vertices[corner as usize]);
            let nearest = point_triangle(reach.centre, &Triangle::new(a, b, c));
            nearest.distance(reach.centre) > reach.clear_mm
        });
        if !clear {
            return None;
        }
    }
    Some(closed)
}

/// Closes the loop `rim` of `mesh`: straight out from the sphere's centre onto it, then round
/// it to the pole the loop stands furthest from the far side of.
fn cap(mesh: &mut Mesh, rim: &[u32], (centre, radius): (Vec3, Scalar)) {
    let out: Vec<Vec3> = rim
        .iter()
        .map(|at| (mesh.vertices[*at as usize] - centre).normalize_or(Vec3::Z))
        .collect();
    let (pole, widest) = pole_of(&out);
    let turns: Vec<Quat> = out
        .iter()
        .map(|from| Quat::from_rotation_arc(*from, pole))
        .collect();
    let steps = (widest / STEP).ceil().max(1.0) as usize;
    let mut ring = rim.to_vec();
    for step in 0..steps {
        let share = step as Scalar / steps as Scalar;
        let first = mesh.vertices.len() as u32;
        mesh.vertices
            .extend(out.iter().zip(&turns).map(|(from, turn)| {
                centre + radius * (Quat::IDENTITY.slerp(*turn, share) * *from).normalize()
            }));
        let next: Vec<u32> = (first..first + rim.len() as u32).collect();
        for at in 0..rim.len() {
            let after = (at + 1) % rim.len();
            mesh.faces.push([ring[after], ring[at], next[at]]);
            mesh.faces.push([ring[after], next[at], next[after]]);
        }
        ring = next;
    }
    let top = mesh.vertices.len() as u32;
    mesh.vertices.push(centre + radius * pole);
    for at in 0..rim.len() {
        mesh.faces.push([ring[(at + 1) % rim.len()], ring[at], top]);
    }
}

/// The direction the furthest of `out` is nearest to, and that widest angle.
fn pole_of(out: &[Vec3]) -> (Vec3, Scalar) {
    let widest = |pole: Vec3| {
        out.iter()
            .map(|from| from.dot(pole))
            .fold(1.0, Scalar::min)
            .clamp(-1.0, 1.0)
            .acos()
    };
    sphere_directions(POLES)
        .into_iter()
        .map(|pole| (pole, widest(pole)))
        .min_by(|one, other| one.1.total_cmp(&other.1))
        .unwrap_or((Vec3::Z, 0.0))
}

/// The solid angle the faces of `mesh` subtend at `point`, summed, steradians.
pub(super) fn angle_at<'a>(
    mesh: &Mesh,
    faces: impl ParallelIterator<Item = &'a [u32; 3]>,
    point: Vec3,
) -> f64 {
    let corner = |at: u32| mesh.vertices[at as usize];
    faces
        .map(|[a, b, c]| {
            let face = Triangle::new(corner(*a), corner(*b), corner(*c));
            f64::from(solid_angle(point, &face))
        })
        .sum()
}

/// `closed` given what it lacks of the model's winding round its centre, the solid angle
/// `missing` there, as boxes about all of it; `None` where that is no whole number.
pub(super) fn wound_as(mut closed: Mesh, missing: f64, reach: Reach) -> Option<Mesh> {
    let turns = missing / (4.0 * std::f64::consts::PI);
    // A corner that is no number makes the sum none either, which no comparison may let by.
    if !turns.is_finite() || (turns - turns.round()).abs() > WHOLE_WITHIN {
        return None;
    }
    let outmost = reach.patch_mm * FIRST_SPHERE * (1.0 + SPHERES_SPREAD);
    for around in 0..turns.round().abs() as u32 {
        let half = Vec3::splat(outmost * (1.5 + 0.1 * around as Scalar));
        let about = cuboid(reach.centre - half, reach.centre + half);
        closed.append(&if turns < 0.0 { inward(&about) } else { about });
    }
    Some(closed)
}
