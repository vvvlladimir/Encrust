use std::ops::Range;

use core_csg::Solid;
use core_geometry::{Aabb, FastMap, Mesh, Vec3, point_key};
use rayon::prelude::*;

use super::cap::{Reach, angle_at, capped, wound_as};
use super::chain::{clean_rim, rim_hash};
use super::{Unmatched, cavity_last};
use crate::boolean::{Whole, solid_of};

/// Bodies whose boxes meet, cuts or boxes to crop by, and the faces of the model in order that reach their box.
#[derive(Debug)]
pub(super) struct Site {
    pub bounds: Aabb,
    pub bodies: Mesh,
    pub near: Vec<u32>,
}

/// What a site left of the faces near it: in the model's order, its own, its cavity's, its
/// infill's. A corner past the model's vertices is one of `added`, counted on from them.
#[derive(Debug)]
pub(super) struct Cut {
    /// The faces of the model these stand in for, in order.
    pub instead_of: Vec<u32>,
    pub parts: [Vec<[u32; 3]>; 3],
    pub added: Vec<Vec3>,
}

/// The faces near a site closed on their own, winding round all in its box as the model does.
struct Closed {
    near: Vec<u32>,
    /// Each point of the rim and the model's vertex there.
    seam: FastMap<[u32; 3], u32>,
    patch: Mesh,
    reach: Reach,
    solid: Solid,
}

impl Site {
    fn closed(&self, mesh: &Mesh) -> Result<Closed, Whole> {
        let (near, loops) = clean_rim(mesh, self.near.clone()).ok_or(Whole::Seam)?;
        let seam = seam_of(mesh, &loops).ok_or(Whole::Seam)?;
        let (patch, own) = patch_of(mesh, &near);
        let reach = reach_of(&self.bounds, &patch);
        let closed = closed_as_in(mesh, &patch, &renumbered(&loops, &own), reach)?;
        let solid = Solid::new(&closed)?;
        Ok(Closed {
            near,
            seam,
            patch,
            reach,
            solid,
        })
    }

    /// What of `mesh`, a closed one, lies in the site's bodies.
    pub(super) fn held(&self, mesh: &Mesh) -> Result<Solid, Whole> {
        let bodies = solid_of(&self.bodies)?;
        Ok(self.closed(mesh)?.solid.intersection(&bodies)?)
    }

    /// The site's bodies taken out of the faces near it, closed on their own for the engine;
    /// `cavity` as `Drilled::cavity` names it for `mesh`, a closed one.
    pub(super) fn cut(&self, mesh: &Mesh, cavity: Option<&Range<usize>>) -> Result<Cut, Whole> {
        let Closed {
            near,
            seam,
            patch,
            reach,
            solid,
        } = self.closed(mesh)?;
        let mut left = solid.difference(&solid_of(&self.bodies)?)?.mesh();
        let added_by_cap: Vec<bool> = left.vertices.iter().map(|at| reach.is_cap(*at)).collect();
        left.faces
            .retain(|face| !face.iter().any(|corner| added_by_cap[*corner as usize]));

        let (left, parts) = laid_out(left, &patch, &near, cavity);
        let (faces, added) = joined_on(mesh, &left, &seam);
        let rim = near.par_iter().map(|face| &mesh.faces[*face as usize]);
        if rim_hash(faces.par_iter()) != rim_hash(rim) {
            return Err(Whole::Seam);
        }
        Ok(Cut {
            instead_of: near,
            parts: parts.map(|part| faces[part].to_vec()),
            added,
        })
    }
}

/// The faces `near` of `mesh` as a mesh of their own, and which vertex of `mesh` each of its
/// is, in order.
fn patch_of(mesh: &Mesh, near: &[u32]) -> (Mesh, Vec<u32>) {
    let faces = || near.iter().map(|face| mesh.faces[*face as usize]);
    let mut own: Vec<u32> = faces().flatten().collect();
    own.par_sort_unstable();
    own.dedup();
    let at = |corner: u32| own.partition_point(|of| *of < corner) as u32;
    let faces = faces().map(|face| face.map(at)).collect();
    let vertices = own.iter().map(|of| mesh.vertices[*of as usize]).collect();
    (Mesh::new(vertices, faces), own)
}

fn renumbered(loops: &[Vec<u32>], own: &[u32]) -> Vec<Vec<u32>> {
    let at = |corner: &u32| own.partition_point(|of| of < corner) as u32;
    (loops.iter())
        .map(|rim| rim.iter().map(at).collect())
        .collect()
}

fn reach_of(bounds: &Aabb, patch: &Mesh) -> Reach {
    let centre = bounds.center();
    let clear_mm = bounds.half_extents().length();
    let patch_mm = (patch.vertices.iter())
        .map(|vertex| vertex.distance(centre))
        .fold(clear_mm, f32::max);
    Reach {
        centre,
        clear_mm,
        patch_mm,
    }
}

/// `patch` closed over its rim's `loops` so that it winds round everything in the cutter's
/// box as `mesh` does.
fn closed_as_in(
    mesh: &Mesh,
    patch: &Mesh,
    loops: &[Vec<u32>],
    reach: Reach,
) -> Result<Mesh, Whole> {
    let closed = capped(patch, loops, reach).ok_or(Whole::Seam)?;
    let missing = angle_at(mesh, mesh.faces.par_iter(), reach.centre)
        - angle_at(&closed, closed.faces.par_iter(), reach.centre);
    wound_as(closed, missing, reach).ok_or(Whole::Seam)
}

/// `left` with its faces in the model's order, and where its own, the cavity's and the
/// infill's lie: the cavity is looked for among the faces `near` alone.
fn laid_out(
    left: Mesh,
    patch: &Mesh,
    near: &[u32],
    cavity: Option<&Range<usize>>,
) -> (Mesh, [Range<usize>; 3]) {
    let count = left.faces.len();
    let Some(cavity) = cavity.filter(|_| !patch.faces.is_empty()) else {
        return (left, [0..count, count..count, count..count]);
    };
    let before = |face: usize| near.partition_point(|at| (*at as usize) < face);
    let within = before(cavity.start)..before(cavity.end);
    let (left, inner) = cavity_last(left, patch, (within, Unmatched::Own));
    let parts = [0..inner.start, inner.clone(), inner.end..count];
    (left, parts)
}

/// Each point of `loops` and the vertex of `mesh` there; `None` where two of them share one.
fn seam_of(mesh: &Mesh, loops: &[Vec<u32>]) -> Option<FastMap<[u32; 3], u32>> {
    let mut seam = FastMap::default();
    (loops.iter().flatten())
        .all(|corner| {
            let at = point_key(mesh.vertices[*corner as usize]);
            seam.insert(at, *corner).is_none()
        })
        .then_some(seam)
}

/// The faces of `left` with each corner on the `seam` named as `mesh` names it, and the rest
/// of the corners, numbered on from its.
fn joined_on(
    mesh: &Mesh,
    left: &Mesh,
    seam: &FastMap<[u32; 3], u32>,
) -> (Vec<[u32; 3]>, Vec<Vec3>) {
    let mut named = vec![u32::MAX; left.vertices.len()];
    let mut added = Vec::new();
    let mut name = |corner: u32| {
        let name = &mut named[corner as usize];
        if *name == u32::MAX {
            let point = left.vertices[corner as usize];
            *name = seam.get(&point_key(point)).copied().unwrap_or_else(|| {
                added.push(point);
                (mesh.vertices.len() + added.len() - 1) as u32
            });
        }
        *name
    };
    let faces = left.faces.iter().map(|face| face.map(&mut name)).collect();
    (faces, added)
}
