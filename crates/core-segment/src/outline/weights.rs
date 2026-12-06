//! How much of each vertex near a border the parts hold, smoothed over the vertices beside.

use core_geometry::{Adjacency, Components, Mesh, Scalar};
use rayon::prelude::*;

use super::{Shares, share_of};

/// Rounds of smoothing: what takes a saw of single faces out and leaves a bend three faces
/// wide, as deep as the band of vertices smoothed.
const ROUNDS: usize = 3;

/// No face has been seen at the vertex yet, or several parts meet there.
const NONE: u32 = u32::MAX;
const MIXED: u32 = u32::MAX - 1;

/// The shares of the vertices of a painting's borders.
pub(super) struct Weights {
    /// The part all faces of a vertex are of, or [`MIXED`], wholly.
    whole_share: Vec<(u32, Scalar)>,
    /// Where in `shares` a vertex of the band is, [`NONE`] off it.
    slot_of_vertex: Vec<u32>,
    shares: Vec<Shares>,
    /// The faces drawn whole in their own part: off the band, or of a patch too small to
    /// outlast the smoothing.
    whole: Vec<bool>,
}

impl Weights {
    pub fn of(read: (&Mesh, &Adjacency), part_of_face: &[u32]) -> Self {
        let mesh = read.0;
        let part_of_vertex = parts_of_vertices(mesh, part_of_face);
        let band = band_of(mesh, &part_of_vertex);
        let mut slot_of_vertex = vec![NONE; mesh.vertices.len()];
        let in_band = (0..band.len()).filter(|vertex| band[*vertex]);
        for (slot, vertex) in in_band.enumerate() {
            slot_of_vertex[vertex] = slot as u32;
        }
        let count = band.iter().filter(|is_in| **is_in).count();
        let faces: Vec<usize> = (0..mesh.faces.len())
            .filter(|face| (mesh.faces[*face].iter()).any(|corner| band[*corner as usize]))
            .collect();
        let mut weights = Self {
            whole_share: (part_of_vertex.into_iter())
                .map(|part| (part, 1.0))
                .collect(),
            slot_of_vertex,
            shares: Vec::new(),
            whole: vec![true; mesh.faces.len()],
        };
        weights.smooth((mesh, &faces, count), part_of_face);
        weights.keep_small(read, &faces, part_of_face);
        weights
    }

    pub fn is_whole(&self, face: usize) -> bool {
        self.whole[face]
    }

    /// The shares at the corners of `face`.
    pub fn of_face(&self, mesh: &Mesh, face: usize) -> [&[(u32, Scalar)]; 3] {
        mesh.faces[face].map(|corner| self.at(corner))
    }

    fn at(&self, vertex: u32) -> &[(u32, Scalar)] {
        match self
            .shares
            .get(self.slot_of_vertex[vertex as usize] as usize)
        {
            Some(shares) => shares,
            None => std::slice::from_ref(&self.whole_share[vertex as usize]),
        }
    }

    /// Reads the shares of the band's `count` vertices off `faces`, and evens each out with
    /// those of the faces round it.
    fn smooth(&mut self, (mesh, faces, count): (&Mesh, &[usize], usize), part_of_face: &[u32]) {
        for round in 0..=ROUNDS {
            let of_face: Vec<Shares> = (faces.par_iter())
                .map(|face| match round {
                    0 => vec![(part_of_face[*face], 1.0)],
                    _ => mean(&self.of_face(mesh, *face)),
                })
                .collect();
            let mut gathered: Vec<Vec<u32>> = vec![Vec::new(); count];
            for (at, face) in faces.iter().enumerate() {
                for corner in mesh.faces[*face] {
                    if let Some(round) =
                        gathered.get_mut(self.slot_of_vertex[corner as usize] as usize)
                    {
                        round.push(at as u32);
                    }
                }
            }
            self.shares = (gathered.par_iter())
                .map(|round| {
                    let held: Vec<&[(u32, Scalar)]> =
                        (round.iter().map(|at| &of_face[*at as usize][..])).collect();
                    mean(&held)
                })
                .collect();
        }
    }

    /// Marks the band's faces to be split, but for those of a patch no corner of which is
    /// still mostly its part's: smoothed, it would not be drawn at all.
    fn keep_small(
        &mut self,
        (mesh, adjacency): (&Mesh, &Adjacency),
        faces: &[usize],
        part_of_face: &[u32],
    ) {
        let mut place = vec![NONE; mesh.faces.len()];
        for (at, face) in faces.iter().enumerate() {
            place[*face] = at as u32;
        }
        let mut patches = Components::new(faces.len());
        for (at, face) in faces.iter().enumerate() {
            for other in adjacency.neighbours(*face) {
                let beside = place[*other as usize];
                if beside != NONE && part_of_face[*other as usize] == part_of_face[*face] {
                    patches.union(at as u32, beside);
                }
            }
        }
        let holds: Vec<bool> = (faces.par_iter())
            .map(|face| {
                let part = part_of_face[*face];
                let most = |shares: &&[(u32, Scalar)]| {
                    let own = share_of(shares, part);
                    shares.iter().all(|(_, share)| *share <= own)
                };
                self.of_face(mesh, *face).iter().any(most)
            })
            .collect();
        let mut outlasts = vec![false; faces.len()];
        for (at, holds) in holds.iter().enumerate() {
            outlasts[patches.find(at as u32) as usize] |= *holds;
        }
        for (at, face) in faces.iter().enumerate() {
            self.whole[*face] = !outlasts[patches.find(at as u32) as usize];
        }
    }
}

/// The part all faces of each vertex are of, [`MIXED`] where they differ.
fn parts_of_vertices(mesh: &Mesh, part_of_face: &[u32]) -> Vec<u32> {
    let mut parts = vec![NONE; mesh.vertices.len()];
    for (face, part) in mesh.faces.iter().zip(part_of_face) {
        for corner in face {
            let held = &mut parts[*corner as usize];
            if *held == NONE {
                *held = *part;
            } else if *held != *part {
                *held = MIXED;
            }
        }
    }
    parts
}

/// The vertices within [`ROUNDS`] faces of one where parts meet.
fn band_of(mesh: &Mesh, part_of_vertex: &[u32]) -> Vec<bool> {
    let mut band: Vec<bool> = (part_of_vertex.iter().map(|part| *part == MIXED)).collect();
    for _ in 1..ROUNDS {
        let reached: Vec<u32> = (mesh.faces.par_iter())
            .filter(|face| {
                let held = face.map(|corner| band[corner as usize]);
                held.contains(&true) && held.contains(&false)
            })
            .flat_map_iter(|face| *face)
            .collect();
        for corner in reached {
            band[corner as usize] = true;
        }
    }
    band
}

fn mean(of: &[&[(u32, Scalar)]]) -> Shares {
    let mut mean: Shares = Vec::new();
    for (part, share) in of.iter().copied().flatten() {
        let share = *share / of.len() as Scalar;
        match mean.binary_search_by_key(part, |held| held.0) {
            Ok(at) => mean[at].1 += share,
            Err(at) => mean.insert(at, (*part, share)),
        }
    }
    mean
}
