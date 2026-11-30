//! A mesh's faces as a graph: each face's centroid, normal and area, and how the surface folds
//! across the edge two faces share.

use core_geometry::{Adjacency, Mesh, Scalar, Vec3};
use rayon::prelude::*;

/// How the surface turns across one shared edge.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(crate) struct Fold {
    pub length_mm: Scalar,
    /// 0 flat or folding out, 1 folded in at a right angle or more.
    pub inward: Scalar,
    /// 0 flat or folding in, 1 folded out at a right angle or more.
    pub outward: Scalar,
}

/// The faces of one mesh and the faces each shares an edge with.
pub(crate) struct FaceGraph<'m> {
    pub mesh: &'m Mesh,
    pub centroids: Vec<Vec3>,
    /// Unit, or zero for a face with no area.
    pub normals: Vec<Vec3>,
    pub areas_mm2: Vec<Scalar>,
    pub adjacency: Adjacency,
}

impl<'m> FaceGraph<'m> {
    pub fn of(mesh: &'m Mesh) -> Self {
        let ((centroids, normals), areas_mm2) = mesh
            .faces
            .par_iter()
            .map(|face| {
                let [a, b, c] = face.map(|corner| mesh.vertices[corner as usize]);
                let cross = (b - a).cross(c - a);
                (
                    ((a + b + c) / 3.0, cross.normalize_or_zero()),
                    cross.length() / 2.0,
                )
            })
            .unzip();
        Self {
            mesh,
            centroids,
            normals,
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

    /// How the surface folds from face `a` across to face `b`.
    pub fn fold(&self, a: usize, b: usize) -> Fold {
        let (normal_a, normal_b) = (self.normals[a], self.normals[b]);
        let Some([from, to]) = self.shared_edge(a, b) else {
            return Fold::default();
        };
        let vertices = &self.mesh.vertices;
        let length_mm = vertices[from as usize].distance(vertices[to as usize]);
        if normal_a == Vec3::ZERO || normal_b == Vec3::ZERO {
            return Fold {
                length_mm,
                ..Fold::default()
            };
        }
        let far = self.mesh.faces[b]
            .into_iter()
            .find(|corner| *corner != from && *corner != to)
            .map_or(Vec3::ZERO, |corner| vertices[corner as usize]);
        let bend = (1.0 - normal_a.dot(normal_b)).min(1.0);
        // The far corner of `b` over `a`'s plane: the surface turns back toward `a`'s front.
        let inward = (far - vertices[from as usize]).dot(normal_a) > 1e-6 * length_mm;
        Fold {
            length_mm,
            inward: if inward { bend } else { 0.0 },
            outward: if inward { 0.0 } else { bend },
        }
    }
}
