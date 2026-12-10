//! The surface cut into many small patches whose edges keep to its folds: seeds a fixed walk
//! apart, every face to the seed cheapest to reach, the seeds moved to their patches' middles.

mod central;
mod farthest;

use crate::error::SegmentError;
use crate::heap::MinHeap;
use crate::surface::Surface;
use crate::watch::{Watch, reached};

use central::central_face;
use farthest::Farthest;

/// How far apart seeds are kept, as a share of the model's diagonal.
const SEED_SPACING: f64 = 0.01;
/// Times the seeds are moved to their patches' middles at most.
const RECENTRES: usize = 3;
/// The share of a step's cost that is distance; the rest is fold.
const DISTANCE_SHARE: f64 = 0.1;

/// Share of the patches done once their seeds are put down.
const SEEDED: f32 = 0.6;
/// Seeds put down between one telling and the next, once the walks are short.
const SEEDS_A_TELL: usize = 32;

/// Which patch each face is in, and how many there are.
pub(crate) struct Patches {
    pub of_face: Vec<u32>,
    pub count: usize,
}

/// `surface` cut into patches; [`SegmentError::GivenUp`] where `watch` says so.
pub(crate) fn patches(surface: &Surface, watch: Watch<'_>) -> Result<Patches, SegmentError> {
    let walk: Vec<f64> = surface
        .edges
        .iter()
        .map(|edge| edge.walk(surface))
        .collect();
    let mut seeds = seeds(surface, &walk, &|share| watch(SEEDED * share))?;
    let cost = step_costs(surface, &walk);
    let mut owner = grown(surface, &seeds, &cost);
    for round in 0..RECENTRES {
        let grown_share = (round + 1) as f32 / (RECENTRES + 1) as f32;
        reached(watch, SEEDED + (1.0 - SEEDED) * grown_share)?;
        let moved = middles(surface, &owner, seeds.len());
        if moved == seeds {
            break;
        }
        seeds = moved;
        owner = grown(surface, &seeds, &cost);
    }
    Ok(Patches {
        of_face: owner,
        count: seeds.len(),
    })
}

/// Farthest-point sampling by walk from the central face, until no face is a spacing away; a
/// face no seed reaches is infinitely far, so every shell gets one.
fn seeds(surface: &Surface, walk: &[f64], watch: Watch<'_>) -> Result<Vec<usize>, SegmentError> {
    let mut seeds = vec![central_face(surface, walk)];
    let mut dist = vec![f64::INFINITY; surface.len()];
    let mut touched = Vec::new();
    walk_from(surface, seeds[0], walk, &mut dist, &mut touched);
    let mut farthest = Farthest::of(&dist);
    let spacing = SEED_SPACING * surface.diagonal;
    let (mut longest, mut told) = (spacing, 0.0f64);
    while let Some(face) = farthest.top() {
        if dist[face].is_finite() && dist[face] <= spacing {
            break;
        }
        if seeds.len() < SEEDS_A_TELL || seeds.len().is_multiple_of(SEEDS_A_TELL) {
            // A walk reaches about its square in faces, so the time goes as the walk's log.
            if dist[face].is_finite() {
                longest = longest.max(dist[face]);
                told = told.max(1.0 - (dist[face] / spacing).ln() / (longest / spacing).ln());
            }
            reached(watch, told as f32)?;
        }
        seeds.push(face);
        touched.clear();
        walk_from(surface, face, walk, &mut dist, &mut touched);
        for &other in &touched {
            farthest.lowered(&dist, other);
        }
    }
    Ok(seeds)
}

/// Lowers `dist` by the walk from `seed` wherever that is shorter, noting each face lowered.
pub(crate) fn walk_from(
    surface: &Surface,
    seed: usize,
    cost: &[f64],
    dist: &mut [f64],
    touched: &mut Vec<usize>,
) {
    if dist[seed] <= 0.0 {
        return;
    }
    dist[seed] = 0.0;
    let mut queue = MinHeap::of(std::iter::once((0.0, seed as u64, 0)));
    // A face is lowered as it is queued, so an entry left behind by a lower one is passed over.
    while let Some((d, face, _)) = queue.pop() {
        let face = face as usize;
        if d > dist[face] {
            continue;
        }
        touched.push(face);
        for link in surface.links_of(face) {
            let next = d + cost[link.edge as usize];
            let other = link.face as usize;
            if next < dist[other] {
                dist[other] = next;
                queue.push(next, other as u64, 0);
            }
        }
    }
}

/// A step's cost: its walk and its fold, each against its mean over the surface.
fn step_costs(surface: &Surface, walk: &[f64]) -> Vec<f64> {
    let count = surface.edges.len().max(1) as f64;
    let mean_walk = walk.iter().sum::<f64>() / count;
    let mean_fold = surface
        .edges
        .iter()
        .map(super::surface::Edge::fold)
        .sum::<f64>()
        / count;
    let share = |x: f64, mean: f64| if mean > 0.0 { x / mean } else { 0.0 };
    (surface.edges.iter().zip(walk))
        .map(|(edge, walk)| {
            DISTANCE_SHARE * share(*walk, mean_walk)
                + (1.0 - DISTANCE_SHARE) * share(edge.fold(), mean_fold)
        })
        .collect()
}

/// The seed each face is cheapest to reach from; ties to the lower seed.
fn grown(surface: &Surface, seeds: &[usize], cost: &[f64]) -> Vec<u32> {
    let mut dist = vec![f64::INFINITY; surface.len()];
    let mut owner = vec![u32::MAX; surface.len()];
    let mut queue = MinHeap::default();
    for (seed, &face) in seeds.iter().enumerate() {
        dist[face] = 0.0;
        owner[face] = seed as u32;
        queue.push(0.0, face as u64, seed as u32);
    }
    while let Some((d, face, seed)) = queue.pop() {
        let face = face as usize;
        if d > dist[face] || owner[face] != seed {
            continue;
        }
        for link in surface.links_of(face) {
            let other = link.face as usize;
            let next = d + cost[link.edge as usize];
            let ties_lower =
                next.total_cmp(&dist[other]).is_eq() && seed < owner[other] && next > 0.0;
            if next < dist[other] || ties_lower {
                (dist[other], owner[other]) = (next, seed);
                queue.push(next, other as u64, seed);
            }
        }
    }
    owner
}

/// Each patch's face nearest its centre of area: the seeds moved.
fn middles(surface: &Surface, owner: &[u32], count: usize) -> Vec<usize> {
    let mut sums = vec![(core_geometry::glam::DVec3::ZERO, 0.0); count];
    for (face, patch) in owner.iter().enumerate() {
        let sum = &mut sums[*patch as usize];
        sum.0 += surface.centre[face] * surface.area[face];
        sum.1 += surface.area[face];
    }
    let mut best = vec![(f64::INFINITY, usize::MAX); count];
    for (face, patch) in owner.iter().enumerate() {
        let (sum, area) = sums[*patch as usize];
        let away = surface.centre[face].distance_squared(sum * (1.0 / area.max(f64::MIN_POSITIVE)));
        if away < best[*patch as usize].0 {
            best[*patch as usize] = (away, face);
        }
    }
    best.into_iter().map(|(_, face)| face).collect()
}
