//! One band round a border relabelled by alpha-expansion (Boykov, Veksler, Zabih 2001): a
//! face pays to leave its part the deeper it lies, a seam pays for its length.

use core_geometry::FastMap;

use super::maxflow::Flow;
use crate::surface::Surface;

/// Rounds over every label at most; each round only lowers the energy.
const MOST_ROUNDS: usize = 20;
/// An arc no cut takes: a face already on the label being expanded stays on it.
const NEVER_CUT: f64 = 1e30;

/// The faces of one band, what moving each costs, and the seams it may draw.
pub(super) struct Band {
    /// The part each face is on now.
    start: Vec<u32>,
    /// What each face pays to leave its part.
    moved: Vec<f64>,
    /// Each pair of band faces sharing an edge, and the seam cost of that edge.
    pairs: Vec<(usize, usize, f64)>,
    /// Each face's neighbours outside the band: their part, and the seam cost to them.
    fixed: Vec<Vec<(u32, f64)>>,
    /// Every part in the band or beside it, ascending.
    names: Vec<u32>,
}

impl Band {
    pub fn new(
        surface: &Surface,
        label: &[u32],
        faces: &[usize],
        seam: impl Fn(f64) -> f64,
        moved: impl Fn(usize) -> f64,
    ) -> Self {
        let at: FastMap<usize, usize> = faces.iter().enumerate().map(|(i, &f)| (f, i)).collect();
        let mut names: Vec<u32> = faces.iter().map(|&f| label[f]).collect();
        let (mut pairs, mut fixed) = (Vec::new(), vec![Vec::new(); faces.len()]);
        for (i, &face) in faces.iter().enumerate() {
            for link in surface.links_of(face) {
                let edge = &surface.edges[link.edge as usize];
                let other = link.face as usize;
                match at.get(&other) {
                    Some(&j) if i < j => pairs.push((i, j, seam(edge.length))),
                    Some(_) => {}
                    None => {
                        fixed[i].push((label[other], seam(edge.length)));
                        names.push(label[other]);
                    }
                }
            }
        }
        names.sort_unstable();
        names.dedup();
        Self {
            start: faces.iter().map(|&f| label[f]).collect(),
            moved: faces.iter().map(|&f| moved(f)).collect(),
            pairs,
            fixed,
            names,
        }
    }

    fn unary(&self, i: usize, to: u32) -> f64 {
        let own = if self.start[i] == to {
            0.0
        } else {
            self.moved[i]
        };
        own + self.fixed[i]
            .iter()
            .filter(|(l, _)| *l != to)
            .map(|(_, w)| w)
            .sum::<f64>()
    }

    fn energy(&self, labels: &[u32]) -> f64 {
        (0..labels.len())
            .map(|i| self.unary(i, labels[i]))
            .sum::<f64>()
            + (self.pairs.iter())
                .filter(|(i, j, _)| labels[*i] != labels[*j])
                .map(|(_, _, w)| w)
                .sum::<f64>()
    }

    /// The new part of each face, in the order of the band's faces.
    pub fn redrawn(&self) -> Vec<u32> {
        let mut now = self.start.clone();
        if self.names.len() < 2 {
            return now;
        }
        let mut best = self.energy(&now);
        for _ in 0..MOST_ROUNDS {
            let before = best;
            for &alpha in &self.names {
                let next = self.expanded(&now, alpha);
                let energy = self.energy(&next);
                if energy < best - 1e-12 * best.max(1e-12) {
                    (best, now) = (energy, next);
                }
            }
            if best >= before {
                break;
            }
        }
        now
    }

    /// The best move that only puts faces onto `alpha`, by a least cut: a face on the source's
    /// side keeps its part.
    fn expanded(&self, now: &[u32], alpha: u32) -> Vec<u32> {
        let n = now.len();
        let mut flow = Flow::new(n);
        for (i, &label) in now.iter().enumerate() {
            let stays = if label == alpha { NEVER_CUT } else { 0.0 };
            flow.terminal(i, self.unary(i, alpha), stays + self.unary(i, label));
        }
        for &(i, j, w) in &self.pairs {
            if now[i] == now[j] {
                if now[i] != alpha {
                    flow.arc(i, j, w, w);
                }
                continue;
            }
            // Two faces apart now: an extra node holds what each pays for the seam between.
            let between = flow.node();
            let pay = |label: u32| if label == alpha { 0.0 } else { w };
            flow.arc(i, between, pay(now[i]), pay(now[i]));
            flow.arc(j, between, pay(now[j]), pay(now[j]));
            flow.terminal(between, 0.0, w);
        }
        let side = flow.source_side();
        (0..n)
            .map(|i| if side[i] { now[i] } else { alpha })
            .collect()
    }
}
