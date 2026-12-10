//! The cuts as the history keeps them.

use super::{Cuts, PartCut};

/// The cuts as they stood.
#[derive(Debug, Clone, PartialEq)]
pub struct CutsKept {
    found: Vec<PartCut>,
    found_for: Option<u64>,
    keep_for: Option<u64>,
    drawn: Vec<PartCut>,
    drawing: bool,
}

impl Cuts {
    pub(in crate::cut::parts) fn keep(&self) -> CutsKept {
        CutsKept {
            found: self.found.clone(),
            found_for: self.found_for,
            keep_for: self.keep_for,
            drawn: self.drawn.clone(),
            drawing: self.drawing,
        }
    }

    /// Puts `kept` back; what was being found, walked or painted for the cuts here is dropped.
    pub(in crate::cut::parts) fn put_back(&mut self, kept: CutsKept) {
        let count = kept.found.len() + kept.drawn.len();
        *self = Self {
            found: kept.found,
            found_for: kept.found_for,
            keep_for: kept.keep_for,
            drawn: kept.drawn,
            drawing: kept.drawing,
            chosen: self.chosen.filter(|chosen| *chosen < count),
            ..Self::default()
        };
    }
}
