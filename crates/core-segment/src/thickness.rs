//! How thick the model is under each patch: rays in a cone into the model from a few of its
//! faces, the median of how far each goes (the shape diameter function, Shapira 2008).

use core_geometry::{Bvh, Ray, Scalar, Vec3, sphere_directions};
use rayon::prelude::*;

use crate::faces::FaceGraph;
use crate::patches::Patches;

/// Faces of a patch rays are cast from at most: the cost is bounded by the patches, not the
/// mesh.
const FACES_SAMPLED: usize = 12;
/// Directions spread over the sphere, of which a quarter fall in the cone.
const DIRECTIONS: usize = 64;
/// The cone's half-angle about the face's inward normal, as its cosine: 60°.
const CONE_COS: Scalar = 0.5;

/// The thickness under each patch, mm: the median over its sampled faces, the whole model's
/// median for a patch whose rays found no far wall.
pub(crate) fn patch_thickness(graph: &FaceGraph<'_>, patches: &Patches) -> Vec<Scalar> {
    let bvh = Bvh::build(graph.mesh);
    let cone: Vec<Vec3> = (sphere_directions(DIRECTIONS).into_iter())
        .filter(|direction| direction.z >= CONE_COS)
        .collect();
    let lift_mm = graph
        .mesh
        .aabb()
        .map_or(1e-4, |bounds| 1e-5 * (bounds.maxs - bounds.mins).length());
    let sampled = sampled_faces(patches);
    let found: Vec<Option<Scalar>> = sampled
        .par_iter()
        .map(|faces| {
            let mut through: Vec<Scalar> = (faces.iter())
                .filter_map(|&face| across(graph, &bvh, &cone, face, lift_mm))
                .collect();
            median(&mut through)
        })
        .collect();
    let mut known: Vec<Scalar> = found.iter().flatten().copied().collect();
    let fallback = median(&mut known).unwrap_or(0.0);
    found.into_iter().map(|t| t.unwrap_or(fallback)).collect()
}

/// Up to `FACES_SAMPLED` faces of each patch, spread through its faces in order.
fn sampled_faces(patches: &Patches) -> Vec<Vec<usize>> {
    let mut members: Vec<Vec<usize>> = vec![Vec::new(); patches.count];
    for (face, patch) in patches.of_face.iter().enumerate() {
        members[*patch as usize].push(face);
    }
    members
        .into_iter()
        .map(|faces| {
            let stride = faces.len().div_ceil(FACES_SAMPLED).max(1);
            faces.into_iter().step_by(stride).collect()
        })
        .collect()
}

/// The median length of the rays from `face` into the model that meet its far wall from
/// inside; `None` where none does.
fn across(
    graph: &FaceGraph<'_>,
    bvh: &Bvh,
    cone: &[Vec3],
    face: usize,
    lift_mm: Scalar,
) -> Option<Scalar> {
    let inward = -graph.normals[face];
    if inward == Vec3::ZERO {
        return None;
    }
    let turn = core_geometry::Quat::from_rotation_arc(Vec3::Z, inward);
    let origin = graph.centroids[face] + inward * lift_mm;
    let mut lengths: Vec<Scalar> = cone
        .iter()
        .filter_map(|direction| {
            let direction = turn * *direction;
            let hit = bvh.raycast(&Ray::new(origin, direction))?;
            // A wall met from outside is no far wall: the ray left through a gap.
            (graph.normals[hit.face].dot(direction) > 0.0).then_some(hit.t)
        })
        .collect();
    median(&mut lengths)
}

fn median(values: &mut [Scalar]) -> Option<Scalar> {
    if values.is_empty() {
        return None;
    }
    let middle = values.len() / 2;
    let (_, value, _) = values.select_nth_unstable_by(middle, Scalar::total_cmp);
    Some(*value)
}
