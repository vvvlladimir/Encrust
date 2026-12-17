use std::sync::Arc;

use core_geometry::{Mesh, Scalar, SmoothNormals, Vec3, smooth_normals};
use rayon::prelude::*;

use crate::{Placed, Profiles, SupportTree, TipMeshes, mesh_groups, mesh_tips};

/// How far two faces across an edge may turn from each other and still be shaded as one
/// surface, degrees: a tube's facets and rings blend, the rim of a pad stays a rim.
pub const CREASE_DEG: Scalar = 50.0;

/// A group's column mesh and the normals that shade it round, built together where the
/// mesh is, so the drawing thread only lays them out.
#[derive(Debug, Clone)]
pub struct Shaded {
    pub mesh: Arc<Mesh>,
    pub normals: Arc<SmoothNormals>,
}

/// Each of `meshes` with its normals smoothed within [`CREASE_DEG`].
pub fn shaded(meshes: Vec<Mesh>) -> Vec<Shaded> {
    meshes
        .into_par_iter()
        .map(|mesh| Shaded {
            normals: Arc::new(smooth_normals(&mesh, CREASE_DEG)),
            mesh: Arc::new(mesh),
        })
        .collect()
}

/// A model's columns shaded one mesh per group, the raft under them shaded apart, and the
/// tips alone for a view that draws only those.
#[derive(Debug, Clone, Default)]
pub struct ShadedSupports {
    pub groups: Vec<Shaded>,
    pub raft: Option<Shaded>,
    /// One per group, in group order like `groups`.
    pub tips: Vec<ShadedTips>,
}

/// One group's tips shaded: each head, a ball on each contact, and each head's axis.
#[derive(Debug, Clone)]
pub struct ShadedTips {
    pub heads: Shaded,
    pub contacts: Shaded,
    /// Each tip's contact and neck, in plate coordinates.
    pub needles: Vec<[Vec3; 2]>,
}

impl ShadedSupports {
    /// `trees` meshed as they print and as their tips alone, every mesh smoothed within
    /// [`CREASE_DEG`].
    pub fn of(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> Self {
        let (meshes, tips) = rayon::join(
            || mesh_groups(trees, placed, profiles),
            || mesh_tips(trees, placed, profiles),
        );
        let ((groups, raft), tips) = rayon::join(
            || {
                rayon::join(
                    || shaded(meshes.groups),
                    || shaded(meshes.raft.into_iter().collect()).pop(),
                )
            },
            || shaded_tips(tips),
        );
        Self { groups, raft, tips }
    }
}

fn shaded_tips(tips: TipMeshes) -> Vec<ShadedTips> {
    let TipMeshes {
        heads,
        contacts,
        needles,
    } = tips;
    let (heads, contacts) = rayon::join(|| shaded(heads), || shaded(contacts));
    (heads.into_iter().zip(contacts).zip(needles))
        .map(|((heads, contacts), needles)| ShadedTips {
            heads,
            contacts,
            needles,
        })
        .collect()
}
