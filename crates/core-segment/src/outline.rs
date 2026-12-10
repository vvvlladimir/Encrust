//! A painting's parts as surfaces of their own, their borders drawn smooth through the faces
//! rather than round them. See `docs/design/segmentation.md`, "Drawn borders".

use core_geometry::{Adjacency, Mesh, Scalar, Vec3};
use rayon::prelude::*;

mod piece;
mod weights;

use piece::{Piece, pieces_of};
use weights::Weights;

/// One part as it is drawn.
#[derive(Debug, Clone, Default)]
pub struct Outline {
    /// Its surface, three vertices a face.
    pub surface: Mesh,
    /// Its border with the parts beside, wound as its faces wind it.
    pub border: Vec<[Vec3; 2]>,
}

impl Outline {
    fn face(&mut self, corners: [Vec3; 3]) {
        let first = self.surface.vertices.len() as u32;
        self.surface.vertices.extend(corners);
        self.surface.faces.push([first, first + 1, first + 2]);
    }

    fn take(&mut self, piece: &Piece) {
        for at in 2..piece.corners.len() {
            let [a, b, c] = [0, at - 1, at].map(|corner| piece.corners[corner]);
            self.face([a, b, c]);
        }
        self.border.extend(&piece.border);
    }

    fn join(&mut self, mut other: Self) {
        self.surface.append(&other.surface);
        self.border.append(&mut other.border);
    }
}

/// The parts of `mesh`, painted as `part_of_face` says, that `wanted` marks by label; the
/// others are left empty.
pub fn outlines(
    (mesh, adjacency): (&Mesh, &Adjacency),
    part_of_face: &[u32],
    wanted: &[bool],
) -> Vec<Outline> {
    let weights = Weights::of((mesh, adjacency), part_of_face);
    let is_wanted = |part: u32| wanted.get(part as usize) == Some(&true);
    let empty = || vec![Outline::default(); wanted.len()];
    (0..mesh.faces.len())
        .into_par_iter()
        .fold(empty, |mut drawn, face| {
            let corners = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
            let part = part_of_face[face];
            if weights.is_whole(face) {
                if is_wanted(part) {
                    let into = &mut drawn[part as usize];
                    into.face(corners);
                    let border = whole_border((mesh, adjacency), part_of_face, face);
                    into.border.extend(border);
                }
                return drawn;
            }
            for piece in pieces_of(corners, &weights.of_face(mesh, face)) {
                if is_wanted(piece.part) {
                    drawn[piece.part as usize].take(&piece);
                }
            }
            drawn
        })
        .reduce(empty, |mut into, from| {
            for (into, from) in into.iter_mut().zip(from) {
                into.join(from);
            }
            into
        })
}

/// Where `face`, drawn whole, borders another part: its own edges.
fn whole_border(
    (mesh, adjacency): (&Mesh, &Adjacency),
    part_of_face: &[u32],
    face: usize,
) -> impl Iterator<Item = [Vec3; 2]> {
    (adjacency.neighbours(face).iter())
        .filter(move |other| part_of_face[**other as usize] != part_of_face[face])
        .filter_map(move |other| mesh.shared_edge(face, *other as usize))
        .map(|edge| edge.map(|corner| mesh.vertices[corner as usize]))
}

/// How much of a place each part holds, by label, ascending; the shares sum to one.
type Shares = Vec<(u32, Scalar)>;

fn share_of(shares: &[(u32, Scalar)], part: u32) -> Scalar {
    (shares.binary_search_by_key(&part, |share| share.0)).map_or(0.0, |at| shares[at].1)
}

#[cfg(test)]
mod tests;
