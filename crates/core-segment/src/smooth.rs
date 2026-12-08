//! Borders redrawn inside a band round them, each band on its own: alpha-expansion over the
//! band's faces makes a seam shorter where moving it costs little, then `mend` keeps each part
//! in as many pieces as it had.

mod expansion;
mod maxflow;
mod mend;

use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

use rayon::prelude::*;

use crate::error::SegmentError;
use crate::heap::MinHeap;
use crate::surface::Surface;
use crate::watch::{Watch, reached};

use expansion::Band;
use mend::mend;

/// Half the width of the band round a border, as a share of the model's diagonal.
const BAND: f64 = 0.02;
/// What a seam costs against moving faces off their part: its whole length costs this.
const SEAM_WEIGHT: f64 = 6.0;

/// `label` with every border smoothed inside its band, told to `watch` by the faces of the
/// bands done; [`SegmentError::GivenUp`] where it says so.
pub(crate) fn smoothed(
    surface: &Surface,
    label: &[u32],
    watch: Watch<'_>,
) -> Result<Vec<u32>, SegmentError> {
    let costs = Costs::of(surface, label);
    let bands = bands(surface, &costs.in_band);
    let done = AtomicUsize::new(0);
    let redrawn: Vec<Vec<u32>> = (bands.par_iter())
        .map(|faces| {
            reached(watch, done.load(Relaxed) as f32 / costs.banded as f32)?;
            let seam = |length: f64| costs.seam(length);
            let moved = |face: usize| costs.moved(surface, face);
            let redrawn = Band::new(surface, label, faces, seam, moved).redrawn();
            let so_far = done.fetch_add(faces.len(), Relaxed) + faces.len();
            reached(watch, so_far as f32 / costs.banded as f32)?;
            Ok(redrawn)
        })
        .collect::<Result<_, SegmentError>>()?;
    let mut out = label.to_vec();
    for (faces, labels) in bands.iter().zip(redrawn) {
        for (&face, new) in faces.iter().zip(labels) {
            out[face] = new;
        }
    }
    Ok(mend(surface, label, out))
}

/// What moving a face off its part and drawing a seam cost, read off the bands round borders.
struct Costs {
    /// How deep into its band each face lies, by its corners' walks from a border.
    depth: Vec<f64>,
    in_band: Vec<bool>,
    /// Faces in any band, at least one.
    banded: f64,
    mean_depth: f64,
    /// Every edge's length together.
    whole: f64,
}

impl Costs {
    fn of(surface: &Surface, label: &[u32]) -> Self {
        let cap = BAND * surface.diagonal;
        let from_border = distance_from_borders(surface, label, cap);
        let depth: Vec<f64> = (surface.faces.par_iter())
            .map(|face| {
                face.iter()
                    .map(|&p| from_border[p as usize].min(cap))
                    .sum::<f64>()
                    / 3.0
            })
            .collect();
        let in_band: Vec<bool> = (surface.faces.par_iter())
            .map(|face| face.iter().any(|&p| from_border[p as usize] < cap))
            .collect();
        let banded = in_band.iter().filter(|b| **b).count().max(1) as f64;
        let mean_depth = (0..label.len())
            .filter(|&f| in_band[f])
            .map(|f| depth[f])
            .sum::<f64>()
            / banded;
        let whole = (surface.edges.iter().map(|edge| edge.length))
            .sum::<f64>()
            .max(f64::MIN_POSITIVE);
        Self {
            depth,
            in_band,
            banded,
            mean_depth,
            whole,
        }
    }

    fn seam(&self, length: f64) -> f64 {
        SEAM_WEIGHT * length / self.whole
    }

    fn moved(&self, surface: &Surface, face: usize) -> f64 {
        if self.mean_depth <= 0.0 {
            0.0
        } else {
            surface.area[face] / surface.total_area * self.depth[face] / self.mean_depth
        }
    }
}

/// The walk along edges from the nearest corner on a border to every corner, up to `cap`.
fn distance_from_borders(surface: &Surface, label: &[u32], cap: f64) -> Vec<f64> {
    let corners = surface.vertices.len();
    let mut first = vec![0usize; corners + 1];
    for face in &surface.faces {
        for &p in face {
            first[p as usize + 1] += 2;
        }
    }
    for p in 0..corners {
        first[p + 1] += first[p];
    }
    let mut next = first.clone();
    let mut around = vec![0u32; first[corners]];
    for face in &surface.faces {
        for k in 0..3 {
            let (a, b) = (face[k] as usize, face[(k + 1) % 3] as usize);
            (around[next[a]], around[next[b]]) = (b as u32, a as u32);
            (next[a], next[b]) = (next[a] + 1, next[b] + 1);
        }
    }
    let mut queue = MinHeap::default();
    for edge in surface
        .edges
        .iter()
        .filter(|e| label[e.faces[0] as usize] != label[e.faces[1] as usize])
    {
        let [f, g] = edge.faces.map(|face| surface.faces[face as usize]);
        for &p in f.iter().filter(|p| g.contains(p)) {
            queue.push(0.0, u64::from(p), 0);
        }
    }
    let mut dist = vec![f64::INFINITY; corners];
    while let Some((d, p, _)) = queue.pop() {
        let p = p as usize;
        if d >= dist[p] || d > cap {
            continue;
        }
        dist[p] = d;
        for &q in &around[first[p]..first[p + 1]] {
            let step = surface.vertices[q as usize].distance(surface.vertices[p]);
            queue.push(d + step, u64::from(q), 0);
        }
    }
    dist
}

/// The connected runs of faces in the band, each its faces in the order reached.
fn bands(surface: &Surface, in_band: &[bool]) -> Vec<Vec<usize>> {
    let mut seen = vec![false; in_band.len()];
    let mut all = Vec::new();
    for start in (0..in_band.len()).filter(|f| in_band[*f]) {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut band = vec![start];
        let mut i = 0;
        while i < band.len() {
            for link in surface.links_of(band[i]) {
                let other = link.face as usize;
                if in_band[other] && !seen[other] {
                    seen[other] = true;
                    band.push(other);
                }
            }
            i += 1;
        }
        all.push(band);
    }
    all
}
