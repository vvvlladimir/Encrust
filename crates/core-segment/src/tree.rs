//! The patches joined two at a time, the cheapest border first, down to one part a shell: a
//! tree whose every level is a painting into parts, picked by precision without recounting.

mod border;
#[cfg(test)]
mod tests;

use core_geometry::{Components, Mesh, Scalar};

use crate::error::SegmentError;
use crate::faces::FaceGraph;
use crate::patches::patches;
use crate::thickness::patch_thickness;

use border::{Clusters, borders};

/// What a merge costs to stand at or under for each end of precision: low, then high.
const MOST_COST: [Scalar; 2] = [0.35, 0.12];
/// Parts at most at each end of precision.
const MOST_PARTS: [Scalar; 2] = [8.0, 30.0];

/// How a model's patches join into ever fewer parts.
#[derive(Debug, Clone)]
pub struct MergeTree {
    patch_of_face: Vec<u32>,
    patches: usize,
    /// In the order made; a merge's cluster is `patches` plus its index.
    merges: Vec<Merge>,
}

/// Two clusters joined into one, and the dearest join under it.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Merge {
    clusters: [u32; 2],
    height: Scalar,
}

/// The part of every face of a mesh, numbered from 0, biggest part first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segments {
    pub part_of_face: Vec<u32>,
    pub count: usize,
}

/// The merge tree of `mesh`, a welded mesh in any frame; [`SegmentError::NoFaces`] where it
/// has none.
pub fn merge_tree(mesh: &Mesh) -> Result<MergeTree, SegmentError> {
    if mesh.faces.is_empty() {
        return Err(SegmentError::NoFaces);
    }
    let graph = FaceGraph::of(mesh);
    let patches = patches(&graph);
    let thickness = patch_thickness(&graph, &patches);
    let mut clusters = Clusters::new(&graph, &patches, &thickness, borders(&graph, &patches));
    let merges = clusters.merged();
    Ok(MergeTree {
        patch_of_face: patches.of_face,
        patches: patches.count,
        merges,
    })
}

impl MergeTree {
    /// The parts at `precision`, 0 the fewest to 1 the most: every merge cheaper than its
    /// cost bound, then the cheapest others while the parts are more than its bound.
    pub fn parts(&self, precision: Scalar) -> Segments {
        let precision = precision.clamp(0.0, 1.0);
        let at = |[low, high]: [Scalar; 2]| low + (high - low) * precision;
        let mut order: Vec<usize> = (0..self.merges.len()).collect();
        order.sort_by(|a, b| {
            (self.merges[*a].height.total_cmp(&self.merges[*b].height)).then(a.cmp(b))
        });
        let cheap = (order.iter())
            .take_while(|merge| self.merges[**merge].height <= at(MOST_COST))
            .count();
        let crowded = self.patches.saturating_sub(at(MOST_PARTS).round() as usize);
        let taken = cheap.max(crowded).min(order.len());
        self.painted(&order[..taken])
    }

    /// The faces painted by the patches `merges` join, numbered biggest part first.
    fn painted(&self, merges: &[usize]) -> Segments {
        // A patch each cluster is standing for; a merge's is set as it is taken, its own
        // merges taken first since none costs more than the merge above it.
        let mut standing: Vec<u32> = (0..self.patches as u32).collect();
        standing.resize(self.patches + self.merges.len(), 0);
        let mut joined = Components::new(self.patches);
        for merge in merges {
            let [a, b] = self.merges[*merge].clusters;
            let (a, b) = (standing[a as usize], standing[b as usize]);
            joined.union(a, b);
            standing[self.patches + merge] = a;
        }
        let (patch_part, count) = joined.labels();
        let mut faces = vec![0usize; count];
        for patch in &self.patch_of_face {
            faces[patch_part[*patch as usize] as usize] += 1;
        }
        let mut biggest: Vec<u32> = (0..count as u32).collect();
        biggest.sort_by(|a, b| faces[*b as usize].cmp(&faces[*a as usize]).then(a.cmp(b)));
        let mut renamed = vec![0u32; count];
        for (name, part) in biggest.into_iter().enumerate() {
            renamed[part as usize] = name as u32;
        }
        Segments {
            part_of_face: (self.patch_of_face.iter())
                .map(|patch| renamed[patch_part[*patch as usize] as usize])
                .collect(),
            count,
        }
    }
}
