//! A queue that hands out the least key first, ties to the smaller first index, then the
//! smaller second: every walk and merge here breaks ties the same way.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

struct Entry(f64, u64, u32);

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for Entry {}

impl PartialOrd for Entry {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Entry {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.0.total_cmp(&self.0))
            .then(other.1.cmp(&self.1))
            .then(other.2.cmp(&self.2))
    }
}

#[derive(Default)]
pub(crate) struct MinHeap(BinaryHeap<Entry>);

impl MinHeap {
    pub fn push(&mut self, key: f64, first: u64, second: u32) {
        self.0.push(Entry(key, first, second));
    }

    /// Every entry at once, in linear time.
    pub fn of(entries: impl Iterator<Item = (f64, u64, u32)>) -> Self {
        Self(
            entries
                .map(|(key, first, second)| Entry(key, first, second))
                .collect(),
        )
    }

    pub fn pop(&mut self) -> Option<(f64, u64, u32)> {
        self.0
            .pop()
            .map(|Entry(key, first, second)| (key, first, second))
    }
}
