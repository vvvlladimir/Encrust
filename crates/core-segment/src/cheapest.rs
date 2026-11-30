//! An entry of a queue that pops the cheapest first, then the lowest item where costs tie.

use std::cmp::Ordering;

use core_geometry::Scalar;

#[derive(Debug, Clone, Copy)]
pub(crate) struct Cheapest<T> {
    pub cost: Scalar,
    pub item: T,
}

impl<T: Ord> PartialEq for Cheapest<T> {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl<T: Ord> Eq for Cheapest<T> {}

impl<T: Ord> PartialOrd for Cheapest<T> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl<T: Ord> Ord for Cheapest<T> {
    fn cmp(&self, other: &Self) -> Ordering {
        (other.cost.total_cmp(&self.cost)).then_with(|| other.item.cmp(&self.item))
    }
}
