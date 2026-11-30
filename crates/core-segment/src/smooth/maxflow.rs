//! The Boykov–Kolmogorov maximum flow (IEEE PAMI 26(9), 2004): a search tree grown from each
//! terminal, reused between augmentations; orphans re-adopted by distance and timestamp.

use std::collections::VecDeque;

/// Capacity at or below which an arc or a terminal link counts as full.
const LEAST: f64 = 1e-15;
const NONE: u32 = u32::MAX;
/// A node's parent: none, a terminal, or lost.
const FREE: u32 = u32::MAX;
const TERMINAL: u32 = u32::MAX - 1;
const ORPHAN: u32 = u32::MAX - 2;

pub(crate) struct Flow {
    first: Vec<u32>,
    /// Room left to the source where above nought, to the sink where below.
    terminal: Vec<f64>,
    next: Vec<u32>,
    head: Vec<u32>,
    room: Vec<f64>,
    parent: Vec<u32>,
    sink_side: Vec<bool>,
    stamp: Vec<u64>,
    depth: Vec<u32>,
    active: Vec<bool>,
    queue: VecDeque<u32>,
    orphans: VecDeque<u32>,
    time: u64,
}

fn sister(arc: u32) -> u32 {
    arc ^ 1
}

impl Flow {
    pub fn new(nodes: usize) -> Self {
        Self {
            first: vec![NONE; nodes],
            terminal: vec![0.0; nodes],
            next: Vec::new(),
            head: Vec::new(),
            room: Vec::new(),
            parent: Vec::new(),
            sink_side: Vec::new(),
            stamp: Vec::new(),
            depth: Vec::new(),
            active: Vec::new(),
            queue: VecDeque::new(),
            orphans: VecDeque::new(),
            time: 0,
        }
    }

    pub fn node(&mut self) -> usize {
        self.first.push(NONE);
        self.terminal.push(0.0);
        self.first.len() - 1
    }

    /// Links `node` to the source with `from_source` and to the sink with `to_sink`.
    pub fn terminal(&mut self, node: usize, from_source: f64, to_sink: f64) {
        self.terminal[node] += from_source - to_sink;
    }

    /// An arc `a -> b` of capacity `there` and its reverse of `back`; none where both are nought.
    pub fn arc(&mut self, a: usize, b: usize, there: f64, back: f64) {
        if there <= 0.0 && back <= 0.0 {
            return;
        }
        for (from, to, room) in [(a, b, there), (b, a, back)] {
            self.next.push(self.first[from]);
            self.first[from] = self.head.len() as u32;
            self.head.push(to as u32);
            self.room.push(room);
        }
    }

    /// Which nodes stay on the source's side of the least cut: those the source still reaches.
    pub fn source_side(mut self) -> Vec<bool> {
        self.start();
        let mut current: Option<usize> = None;
        loop {
            if let Some(node) = current {
                self.active[node] = false;
            }
            let node = match current.take() {
                Some(node) if self.parent[node] != FREE => Some(node),
                _ => self.next_active(),
            };
            let Some(node) = node else { break };
            let meeting = self.grow(node);
            self.time += 1;
            if let Some(arc) = meeting {
                self.active[node] = true;
                current = Some(node);
                self.augment(arc);
                self.adopt();
            }
        }
        (0..self.first.len())
            .map(|node| self.parent[node] != FREE && !self.sink_side[node])
            .collect()
    }

    fn start(&mut self) {
        let n = self.first.len();
        (self.parent, self.sink_side) = (vec![FREE; n], vec![false; n]);
        (self.stamp, self.depth, self.active) = (vec![0; n], vec![0; n], vec![false; n]);
        for node in 0..n {
            if self.terminal[node].abs() > LEAST {
                self.parent[node] = TERMINAL;
                self.sink_side[node] = self.terminal[node] < 0.0;
                self.depth[node] = 1;
                self.set_active(node);
            }
        }
    }

    fn set_active(&mut self, node: usize) {
        if !self.active[node] {
            self.active[node] = true;
            self.queue.push_back(node as u32);
        }
    }

    fn next_active(&mut self) -> Option<usize> {
        while let Some(node) = self.queue.pop_front() {
            let node = node as usize;
            self.active[node] = false;
            if self.parent[node] != FREE {
                return Some(node);
            }
        }
        None
    }

    /// Room on an arc in the direction its tree grows: out of a source-tree node, into a
    /// sink-tree node.
    fn room_from(&self, node: usize, arc: u32) -> f64 {
        if self.sink_side[node] {
            self.room[sister(arc) as usize]
        } else {
            self.room[arc as usize]
        }
    }

    /// Grows `node`'s tree by its neighbours; the arc from the source tree to the sink tree
    /// where the two trees meet.
    fn grow(&mut self, node: usize) -> Option<u32> {
        let sink = self.sink_side[node];
        let mut arc = self.first[node];
        while arc != NONE {
            if self.room_from(node, arc) > LEAST {
                let other = self.head[arc as usize] as usize;
                if self.parent[other] == FREE {
                    self.sink_side[other] = sink;
                    self.take_parent(other, sister(arc), node);
                    self.set_active(other);
                } else if self.sink_side[other] != sink {
                    return Some(if sink { sister(arc) } else { arc });
                } else if self.stamp[other] <= self.stamp[node]
                    && self.depth[other] > self.depth[node]
                {
                    self.take_parent(other, sister(arc), node);
                }
            }
            arc = self.next[arc as usize];
        }
        None
    }

    fn take_parent(&mut self, node: usize, arc: u32, from: usize) {
        self.parent[node] = arc;
        self.stamp[node] = self.stamp[from];
        self.depth[node] = self.depth[from] + 1;
    }

    /// Pushes the bottleneck along the path through `middle`, orphaning nodes whose link to
    /// their parent fills.
    fn augment(&mut self, middle: u32) {
        let mut push = self.room[middle as usize];
        let source_end = self.head[sister(middle) as usize] as usize;
        let sink_end = self.head[middle as usize] as usize;
        let (root, least) = self.path_room(source_end, false);
        push = push.min(least).min(self.terminal[root]);
        let (root, least) = self.path_room(sink_end, true);
        push = push.min(least).min(-self.terminal[root]);
        self.room[sister(middle) as usize] += push;
        self.room[middle as usize] -= push;
        self.push_path(source_end, push, false);
        self.push_path(sink_end, push, true);
    }

    /// The terminal end of the path up from `node`, and the least room on the way.
    fn path_room(&self, mut node: usize, sink: bool) -> (usize, f64) {
        let mut least = f64::INFINITY;
        loop {
            let arc = self.parent[node];
            if arc == TERMINAL {
                return (node, least);
            }
            let flowing = if sink { arc } else { sister(arc) };
            least = least.min(self.room[flowing as usize]);
            node = self.head[arc as usize] as usize;
        }
    }

    fn push_path(&mut self, mut node: usize, push: f64, sink: bool) {
        loop {
            let arc = self.parent[node];
            if arc == TERMINAL {
                break;
            }
            let flowing = if sink { arc } else { sister(arc) };
            self.room[flowing as usize] -= push;
            self.room[sister(flowing) as usize] += push;
            let parent = self.head[arc as usize] as usize;
            if self.room[flowing as usize] <= LEAST {
                self.orphan_front(node);
            }
            node = parent;
        }
        self.terminal[node] += if sink { push } else { -push };
        if self.terminal[node].abs() <= LEAST || (self.terminal[node] < 0.0) != sink {
            self.orphan_front(node);
        }
    }

    fn orphan_front(&mut self, node: usize) {
        self.parent[node] = ORPHAN;
        self.orphans.push_front(node as u32);
    }

    fn adopt(&mut self) {
        while let Some(node) = self.orphans.pop_front() {
            self.adopt_one(node as usize);
        }
    }

    /// A new parent for `node` in its own tree, the one nearest a terminal; or none, and then
    /// `node` is free and its children orphans.
    fn adopt_one(&mut self, node: usize) {
        let sink = self.sink_side[node];
        let mut best: Option<(u32, u32)> = None;
        let mut arc = self.first[node];
        while arc != NONE {
            let other = self.head[arc as usize] as usize;
            let toward = if sink {
                self.room[arc as usize]
            } else {
                self.room[sister(arc) as usize]
            };
            if toward > LEAST && self.sink_side[other] == sink && self.parent[other] != FREE {
                if let Some(depth) = self.rooted_depth(other) {
                    if best.is_none_or(|(_, least)| depth < least) {
                        best = Some((arc, depth));
                    }
                }
            }
            arc = self.next[arc as usize];
        }
        match best {
            Some((arc, depth)) => {
                self.parent[node] = arc;
                (self.stamp[node], self.depth[node]) = (self.time, depth + 1);
            }
            None => self.free(node),
        }
    }

    /// How far `node` is from its terminal through its parents, marking the way; `None` where
    /// the way leads to an orphan.
    fn rooted_depth(&mut self, start: usize) -> Option<u32> {
        let mut depth = 0u32;
        let mut node = start;
        loop {
            if self.stamp[node] == self.time {
                depth += self.depth[node];
                break;
            }
            let arc = self.parent[node];
            depth += 1;
            if arc == TERMINAL {
                (self.stamp[node], self.depth[node]) = (self.time, 1);
                break;
            }
            if arc == ORPHAN {
                return None;
            }
            node = self.head[arc as usize] as usize;
        }
        let (found, mut left) = (depth, depth);
        let mut node = start;
        while self.stamp[node] != self.time {
            (self.stamp[node], self.depth[node]) = (self.time, left);
            left -= 1;
            node = self.head[self.parent[node] as usize] as usize;
        }
        Some(found)
    }

    fn free(&mut self, node: usize) {
        let sink = self.sink_side[node];
        let mut arc = self.first[node];
        while arc != NONE {
            let other = self.head[arc as usize] as usize;
            if self.sink_side[other] == sink && self.parent[other] != FREE {
                let toward = if sink {
                    self.room[arc as usize]
                } else {
                    self.room[sister(arc) as usize]
                };
                if toward > LEAST {
                    self.set_active(other);
                }
                let parent = self.parent[other];
                if parent != TERMINAL
                    && parent != ORPHAN
                    && self.head[parent as usize] as usize == node
                {
                    self.parent[other] = ORPHAN;
                    self.orphans.push_back(other as u32);
                }
            }
            arc = self.next[arc as usize];
        }
        self.parent[node] = FREE;
    }
}

#[cfg(test)]
mod tests {
    use super::Flow;

    #[test]
    fn the_cut_carries_the_whole_flow() {
        // Node 0 is fed 3 + 2 from the source, node 3 drains 2 + 4 to the sink.
        let arcs = [
            (0, 1, 3.0),
            (0, 2, 2.0),
            (1, 2, 1.0),
            (1, 3, 2.0),
            (2, 3, 4.0),
        ];
        let mut flow = Flow::new(4);
        flow.terminal(0, 1e9, 0.0);
        flow.terminal(3, 0.0, 1e9);
        for (a, b, capacity) in arcs {
            flow.arc(a, b, capacity, 0.0);
        }
        let side = flow.source_side();
        let cut: f64 = (arcs.iter())
            .filter(|(a, b, _)| side[*a] && !side[*b])
            .map(|arc| arc.2)
            .sum();
        assert_eq!(cut, 5.0, "the most that flows from 0 to 3");
    }

    #[test]
    fn the_source_side_is_what_the_source_still_reaches() {
        // 0 -> 1 is the bottleneck: 1 is fed through it and drained, so only 0 stays.
        let mut flow = Flow::new(3);
        flow.terminal(0, 5.0, 0.0);
        flow.terminal(2, 0.0, 9.0);
        flow.arc(0, 1, 1.0, 0.0);
        flow.arc(1, 2, 7.0, 0.0);
        assert_eq!(flow.source_side(), [true, false, false]);
    }
}
