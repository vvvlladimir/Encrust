//! A mesh's faces as a graph in the mesh's own f32: each face's centroid and area, and the
//! faces it shares an edge with, as the loops walk them.

use core_geometry::{Adjacency, Mesh, Scalar, Vec3};
use rayon::prelude::*;

/// The faces of one mesh and the faces each shares an edge with.
pub(crate) struct FaceGraph<'m> {
    pub mesh: &'m Mesh,
    pub centroids: Vec<Vec3>,
    pub areas_mm2: Vec<Scalar>,
    pub adjacency: Adjacency,
}

impl<'m> FaceGraph<'m> {
    pub fn of(mesh: &'m Mesh) -> Self {
        let (centroids, areas_mm2) = mesh
            .faces
            .par_iter()
            .map(|face| {
                let [a, b, c] = face.map(|corner| mesh.vertices[corner as usize]);
                let cross = (b - a).cross(c - a);
                ((a + b + c) / 3.0, cross.length() / 2.0)
            })
            .unzip();
        Self {
            mesh,
            centroids,
            areas_mm2,
            adjacency: Adjacency::of(mesh),
        }
    }

    pub fn len(&self) -> usize {
        self.centroids.len()
    }

    pub fn neighbours(&self, face: usize) -> impl Iterator<Item = usize> + '_ {
        self.adjacency
            .neighbours(face)
            .iter()
            .map(|&other| other as usize)
    }

    /// The edge `from` shares with `to`, in the order `from` winds it; `None` where they
    /// share no two corners.
    pub fn shared_edge(&self, from: usize, to: usize) -> Option<[u32; 2]> {
        let (a, b) = (self.mesh.faces[from], self.mesh.faces[to]);
        (0..3)
            .map(|at| [a[at], a[(at + 1) % 3]])
            .find(|edge| edge.iter().all(|corner| b.contains(corner)))
    }
}
