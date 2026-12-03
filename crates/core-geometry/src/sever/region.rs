//! A loop cut on the faces round it alone, the rest of the model given to the side it is
//! joined to (ADR 0479).

use rayon::prelude::*;

use crate::{Aabb, Bvh, Components, FastMap, Mesh, Scalar, Vec3, Winding};

use super::halves::edges_by_lower_end;
use super::{Line, SeverError, Severed, severed_with};

/// How far the region reaches past the loop's box: of the loop's longest side, and in mm. The
/// cap's field reaches 0.43 of it and two of its cells past that.
const REACH_SHARE: Scalar = 0.6;
const REACH_MM: Scalar = 1.0;

/// A region holding more of the faces than this is no saving: the whole is cut instead.
const MOST_SHARE: usize = 2;

/// `mesh` cut along the loop `line` on the region round it; none where the region is
/// most of the mesh, or what the region's cut leaves cannot be given a side.
pub(super) fn on_region(mesh: &Mesh, line: Line<'_>) -> Option<Severed> {
    let reach = reach_of(line.points)?;
    let inside: Vec<bool> = (mesh.faces.par_iter())
        .map(|corners| meets(mesh, corners, &reach))
        .collect();
    let count = inside.iter().filter(|inside| **inside).count();
    if count == 0 || count * MOST_SHARE > mesh.faces.len() {
        return None;
    }
    let (region, faces, landed) = taken(mesh, &inside);
    let became = |corner: u32| landed.get(corner as usize).copied().unwrap_or(u32::MAX);
    let crossed: Vec<Option<[u32; 2]>> = (0..line.points.len())
        .map(|at| {
            let [a, b] = line.crossed_at(at)?.map(became);
            (a != u32::MAX && b != u32::MAX).then_some([a.min(b), a.max(b)])
        })
        .collect();
    let line = Line {
        points: line.points,
        crossed: &crossed,
    };
    let winding = Winding::build(mesh);
    let whole = Whole {
        mesh,
        inside: &inside,
        faces: &faces,
    };
    let bvh = Bvh::build(&region);
    let finish = |cut| whole.joined(cut);
    severed_with(&region, &bvh, line, Some((mesh, &winding)), &finish).ok()
}

/// The box round `points` with the region's reach past it.
fn reach_of(points: &[Vec3]) -> Option<Aabb> {
    let first = *points.first()?;
    let (low, high) = (points.iter()).fold((first, first), |(low, high), at| {
        (low.min(*at), high.max(*at))
    });
    let room = Vec3::splat(REACH_SHARE * (high - low).max_element() + REACH_MM);
    Some(Aabb::new(low - room, high + room))
}

fn meets(mesh: &Mesh, corners: &[u32; 3], reach: &Aabb) -> bool {
    let at = corners.map(|corner| mesh.vertices[corner as usize]);
    let (low, high) = (at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]));
    low.cmple(reach.maxs).all() && high.cmpge(reach.mins).all()
}

/// The faces `inside` says as a mesh of their own, sharing their points, with the face of
/// `mesh` each is and the point each of `mesh` became, `u32::MAX` for none; faces and points
/// keep their order, so ties fall as on the whole.
fn taken(mesh: &Mesh, inside: &[bool]) -> (Mesh, Vec<usize>, Vec<u32>) {
    let faces: Vec<usize> = (0..mesh.faces.len()).filter(|face| inside[*face]).collect();
    let mut landed = vec![u32::MAX; mesh.vertices.len()];
    for face in &faces {
        for corner in mesh.faces[*face] {
            landed[corner as usize] = 0;
        }
    }
    let mut region = Mesh::default();
    for (at, slot) in landed
        .iter_mut()
        .enumerate()
        .filter(|(_, slot)| **slot == 0)
    {
        *slot = region.vertices.len() as u32;
        region.vertices.push(mesh.vertices[at]);
    }
    region.faces = (faces.iter())
        .map(|face| mesh.faces[*face].map(|corner| landed[corner as usize]))
        .collect();
    (region, faces, landed)
}

/// The mesh a region was taken from, and which of its faces the region holds.
struct Whole<'a> {
    mesh: &'a Mesh,
    inside: &'a [bool],
    /// The face of `mesh` each face of the region is.
    faces: &'a [usize],
}

impl Whole<'_> {
    /// The region's `cut` carried to the whole mesh: each face outside it on the side of the
    /// region faces it is joined to. [`SeverError::Missed`] where it is joined to both sides,
    /// or to neither.
    fn joined(&self, cut: Severed) -> Result<Severed, SeverError> {
        let mut is_part = vec![false; self.faces.len()];
        for face in &cut.part_faces {
            is_part[*face] = true;
        }
        let side = self.sides(&is_part).ok_or(SeverError::Missed)?;
        let side = &side;
        let outside = |part: bool| {
            (0..self.mesh.faces.len())
                .filter(move |face| !self.inside[*face] && side[*face] == part)
        };
        let cap = cut.seam.faces.len();
        let mut part_faces: Vec<usize> = (cut.part_faces.iter().map(|face| self.faces[*face]))
            .chain(outside(true))
            .collect();
        part_faces.sort_unstable();
        let joined = Severed {
            part: self.with(cut.part, cap, outside(true)),
            rest: self.with(cut.rest, cap, outside(false)),
            part_faces,
            ..cut
        };
        // The region's halves told which is the smaller only of what the region holds.
        let turned = joined.part.surface_area() > joined.rest.surface_area();
        Ok(if turned { self.turned(joined) } else { joined })
    }

    /// `cut` the other way round: its rest the part, as [`super::halves`] gives the smaller.
    fn turned(&self, cut: Severed) -> Severed {
        let mut seam = cut.seam;
        seam.faces.iter_mut().for_each(|face| face.swap(1, 2));
        let mut was_part = vec![false; self.mesh.faces.len()];
        for face in &cut.part_faces {
            was_part[*face] = true;
        }
        Severed {
            part: cut.rest,
            rest: cut.part,
            seam,
            toward_part: -cut.toward_part,
            proud_mm: cut.proud_mm,
            part_faces: (0..was_part.len())
                .filter(|face| !was_part[*face])
                .collect(),
        }
    }

    /// Whether each face outside the region goes with the part, by what it is joined to over
    /// the faces outside; none where a group of them reaches both sides, or no region face.
    fn sides(&self, is_part: &[bool]) -> Option<Vec<bool>> {
        let (starts, ends) = edges_by_lower_end(self.mesh);
        let joins = starts.par_windows(2).flat_map_iter(|range| {
            let group = &ends[range[0] as usize..range[1] as usize];
            (group.iter().enumerate()).flat_map(move |(at, &(high, face))| {
                (group[..at].iter())
                    .filter(move |(other, by)| {
                        let apart = self.inside[face as usize] && self.inside[*by as usize];
                        *other == high && !apart
                    })
                    .map(move |(_, by)| [*by, face])
            })
        });
        let (labels, count) = Components::joined(self.mesh.faces.len(), joins).labels();
        let mut side: Vec<Option<bool>> = vec![None; count];
        for (at, face) in self.faces.iter().enumerate() {
            let held = &mut side[labels[*face] as usize];
            if held.is_some_and(|part| part != is_part[at]) {
                return None;
            }
            *held = Some(is_part[at]);
        }
        (0..self.mesh.faces.len())
            .map(|face| side[labels[face] as usize])
            .collect()
    }

    /// `half` with the faces `outside` of the whole mesh put in before its last `cap` faces,
    /// meeting it at the points they share.
    fn with(&self, half: Mesh, cap: usize, outside: impl Iterator<Item = usize>) -> Mesh {
        let Mesh {
            mut vertices,
            mut faces,
        } = half;
        let mut at: FastMap<[u32; 3], u32> = FastMap::default();
        for (index, vertex) in vertices.iter().enumerate() {
            at.entry(vertex.to_array().map(f32::to_bits))
                .or_insert(index as u32);
        }
        let caps = faces.split_off(faces.len() - cap.min(faces.len()));
        let mut landed = vec![u32::MAX; self.mesh.vertices.len()];
        for face in outside {
            let corners = self.mesh.faces[face].map(|corner| {
                let slot = &mut landed[corner as usize];
                if *slot == u32::MAX {
                    let point = self.mesh.vertices[corner as usize];
                    *slot = *at
                        .entry(point.to_array().map(f32::to_bits))
                        .or_insert_with(|| {
                            vertices.push(point);
                            (vertices.len() - 1) as u32
                        });
                }
                *slot
            });
            faces.push(corners);
        }
        faces.extend(caps);
        Mesh { vertices, faces }
    }
}
