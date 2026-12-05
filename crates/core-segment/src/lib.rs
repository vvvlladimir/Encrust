//! A model's surface painted into parts that print and glue well, seams in its folds and
//! necks, and the loops a cut follows between them; see `docs/design/segmentation.md`.

mod brush;
mod count;
mod eigen;
mod error;
mod faces;
#[cfg(test)]
mod fixtures;
mod heap;
mod loops;
mod merge;
mod order;
mod outline;
mod patches;
mod recut;
mod segmentation;
mod smooth;
mod spectral;
mod surface;
mod watch;

pub use brush::{given_away, merged};
pub use error::SegmentError;
pub use loops::{PartLoop, cut_loops};
pub use outline::{Outline, outlines};
pub use recut::{MovedCut, recut};
pub use segmentation::{PartCount, Segmentation, Segments, segment};
pub use watch::{UNWATCHED, Watch};
