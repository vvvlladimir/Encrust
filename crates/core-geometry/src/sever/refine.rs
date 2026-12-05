//! Long triangles the sheet crosses cut finer first, so the cut can bend inside them.

use crate::{FastMap, Mesh, Scalar};

use super::Over;

/// The longest edge left near the sheet, in its cells.
const LONGEST_CELLS: Scalar = 3.0;

/// Under this height, mm, a triangle is a needle.
const NEEDLE_MM: Scalar = 2e-3;

/// Rounds of halving at most: an edge 2⁷ times too long comes out fine enough.
const ROUNDS: usize = 7;

/// A mesh and the face of the model each of its faces was cut from.
pub(super) struct Refined {
    pub mesh: Mesh,
    pub parent: Vec<u32>,
}

/// `mesh` with every edge of a face the sheet may cross halved until it is short enough. Both
/// faces at an edge read it as halved, so no crack opens.
pub(super) fn refined(mesh: &Mesh, over: &Over) -> Refined {
    let mut out = Refined {
        mesh: mesh.clone(),
        parent: (0..mesh.faces.len() as u32).collect(),
    };
    let longest_mm = LONGEST_CELLS * over.sheet.cell_mm;
    let mut heights: Vec<Scalar> = (mesh.vertices.iter())
        .map(|vertex| over.height(*vertex))
        .collect();
    for _ in 0..ROUNDS {
        let halved = halved_edges(&mut out.mesh, &heights, longest_mm);
        if halved.is_empty() {
            break;
        }
        let known = heights.len();
        heights.extend((out.mesh.vertices[known..].iter()).map(|vertex| over.height(*vertex)));
        out.halve(&halved);
    }
    out
}

/// The middle made of each edge to halve, the edge keyed lower vertex first.
fn halved_edges(
    mesh: &mut Mesh,
    heights: &[Scalar],
    longest_mm: Scalar,
) -> FastMap<(u32, u32), u32> {
    let mut halved = FastMap::default();
    for face in &mesh.faces {
        let edges = [0, 1, 2].map(|side| {
            let (from, to) = (face[side], face[(side + 1) % 3]);
            (from.min(to), from.max(to))
        });
        let lengths = edges
            .map(|(from, to)| mesh.vertices[from as usize].distance(mesh.vertices[to as usize]));
        let reach = lengths.into_iter().fold(0.0, Scalar::max);
        let nearest = face
            .map(|corner| heights[corner as usize].abs())
            .into_iter()
            .fold(Scalar::MAX, Scalar::min);
        if reach <= longest_mm || nearest > reach || is_needle(mesh, face, reach) {
            continue;
        }
        for (edge, length) in edges.into_iter().zip(lengths) {
            if length > longest_mm && !halved.contains_key(&edge) {
                let middle =
                    mesh.vertices[edge.0 as usize].midpoint(mesh.vertices[edge.1 as usize]);
                halved.insert(edge, mesh.vertices.len() as u32);
                mesh.vertices.push(middle);
            }
        }
    }
    halved
}

/// Whether `face`, its longest side `reach` long, is too thin to be worth halving: the halves
/// would have no area an `f32` can tell.
fn is_needle(mesh: &Mesh, face: &[u32; 3], reach: Scalar) -> bool {
    let [a, b, c] = face.map(|corner| mesh.vertices[corner as usize]);
    (b - a).cross(c - a).length() < NEEDLE_MM * reach
}

impl Refined {
    /// Every face cut where its edges are halved, wound as it was.
    fn halve(&mut self, halved: &FastMap<(u32, u32), u32>) {
        let faces = std::mem::take(&mut self.mesh.faces);
        let parents = std::mem::take(&mut self.parent);
        for (face, parent) in faces.into_iter().zip(parents) {
            let middle = |side: usize| {
                let (from, to) = (face[side], face[(side + 1) % 3]);
                halved.get(&(from.min(to), from.max(to))).copied()
            };
            let mut ring = Vec::with_capacity(6);
            for (side, corner) in face.into_iter().enumerate() {
                ring.push(corner);
                ring.extend(middle(side));
            }
            let before = self.mesh.faces.len();
            self.mesh
                .faces
                .extend(filled(&face, &ring, [0, 1, 2].map(middle)));
            let made = self.mesh.faces.len() - before;
            self.parent.extend(std::iter::repeat_n(parent, made));
        }
    }
}

/// `face` with its halved sides' `middles`, in triangles; `ring` walks both in turn.
fn filled(face: &[u32; 3], ring: &[u32], middles: [Option<u32>; 3]) -> Vec<[u32; 3]> {
    match middles {
        [None, None, None] => vec![*face],
        [Some(a), Some(b), Some(c)] => {
            vec![[face[0], a, c], [a, face[1], b], [c, b, face[2]], [a, b, c]]
        }
        _ => {
            // A fan from the first middle: no triangle of it has both ends on one old side.
            let start = (ring.iter())
                .position(|at| middles.contains(&Some(*at)))
                .unwrap_or(0);
            let at = |step: usize| ring[(start + step) % ring.len()];
            (1..ring.len() - 1)
                .map(|step| [at(0), at(step), at(step + 1)])
                .collect()
        }
    }
}
