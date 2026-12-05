//! The patches of each shell clustered as a whole: how alike touching patches are by four
//! views, the sum of the views' normalised Laplacians, its eigenvectors, k-means on their rows.

mod kmeans;

use std::collections::BTreeMap;

use core_geometry::glam::DVec3;
use rayon::prelude::*;

use crate::count::{Score, allot, scores, totals};
use crate::eigen::{Square, symmetric};
use crate::surface::Surface;

use kmeans::kmeans;

/// Weights of the views: centres near, border flat, touching at all, border long.
const VIEWS: [f64; 4] = [1.0, 0.8, 0.2, 0.0];
/// A shell under this share of the surface is one part at every precision.
const SMALL_SHELL: f64 = 0.005;

/// How alike two touching patches are by each view.
type Alike = [f64; 4];

/// The patches' spectrum, shell by shell, and the parts low, middle and high give.
pub(crate) struct Spectrum {
    /// The patches of each shell, ascending.
    members: Vec<Vec<usize>>,
    /// Eigenvectors of each shell's Laplacian as columns, ascending by eigenvalue.
    vectors: Vec<Square>,
    /// Parts each shell takes at low, middle and high.
    counts: [Vec<usize>; 3],
    pub totals: [usize; 3],
}

impl Spectrum {
    pub fn of(surface: &Surface, patch: &[u32], count: usize) -> Self {
        let pairs = views(surface, patch, count);
        let members = shells(&pairs, count);
        let mut area = vec![0.0; members.len()];
        let mut shell_of = vec![0; count];
        for (shell, patches) in members.iter().enumerate() {
            for &p in patches {
                shell_of[p] = shell;
            }
        }
        for (face, p) in patch.iter().enumerate() {
            area[shell_of[*p as usize]] += surface.area[face];
        }
        let solved: Vec<(Vec<f64>, Square)> = (members.par_iter())
            .map(|patches| symmetric(laplacian(patches, &pairs)))
            .collect();
        let big: Vec<usize> = (0..members.len())
            .filter(|&shell| area[shell] / surface.total_area > SMALL_SHELL)
            .collect();
        let (counts, totals) = counted(&solved, &members, &big);
        Self {
            vectors: solved.into_iter().map(|(_, vectors)| vectors).collect(),
            members,
            counts,
            totals,
        }
    }

    /// The part of every patch at `step`, 0 low to 2 high, and how many parts there are.
    pub fn parts(&self, step: usize, count: usize) -> (Vec<u32>, usize) {
        let mut of_patch = vec![0u32; count];
        let mut next = 0;
        for (shell, patches) in self.members.iter().enumerate() {
            let k = self.counts[step.min(2)][shell].min(patches.len());
            let rows: Vec<Vec<f64>> = (self.vectors[shell].iter())
                .map(|row| {
                    let length = row[..k].iter().map(|x| x * x).sum::<f64>().sqrt();
                    row[..k]
                        .iter()
                        .map(|x| if length > 0.0 { x / length } else { *x })
                        .collect()
                })
                .collect();
            for (&p, part) in patches.iter().zip(kmeans(&rows, k)) {
                of_patch[p] = (next + part) as u32;
            }
            next += k;
        }
        (of_patch, next)
    }
}

/// Parts each shell takes at each precision, and the totals; a small shell is one part, and
/// each precision only adds to the one below it, shell by shell.
fn counted(
    solved: &[(Vec<f64>, Square)],
    members: &[Vec<usize>],
    big: &[usize],
) -> ([Vec<usize>; 3], [usize; 3]) {
    let mut counts = [
        vec![1; members.len()],
        vec![1; members.len()],
        vec![1; members.len()],
    ];
    if big.is_empty() {
        return (counts, [members.len(); 3]);
    }
    let shell_scores: Vec<Vec<Score>> = (big.iter())
        .map(|&shell| scores(&solved[shell].0, members[shell].len()))
        .collect();
    let mut merged: Vec<f64> = big
        .iter()
        .flat_map(|&shell| solved[shell].0.iter().copied())
        .collect();
    merged.sort_by(f64::total_cmp);
    let total = totals(&scores(&merged, merged.len()), big.len());
    let mut now = vec![1; big.len()];
    for (step, &parts) in total.iter().enumerate() {
        now = allot(&shell_scores, &now, parts);
        for (&shell, &k) in big.iter().zip(&now) {
            counts[step][shell] = k;
        }
    }
    (counts, total)
}

/// Every pair of touching patches, lower first, and how alike each view finds them.
fn views(surface: &Surface, patch: &[u32], count: usize) -> BTreeMap<(usize, usize), Alike> {
    let mut centre = vec![(DVec3::ZERO, 0.0); count];
    let mut girth = vec![0.0; count];
    for (face, p) in patch.iter().enumerate() {
        let c = &mut centre[*p as usize];
        *c = (
            c.0 + surface.centre[face] * surface.area[face],
            c.1 + surface.area[face],
        );
        girth[*p as usize] += surface.open[face];
    }
    let mut pair: BTreeMap<(usize, usize), (f64, f64)> = BTreeMap::new();
    for edge in surface.edges.iter().filter(|edge| edge.length != 0.0) {
        let [a, b] = edge.faces.map(|face| patch[face as usize] as usize);
        if a == b {
            continue;
        }
        girth[a] += edge.length;
        girth[b] += edge.length;
        let shared = pair.entry((a.min(b), a.max(b))).or_default();
        (shared.0, shared.1) = (shared.0 + edge.length, shared.1 + edge.length * edge.fold());
    }
    let at = |p: usize| centre[p].0 * (1.0 / centre[p].1);
    let away: Vec<f64> = pair.keys().map(|&(a, b)| at(a).distance(at(b))).collect();
    let sigma = median_positive(&away);
    (pair.into_iter().zip(away))
        .map(|(((a, b), (length, fold)), d)| {
            let near = if sigma > 0.0 {
                (-d * d / (2.0 * sigma * sigma)).exp()
            } else {
                1.0
            };
            let flat = 1.0 - (fold / length * 0.5).clamp(0.0, 1.0);
            let long = (length / girth[a].min(girth[b])).clamp(0.0, 1.0);
            ((a, b), [near, flat, 1.0, long])
        })
        .collect()
}

fn median_positive(values: &[f64]) -> f64 {
    let mut known: Vec<f64> = values.iter().copied().filter(|d| *d > 0.0).collect();
    known.sort_by(f64::total_cmp);
    let n = known.len();
    match n {
        0 => 0.0,
        _ if n % 2 == 1 => known[n / 2],
        _ => f64::midpoint(known[n / 2 - 1], known[n / 2]),
    }
}

/// The patches joined through the pairs, each shell's ascending.
fn shells(pairs: &BTreeMap<(usize, usize), Alike>, count: usize) -> Vec<Vec<usize>> {
    let mut touch = vec![Vec::new(); count];
    for &(a, b) in pairs.keys() {
        touch[a].push(b);
        touch[b].push(a);
    }
    let mut shell = vec![false; count];
    let mut members = Vec::new();
    for start in 0..count {
        if shell[start] {
            continue;
        }
        shell[start] = true;
        let mut all = vec![start];
        let mut i = 0;
        while i < all.len() {
            for &q in &touch[all[i]] {
                if !shell[q] {
                    shell[q] = true;
                    all.push(q);
                }
            }
            i += 1;
        }
        all.sort_unstable();
        members.push(all);
    }
    members
}

/// `sum w_v (I - D_v^-1/2 S_v D_v^-1/2)` over the patches of one shell; a row with no
/// likeness in a view stays empty in it.
fn laplacian(members: &[usize], pairs: &BTreeMap<(usize, usize), Alike>) -> Square {
    let n = members.len();
    let at: BTreeMap<usize, usize> = members.iter().enumerate().map(|(i, p)| (*p, i)).collect();
    let inside: Vec<(usize, usize, &Alike)> = (pairs.iter())
        .filter_map(|((a, b), alike)| Some((*at.get(a)?, *at.get(b)?, alike)))
        .collect();
    let sum: f64 = VIEWS.iter().sum();
    let mut l = vec![vec![0.0; n]; n];
    for (view, weight) in VIEWS.iter().enumerate() {
        let mut degree = vec![0.0; n];
        for &(i, j, alike) in &inside {
            degree[i] += alike[view];
            degree[j] += alike[view];
        }
        for i in (0..n).filter(|i| degree[*i] > 0.0) {
            l[i][i] += weight / sum;
        }
        for &(i, j, alike) in inside
            .iter()
            .filter(|(i, j, _)| degree[*i] > 0.0 && degree[*j] > 0.0)
        {
            let x = weight / sum * alike[view] / (degree[i] * degree[j]).sqrt();
            l[i][j] -= x;
            l[j][i] -= x;
        }
    }
    l
}
