//! The two sides of a cut put together, each closed by the cap.

use rayon::prelude::*;

use crate::{Components, FastMap, Mesh, Scalar, Vec3, Winding};

use super::cap::Cap;
use super::contour::Sides;
use super::split::Split;
use super::{SeverError, Severed};

impl Split {
    /// Faces joined across the edges they share, but for the segments `is_wall` says: those
    /// part what is over the sheet from what is under.
    pub fn pieces(&self, is_wall: impl Fn(usize) -> bool) -> Components {
        let (starts, ends) = edges_by_lower_end(&self.mesh);
        // Faces over and under a segment are told apart, and joined below if it is no wall:
        // an edge of the model's own has all its faces on one side.
        let shared = starts.par_windows(2).flat_map_iter(|range| {
            let group = &ends[range[0] as usize..range[1] as usize];
            (group.iter().enumerate()).filter_map(move |(at, &(high, face))| {
                let over = self.over[face as usize];
                let first = group[..at]
                    .iter()
                    .find(|(other, by)| *other == high && self.over[*by as usize] == over)?;
                Some([first.1, face])
            })
        });
        let mut pieces = Components::joined(self.mesh.faces.len(), shared);
        for (at, segment) in self.segments.iter().enumerate() {
            if !is_wall(at) {
                pieces.union(segment.over, segment.under);
            }
        }
        pieces
    }
}

/// Every side of every face as its higher end and its face, grouped by its lower end:
/// the group of point `at` runs from `starts[at]` to `starts[at + 1]`.
pub(super) fn edges_by_lower_end(mesh: &Mesh) -> (Vec<u32>, Vec<(u32, u32)>) {
    let faces = &mesh.faces;
    let sides = || {
        (faces.iter().enumerate()).flat_map(|(face, corners)| {
            (0..3).map(move |side| (face as u32, corners[side], corners[(side + 1) % 3]))
        })
    };
    let mut starts = vec![0u32; mesh.vertices.len() + 1];
    for (_, from, to) in sides() {
        starts[from.min(to) as usize + 1] += 1;
    }
    for at in 1..starts.len() {
        starts[at] += starts[at - 1];
    }
    let mut next = starts.clone();
    let mut ends = vec![(0, 0); 3 * faces.len()];
    for (face, from, to) in sides() {
        let slot = &mut next[from.min(to) as usize];
        ends[*slot as usize] = (from.max(to), face);
        *slot += 1;
    }
    (starts, ends)
}

/// `split` put together as `sides` says, `cap` closing both and facing `up` into the part;
/// the smaller side is the part.
pub(super) fn halves(
    mesh: &Mesh,
    split: &Split,
    sides: &Sides,
    cap: &Cap,
    up: Vec3,
) -> Result<Severed, SeverError> {
    let mut is_part = sides.is_part.clone();
    let unfolded = cap.unfolded(split, &mut is_part);
    let cap = &unfolded;
    let mut upper = side(split, &is_part, true);
    cap.close(split, &mut upper, true);
    if nested(split, sides, &mut is_part, &upper.mesh) {
        upper = side(split, &is_part, true);
        cap.close(split, &mut upper, true);
    }
    let mut lower = side(split, &is_part, false);
    cap.close(split, &mut lower, false);
    if upper.mesh.faces.len() == cap.faces.len() || lower.mesh.faces.len() == cap.faces.len() {
        return Err(SeverError::Missed);
    }
    let mut seam = Side::default();
    cap.close(split, &mut seam, false);
    let flips = upper.mesh.surface_area() > lower.mesh.surface_area();
    let (part, rest) = if flips {
        (lower, upper)
    } else {
        (upper, lower)
    };
    if flips {
        seam.mesh.faces.iter_mut().for_each(|face| face.swap(1, 2));
        for part in &mut is_part {
            *part = !*part;
        }
    }
    Ok(Severed {
        part_faces: part_faces(mesh, split, &is_part),
        part: part.mesh,
        rest: rest.mesh,
        seam: seam.mesh,
        proud_mm: cap.proud_mm,
        toward_part: if flips { -up } else { up },
    })
}

/// Gives the part the pieces no cut touched that lie inside it, such as a cavity: whether
/// there were any.
fn nested(split: &Split, sides: &Sides, is_part: &mut [bool], part: &Mesh) -> bool {
    let (labels, count) = split.pieces(|_| false).labels();
    let mut first = vec![None; count];
    let mut touched = vec![false; count];
    for (face, label) in labels.iter().enumerate() {
        first[*label as usize].get_or_insert(face);
        touched[*label as usize] |= sides.is_part[face];
    }
    if touched.iter().all(|touched| *touched) {
        return false;
    }
    let winding = Winding::build(part);
    let taken: Vec<bool> = (first.iter().zip(&touched))
        .map(|(first, touched)| {
            let corner = first.map(|face: usize| split.mesh.faces[face][0] as usize);
            !touched && corner.is_some_and(|at| winding.is_inside(part, split.mesh.vertices[at]))
        })
        .collect();
    for (part, label) in is_part.iter_mut().zip(&labels) {
        *part |= taken[*label as usize];
    }
    taken.contains(&true)
}

/// One side being put together, and where the split mesh's points landed in it.
#[derive(Default)]
struct Side {
    mesh: Mesh,
    landed: FastMap<u32, u32>,
}

impl Side {
    /// Where point `at` of the split mesh is in this side, put there on the first ask.
    fn point(&mut self, split: &Split, at: u32) -> u32 {
        *self.landed.entry(at).or_insert_with(|| {
            self.mesh.vertices.push(split.mesh.vertices[at as usize]);
            (self.mesh.vertices.len() - 1) as u32
        })
    }

    fn face(&mut self, split: &Split, face: [u32; 3]) {
        let corners = face.map(|at| self.point(split, at));
        self.mesh.faces.push(corners);
    }
}

fn side(split: &Split, is_part: &[bool], part: bool) -> Side {
    let mut side = Side::default();
    for (face, _) in (split.mesh.faces.iter().zip(is_part)).filter(|(_, of)| **of == part) {
        side.face(split, *face);
    }
    side
}

impl Cap {
    /// The cap without the faces it shares with the surface, each such face of the surface
    /// given to the other side: a line that runs round a face's corner along two of its edges
    /// caps onto that face, and runs along its third instead.
    fn unfolded(&self, split: &Split, is_part: &mut [bool]) -> Self {
        let first = split.mesh.vertices.len() as u32;
        let key = |face: &[u32; 3]| {
            let mut corners = *face;
            corners.sort_unstable();
            corners
        };
        let on_rim: FastMap<[u32; 3], usize> = (self.faces.iter().enumerate())
            .filter(|(_, face)| face.iter().all(|at| *at < first))
            .map(|(at, face)| (key(face), at))
            .collect();
        let mut shared = vec![false; self.faces.len()];
        if !on_rim.is_empty() {
            for (face, corners) in split.mesh.faces.iter().enumerate() {
                if let Some(&at) = on_rim.get(&key(corners)).filter(|at| !shared[**at]) {
                    shared[at] = true;
                    is_part[face] = !is_part[face];
                }
            }
        }
        let faces = (self.faces.iter().zip(&shared))
            .filter(|(_, shared)| !**shared)
            .map(|(face, _)| *face)
            .collect();
        Self {
            made: self.made.clone(),
            faces,
            proud_mm: self.proud_mm,
        }
    }

    /// Puts the cap on `side`, turned down where it closes the part.
    fn close(&self, split: &Split, side: &mut Side, down: bool) {
        let first = split.mesh.vertices.len() as u32;
        let base = side.mesh.vertices.len() as u32;
        side.mesh.vertices.extend(&self.made);
        for face in &self.faces {
            let mut corners = *face;
            if down {
                corners.swap(1, 2);
            }
            let [a, b, c] = corners.map(|at| {
                at.checked_sub(first)
                    .map_or_else(|| side.point(split, at), |made| base + made)
            });
            side.mesh.faces.push([a, b, c]);
        }
    }
}

/// The faces of `mesh` most of whose area went to the part.
fn part_faces(mesh: &Mesh, split: &Split, is_part: &[bool]) -> Vec<usize> {
    let mut area = vec![0.0 as Scalar; mesh.faces.len()];
    for ((face, parent), part) in split.mesh.faces.iter().zip(&split.parent).zip(is_part) {
        let [a, b, c] = face.map(|at| split.mesh.vertices[at as usize]);
        let size = (b - a).cross(c - a).length();
        area[*parent as usize] += if *part { size } else { -size };
    }
    (0..area.len()).filter(|face| area[*face] > 0.0).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cuboid;

    #[test]
    fn a_cap_face_on_a_face_of_the_surface_goes_and_the_face_changes_side() {
        let block = cuboid(Vec3::ZERO, Vec3::ONE);
        let on_top = |face: &[u32; 3]| face.iter().all(|at| block.vertices[*at as usize].z > 0.5);
        let faces = block.faces.len();
        let cap = Cap {
            made: Vec::new(),
            faces: (block.faces.iter().filter(|face| on_top(face)))
                .map(|[a, b, c]| [*a, *c, *b])
                .collect(),
            proud_mm: 0.0,
        };
        let split = Split {
            mesh: block.clone(),
            parent: (0..faces as u32).collect(),
            over: vec![true; faces],
            segments: Vec::new(),
        };
        let mut is_part = vec![true; faces];

        let unfolded = cap.unfolded(&split, &mut is_part);

        assert_eq!(unfolded.faces.len(), 0, "both lie on the top's faces");
        let swapped = (block.faces.iter().zip(&is_part)).all(|(face, part)| on_top(face) != *part);
        assert!(
            swapped,
            "the top's faces go to the other side, the rest stay"
        );
    }
}
