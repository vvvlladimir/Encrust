//! The face farthest from every seed, kept by a tournament over the faces: a lowered distance
//! replays its own path to the top, and the tree never grows.

const NONE: u32 = u32::MAX;

pub(super) struct Farthest {
    /// Leaves from `leaves` on, one a face; each inner node holds the winner below it.
    winner: Vec<u32>,
    leaves: usize,
}

/// Whether face `a` beats face `b`: farther, then the lower face.
fn beats(dist: &[f64], a: u32, b: u32) -> bool {
    if b == NONE {
        return a != NONE;
    }
    a != NONE
        && (dist[a as usize] > dist[b as usize] || (dist[a as usize] == dist[b as usize] && a < b))
}

impl Farthest {
    pub fn of(dist: &[f64]) -> Self {
        let leaves = dist.len().next_power_of_two().max(1);
        let mut winner = vec![NONE; 2 * leaves];
        for face in 0..dist.len() {
            winner[leaves + face] = face as u32;
        }
        let mut tree = Self { winner, leaves };
        for node in (1..leaves).rev() {
            tree.play(dist, node);
        }
        tree
    }

    fn play(&mut self, dist: &[f64], node: usize) {
        let (a, b) = (self.winner[2 * node], self.winner[2 * node + 1]);
        self.winner[node] = if beats(dist, b, a) { b } else { a };
    }

    /// Replays the way from `face` to the top after its distance changed.
    pub fn lowered(&mut self, dist: &[f64], face: usize) {
        let mut node = (self.leaves + face) / 2;
        while node >= 1 {
            self.play(dist, node);
            node /= 2;
        }
    }

    pub fn top(&self) -> Option<usize> {
        let top = self.winner[1.min(self.winner.len() - 1)];
        (top != NONE).then_some(top as usize)
    }
}
