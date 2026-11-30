//! The borders between patches and what a join across each costs: dear where the surface
//! folds in along it, where the thickness jumps across it, and where it is a neck, short for
//! the smaller side.

use std::collections::BinaryHeap;

use core_geometry::{FastMap, Scalar};
use rayon::prelude::*;

use crate::cheapest::Cheapest;
use crate::faces::FaceGraph;
use crate::patches::Patches;

use super::Merge;

/// What each sign of a border weighs in its cost, summing to 1.
const INWARD_WEIGHT: Scalar = 0.5;
const THICKNESS_WEIGHT: Scalar = 0.3;
const NECK_WEIGHT: Scalar = 0.2;
/// What any join costs, so that the smaller of two plain joins comes first.
const BASE_COST: Scalar = 0.05;
/// Under this share of the whole surface, a side is a scrap and a join to it is cheap.
const SCRAP_SHARE: Scalar = 0.02;

/// Where two clusters meet.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub(super) struct Border {
    length_mm: Scalar,
    /// The length weighted by how far the surface folds in across it, mm.
    inward_mm: Scalar,
}

impl Border {
    fn add(&mut self, other: Border) {
        self.length_mm += other.length_mm;
        self.inward_mm += other.inward_mm;
    }
}

/// Every border between two patches, keyed lower patch first.
pub(super) fn borders(graph: &FaceGraph<'_>, patches: &Patches) -> FastMap<[u32; 2], Border> {
    (0..graph.len())
        .into_par_iter()
        .fold(FastMap::default, |mut found, face| {
            let patch = patches.of_face[face];
            for other in graph.neighbours(face).filter(|other| *other > face) {
                let across = patches.of_face[other];
                if across != patch {
                    let fold = graph.fold(face, other);
                    let key = [patch.min(across), patch.max(across)];
                    found
                        .entry(key)
                        .or_insert_with(Border::default)
                        .add(Border {
                            length_mm: fold.length_mm,
                            inward_mm: fold.length_mm * fold.inward,
                        });
                }
            }
            found
        })
        .reduce(FastMap::default, |mut into, from| {
            for (key, border) in from {
                into.entry(key).or_insert_with(Border::default).add(border);
            }
            into
        })
}

/// The clusters while they are joined: patches first, then one per merge.
pub(super) struct Clusters {
    area_mm2: Vec<Scalar>,
    /// Thickness times area, mm³, so a join's thickness is the area-weighted mean.
    thickness_mm3: Vec<Scalar>,
    height: Vec<Scalar>,
    alive: Vec<bool>,
    around: Vec<FastMap<u32, Border>>,
    surface_mm2: Scalar,
    /// How far the surface folds in across a patch border on the whole, 0 to 1: a textured
    /// surface folds everywhere, and only a fold beyond that is a seam's.
    texture: Scalar,
    /// Joins offered, the pair lower cluster first.
    queue: BinaryHeap<Cheapest<[u32; 2]>>,
}

impl Clusters {
    pub fn new(
        graph: &FaceGraph<'_>,
        patches: &Patches,
        thickness: &[Scalar],
        borders: FastMap<[u32; 2], Border>,
    ) -> Self {
        let mut area_mm2 = vec![0.0; patches.count];
        for (face, patch) in patches.of_face.iter().enumerate() {
            area_mm2[*patch as usize] += graph.areas_mm2[face];
        }
        let mut around = vec![FastMap::default(); patches.count];
        for ([a, b], border) in &borders {
            around[*a as usize].insert(*b, *border);
            around[*b as usize].insert(*a, *border);
        }
        let mut clusters = Self {
            thickness_mm3: (thickness.iter().zip(&area_mm2))
                .map(|(t, a)| t * a)
                .collect(),
            surface_mm2: area_mm2.iter().sum(),
            area_mm2,
            height: vec![0.0; patches.count],
            alive: vec![true; patches.count],
            around,
            texture: 0.0,
            queue: BinaryHeap::new(),
        };
        let (inward_mm, length_mm) = (borders.values())
            .fold((0.0, 0.0), |(inward, length), border| {
                (inward + border.inward_mm, length + border.length_mm)
            });
        clusters.texture = (inward_mm / length_mm.max(Scalar::EPSILON)).min(0.9);
        let mut keys: Vec<[u32; 2]> = borders.into_keys().collect();
        keys.sort_unstable();
        for [a, b] in keys {
            clusters.offer(a, b);
        }
        clusters
    }

    /// Joins the cheapest two clusters until no two meet: at most one merge per patch.
    pub fn merged(&mut self) -> Vec<Merge> {
        let mut merges = Vec::new();
        while let Some(Cheapest { cost, item: [a, b] }) = self.queue.pop() {
            if !self.alive[a as usize] || !self.alive[b as usize] {
                continue;
            }
            let height = cost
                .max(self.height[a as usize])
                .max(self.height[b as usize]);
            merges.push(Merge {
                clusters: [a, b],
                height,
            });
            self.join(a, b, height);
        }
        merges
    }

    fn join(&mut self, a: u32, b: u32, height: Scalar) {
        let joined = self.alive.len() as u32;
        let (a, b) = (a as usize, b as usize);
        self.alive[a] = false;
        self.alive[b] = false;
        self.area_mm2.push(self.area_mm2[a] + self.area_mm2[b]);
        self.thickness_mm3
            .push(self.thickness_mm3[a] + self.thickness_mm3[b]);
        self.height.push(height);
        self.alive.push(true);
        let mut around = std::mem::take(&mut self.around[a]);
        for (other, border) in std::mem::take(&mut self.around[b]) {
            around.entry(other).or_default().add(border);
        }
        around.retain(|other, _| *other != a as u32 && *other != b as u32);
        let mut others: Vec<u32> = around.keys().copied().collect();
        others.sort_unstable();
        for other in &others {
            let theirs = &mut self.around[*other as usize];
            theirs.remove(&(a as u32));
            theirs.remove(&(b as u32));
            theirs.insert(joined, around[other]);
        }
        self.around.push(around);
        for other in others {
            self.offer(other, joined);
        }
    }

    fn offer(&mut self, a: u32, b: u32) {
        let cost = self.cost(a as usize, b as usize);
        self.queue.push(Cheapest {
            cost,
            item: [a.min(b), a.max(b)],
        });
    }

    /// What joining `a` and `b` costs, 0 to about 1; see `docs/design/segmentation.md`.
    fn cost(&self, a: usize, b: usize) -> Scalar {
        let border = self.around[a][&(b as u32)];
        let smaller_mm2 = self.area_mm2[a].min(self.area_mm2[b]);
        let scale = (smaller_mm2 / (SCRAP_SHARE * self.surface_mm2))
            .min(1.0)
            .sqrt();
        let inward = border.inward_mm / border.length_mm.max(Scalar::EPSILON);
        let inward = ((inward - self.texture) / (1.0 - self.texture)).max(0.0);
        let [thick_a, thick_b] =
            [a, b].map(|at| self.thickness_mm3[at] / self.area_mm2[at].max(Scalar::EPSILON));
        let jump = (thick_a - thick_b).abs() / thick_a.max(thick_b).max(Scalar::EPSILON);
        // Against the girth of a ball as big as the smaller side: a limb's join is short.
        let girth_mm = (std::f32::consts::PI * smaller_mm2).sqrt();
        let neck = (1.0 - border.length_mm / girth_mm.max(Scalar::EPSILON)).clamp(0.0, 1.0);
        scale * (BASE_COST + INWARD_WEIGHT * inward + THICKNESS_WEIGHT * jump + NECK_WEIGHT * neck)
    }
}
