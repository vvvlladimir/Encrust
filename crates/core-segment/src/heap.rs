//! A queue that hands out the least key first, ties to the smaller first index, then the
//! smaller second: every walk and merge here breaks ties the same way.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

/// Bits of `key` that sort as `f64::total_cmp` does.
fn ordered(key: f64) -> u64 {
    let bits = key.to_bits();
    if bits >> 63 == 1 {
        !bits
    } else {
        bits | 1 << 63
    }
}

fn unordered(bits: u64) -> f64 {
    f64::from_bits(if bits >> 63 == 1 {
        bits & !(1 << 63)
    } else {
        !bits
    })
}

#[derive(Default)]
pub(crate) struct MinHeap(BinaryHeap<Reverse<(u64, u64, u32)>>);

impl MinHeap {
    pub fn push(&mut self, key: f64, first: u64, second: u32) {
        self.0.push(Reverse((ordered(key), first, second)));
    }

    /// Every entry at once, in linear time.
    pub fn of(entries: impl Iterator<Item = (f64, u64, u32)>) -> Self {
        Self(
            entries
                .map(|(key, first, second)| Reverse((ordered(key), first, second)))
                .collect(),
        )
    }

    pub fn pop(&mut self) -> Option<(f64, u64, u32)> {
        let Reverse((key, first, second)) = self.0.pop()?;
        Some((unordered(key), first, second))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_come_out_as_total_order_puts_them_ties_to_the_smaller_index() {
        let keys = [3.5, -0.0, 0.0, -2.0, f64::INFINITY, 1e-300, -1e-300, 3.5];
        let mut heap = MinHeap::of(
            keys.iter()
                .enumerate()
                .map(|(at, key)| (*key, at as u64, 0)),
        );
        let mut expected: Vec<(f64, u64)> = keys
            .iter()
            .enumerate()
            .map(|(at, key)| (*key, at as u64))
            .collect();
        expected.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (key, at) in expected {
            let (popped, first, _) = heap.pop().expect("as many out as in");
            assert_eq!((popped.to_bits(), first), (key.to_bits(), at));
        }
        assert!(heap.pop().is_none());
    }
}
