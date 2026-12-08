//! Patches joined two at a time, the cheapest border first: a fold in costs most, a short
//! border against the smaller side's girth more, a ragged result more, a join to a small patch
//! less.

use std::collections::BTreeMap;

use core_geometry::Components;

use crate::heap::MinHeap;
use crate::surface::Surface;

/// The weights of one pass of joining, and the area under which a patch counts as small.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Weights {
    pub neck: f64,
    pub small: f64,
    /// Share of the surface under which a patch is cheaper to join.
    pub small_below: f64,
    pub compact: f64,
}

/// The first pass: down to a share of the patches, folds deciding.
pub(crate) const FIRST: Weights = Weights {
    neck: 0.1,
    small: 0.1,
    small_below: 0.02,
    compact: COMPACT,
};
/// The second pass: while a shell has a patch too small, small patches going first.
pub(crate) const SECOND: Weights = Weights {
    neck: 0.5,
    small: 2.0,
    small_below: 0.005,
    compact: COMPACT,
};
/// What a joined patch's girth squared over `4π` its area costs, so smooth regions grow evenly
/// rather than one swallowing the rest (docs/design/segmentation.md, "Joining").
const COMPACT: f64 = 0.05;
/// Share of the patches the first pass keeps.
pub(crate) const FIRST_KEEPS: f64 = 0.05;
/// Share of the surface the second pass joins every patch of a shell up to.
pub(crate) const SECOND_LEAST: f64 = 0.002;

/// When a pass stops joining.
#[derive(Clone, Copy)]
pub(crate) enum Stop {
    /// When this share of the patches is left.
    Share(f64),
    /// When every shell's smallest patch holds more than this share of the surface.
    Smallest(f64),
}

/// Length and length times fold of the border two patches share.
type Border = (f64, f64);

struct Merging<'s> {
    surface: &'s Surface,
    weights: Weights,
    area: Vec<f64>,
    girth: Vec<f64>,
    border: Vec<BTreeMap<usize, Border>>,
    shell: Vec<usize>,
    alive: Vec<bool>,
    version: Vec<usize>,
    root: Vec<usize>,
    left_in: Vec<usize>,
    by_area: Vec<MinHeap>,
    offers: MinHeap,
    /// What each offer joined: its two patches and their versions then.
    book: Vec<[usize; 4]>,
}

/// `patch` joined by one pass; the new patch of every face and how many there are.
pub(crate) fn merged(
    surface: &Surface,
    patch: &[u32],
    count: usize,
    weights: Weights,
    stop: Stop,
) -> (Vec<u32>, usize) {
    let mut merging = Merging::new(surface, patch, count, weights);
    let target = match stop {
        Stop::Share(share) => ((share * count as f64) as usize).max(1),
        Stop::Smallest(_) => 0,
    };
    let mut left = count;
    while let Some((_, _, id)) = merging.offers.pop() {
        let [a, b, va, vb] = merging.book[id as usize];
        if !merging.alive[a]
            || !merging.alive[b]
            || merging.version[a] != va
            || merging.version[b] != vb
        {
            continue;
        }
        match stop {
            Stop::Share(_) if left <= target => break,
            Stop::Smallest(least) if !merging.shell_too_small(a, least) => continue,
            _ => {}
        }
        merging.join(a, b);
        left -= 1;
    }
    let top = merging.tops();
    let tops: Vec<u32> = patch.iter().map(|p| top[*p as usize] as u32).collect();
    compact(&tops)
}

impl<'s> Merging<'s> {
    fn new(surface: &'s Surface, patch: &[u32], count: usize, weights: Weights) -> Self {
        let (mut area, mut girth) = (vec![0.0; count], vec![0.0; count]);
        for (face, p) in patch.iter().enumerate() {
            area[*p as usize] += surface.area[face];
            girth[*p as usize] += surface.open[face];
        }
        let mut border: Vec<BTreeMap<usize, Border>> = vec![BTreeMap::new(); count];
        for edge in surface.edges.iter().filter(|edge| edge.length != 0.0) {
            let [a, b] = edge.faces.map(|face| patch[face as usize] as usize);
            for (x, y) in [(a, b), (b, a)].into_iter().filter(|_| a != b) {
                girth[x] += edge.length;
                let shared = border[x].entry(y).or_default();
                (shared.0, shared.1) =
                    (shared.0 + edge.length, shared.1 + edge.fold() * edge.length);
            }
        }
        let pairs =
            (border.iter().enumerate()).flat_map(|(a, near)| near.keys().map(move |b| (a, *b)));
        let (shell, shells) = shells(count, pairs);
        let shell: Vec<usize> = shell.into_iter().map(|at| at as usize).collect();
        let mut merging = Self {
            surface,
            weights,
            by_area: (0..shells).map(|_| MinHeap::default()).collect(),
            left_in: vec![0; shells],
            area,
            girth,
            border,
            shell,
            alive: vec![true; count],
            version: vec![0; count],
            root: (0..count).collect(),
            offers: MinHeap::default(),
            book: Vec::new(),
        };
        merging.offer_all(count);
        merging
    }

    fn offer_all(&mut self, count: usize) {
        for p in 0..count {
            self.by_area[self.shell[p]].push(self.area[p], p as u64, 0);
            self.left_in[self.shell[p]] += 1;
        }
        for a in 0..count {
            let later: Vec<usize> = self.border[a].range(a + 1..).map(|(b, _)| *b).collect();
            for b in later {
                self.offer(a, b);
            }
        }
    }

    fn offer(&mut self, a: usize, b: usize) {
        let (a, b) = (a.min(b), a.max(b));
        let count = self.area.len() as u64;
        self.offers.push(
            self.cost(a, b),
            a as u64 * count + b as u64,
            self.book.len() as u32,
        );
        self.book.push([a, b, self.version[a], self.version[b]]);
    }

    fn cost(&self, a: usize, b: usize) -> f64 {
        let (length, fold) = self.border[a][&b];
        let w = self.weights;
        let neck = 1.0 - (length / self.girth[a].min(self.girth[b])).clamp(0.0, 1.0);
        let small =
            (self.area[a].min(self.area[b]) / (self.surface.total_area * w.small_below)).min(1.0);
        let girth = (self.girth[a] + self.girth[b] - 2.0 * length).max(0.0);
        let area = (self.area[a] + self.area[b]).max(f64::MIN_POSITIVE);
        let ragged = girth * girth / (4.0 * std::f64::consts::PI * area);
        fold / length + w.neck * neck + w.small * small + w.compact * ragged
    }

    /// Whether the shell of `patch` has two patches or more and its smallest is within `least`.
    fn shell_too_small(&mut self, patch: usize, least: f64) -> bool {
        let shell = self.shell[patch];
        let smallest = loop {
            let Some((area, p, v)) = self.by_area[shell].pop() else {
                break f64::INFINITY;
            };
            if self.alive[p as usize] && self.version[p as usize] == v as usize {
                self.by_area[shell].push(area, p, v);
                break area;
            }
        };
        self.left_in[shell] >= 2 && smallest <= least * self.surface.total_area
    }

    fn join(&mut self, a: usize, b: usize) {
        let (length, _) = self.border[a][&b];
        self.area[a] += self.area[b];
        self.girth[a] = (self.girth[a] + self.girth[b] - 2.0 * length).max(0.0);
        (self.alive[b], self.root[b]) = (false, a);
        self.left_in[self.shell[a]] -= 1;
        self.version[a] += 1;
        self.by_area[self.shell[a]].push(self.area[a], a as u64, self.version[a] as u32);
        self.border[a].remove(&b);
        for (c, (length, fold)) in std::mem::take(&mut self.border[b]) {
            self.border[c].remove(&b);
            if c == a {
                continue;
            }
            for (p, q) in [(a, c), (c, a)] {
                let shared = self.border[p].entry(q).or_default();
                (shared.0, shared.1) = (shared.0 + length, shared.1 + fold);
            }
        }
        let around: Vec<usize> = self.border[a].keys().copied().collect();
        for c in around {
            self.offer(a, c);
        }
    }

    /// The patch each patch was joined into, every chain walked once.
    fn tops(mut self) -> Vec<usize> {
        for patch in 0..self.root.len() {
            let mut top = patch;
            while self.root[top] != top {
                top = self.root[top];
            }
            let mut at = patch;
            while at != top {
                let next = self.root[at];
                self.root[at] = top;
                at = next;
            }
        }
        self.root
    }
}

/// The shell each of `count` patches is in, joined through `pairs`, numbered in the order of
/// each shell's first patch, and how many shells there are.
pub(crate) fn shells(
    count: usize,
    pairs: impl Iterator<Item = (usize, usize)>,
) -> (Vec<u32>, usize) {
    let mut joined = Components::new(count);
    for (a, b) in pairs {
        joined.union(a as u32, b as u32);
    }
    joined.labels()
}

/// Labels renumbered from 0 in the order they first appear.
pub(crate) fn compact(labels: &[u32]) -> (Vec<u32>, usize) {
    let mut name: BTreeMap<u32, u32> = BTreeMap::new();
    for &label in labels {
        let next = name.len() as u32;
        name.entry(label).or_insert(next);
    }
    (labels.iter().map(|label| name[label]).collect(), name.len())
}
