//! A model's surface painted into parts that print and glue well, seams in its folds and
//! necks, and the loops a cut follows between them; see `docs/design/segmentation.md`.

mod cheapest;
mod error;
mod faces;
#[cfg(test)]
mod fixtures;
mod loops;
mod order;
mod patches;
mod thickness;
mod tree;

pub use error::SegmentError;
pub use loops::{PartLoop, cut_loops};
pub use tree::{MergeTree, Segments, merge_tree};
