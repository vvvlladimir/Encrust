//! The surface cut into small patches whose edges keep to its folds: seeds spread over a grid,
//! each face taken by the seed it is cheapest to reach, a fold in dear to cross.

use std::collections::BinaryHeap;

use core_geometry::{FastMap, Scalar, Vec3, cell_of_point};
use rayon::prelude::*;

use crate::cheapest::Cheapest;
use crate::faces::FaceGraph;

/// Patches aimed at: enough that a part's edge can keep to a fold, few enough that the tree
/// over them stays small whatever the mesh's size.
const FEWEST_PATCHES: usize = 500;
const MOST_PATCHES: usize = 2000;
/// Faces a patch holds at least, about, on a mesh too small for `FEWEST_PATCHES`.
const FACES_PER_PATCH: usize = 100;

/// What a step across a fold in at a right angle costs on top of its length, and one out, in
/// seed spacings: a wall whatever the size of the faces beside it.
const INWARD_TOLL: Scalar = 4.0;
const OUTWARD_TOLL: Scalar = 0.5;

/// The patch of every face, and how many there are.
pub(crate) struct Patches {
    pub of_face: Vec<u32>,
    pub count: usize,
}

pub(crate) fn patches(graph: &FaceGraph<'_>) -> Patches {
    let aimed = (graph.len() / FACES_PER_PATCH).clamp(FEWEST_PATCHES, MOST_PATCHES);
    let area_mm2: Scalar = graph.areas_mm2.par_iter().sum();
    let spacing_mm = (area_mm2 / aimed as Scalar).sqrt().max(Scalar::EPSILON);
    let mut grown = Growth::new(graph.len(), spacing_mm);
    for seed in seeds(graph, spacing_mm) {
        grown.seed(seed);
    }
    grown.spread(graph);
    // A shell no seed fell on is a patch of its own; one pass, as each seeds a whole shell.
    for face in 0..graph.len() {
        if grown.patch[face] == UNSET {
            grown.seed(face);
            grown.spread(graph);
        }
    }
    Patches {
        of_face: grown.patch,
        count: grown.count,
    }
}

const UNSET: u32 = u32::MAX;

/// One face of each cell of a grid `cell_mm` across: the one whose centroid lies nearest the
/// cell's middle, the lowest face where two tie.
fn seeds(graph: &FaceGraph<'_>, cell_mm: Scalar) -> Vec<usize> {
    let nearest = (0..graph.len())
        .into_par_iter()
        .fold(FastMap::default, |mut cells, face| {
            keep_nearest(&mut cells, graph.centroids[face], face, cell_mm);
            cells
        })
        .reduce(FastMap::default, |mut into, from| {
            for (cell, (face, off)) in from {
                take_nearer(into.entry(cell).or_insert((face, off)), face, off);
            }
            into
        });
    let mut seeds: Vec<usize> = nearest.into_values().map(|(face, _)| face).collect();
    seeds.sort_unstable();
    seeds
}

fn keep_nearest(
    cells: &mut FastMap<[i32; 3], (usize, Scalar)>,
    at: Vec3,
    face: usize,
    cell_mm: Scalar,
) {
    let cell = cell_of_point(at, cell_mm);
    let middle = (Vec3::from(cell.map(|index| index as Scalar)) + 0.5) * cell_mm;
    let off = at.distance_squared(middle);
    take_nearer(cells.entry(cell).or_insert((face, off)), face, off);
}

fn take_nearer(kept: &mut (usize, Scalar), face: usize, off: Scalar) {
    if (off, face) < (kept.1, kept.0) {
        *kept = (face, off);
    }
}

/// A multi-source shortest-path walk over the faces, each taken by the nearest seed.
struct Growth {
    patch: Vec<u32>,
    cost: Vec<Scalar>,
    queue: BinaryHeap<Cheapest<usize>>,
    count: usize,
    spacing_mm: Scalar,
}

impl Growth {
    fn new(faces: usize, spacing_mm: Scalar) -> Self {
        Self {
            spacing_mm,
            patch: vec![UNSET; faces],
            cost: vec![Scalar::INFINITY; faces],
            queue: BinaryHeap::new(),
            count: 0,
        }
    }

    fn seed(&mut self, face: usize) {
        self.patch[face] = self.count as u32;
        self.cost[face] = 0.0;
        self.queue.push(Cheapest {
            cost: 0.0,
            item: face,
        });
        self.count += 1;
    }

    /// Takes every face reachable from the queue; each face is settled once.
    fn spread(&mut self, graph: &FaceGraph<'_>) {
        while let Some(Cheapest { cost, item: face }) = self.queue.pop() {
            if cost > self.cost[face] {
                continue;
            }
            for next in graph.neighbours(face) {
                let fold = graph.fold(face, next);
                let toll = INWARD_TOLL * fold.inward + OUTWARD_TOLL * fold.outward;
                let step_mm = graph.centroids[face].distance(graph.centroids[next]);
                let reached = cost + step_mm + toll * self.spacing_mm;
                if reached < self.cost[next] {
                    self.cost[next] = reached;
                    self.patch[next] = self.patch[face];
                    self.queue.push(Cheapest {
                        cost: reached,
                        item: next,
                    });
                }
            }
        }
    }
}
