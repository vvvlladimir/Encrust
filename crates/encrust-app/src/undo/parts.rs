//! The Cut tool's Parts mode on the history: its edits are entries among the plate's and the
//! tools', for as long as the painting they were made on is held.

use super::{Frame, History, Step};
use crate::cut::CutTool;
use crate::cut::parts::{Kept, PartsTool};
use crate::state::Tools;

impl History {
    /// Records an edit made in the Parts mode once the gesture that made it is over. Asked
    /// ahead of [`Self::observe`], which would take the precision it brings for an edit too.
    pub fn observe_parts(&mut self, cut: &mut CutTool, frame: Frame) {
        if !frame.settled || frame.typing || self.held {
            return;
        }
        self.forget_parts(&cut.parts);
        if let Some(was) = cut.parts.take_unrecorded() {
            if let Some(last) = &mut self.tools {
                last.cut.precision = cut.state.precision;
            }
            self.record(Step::Parts(Box::new(was)));
        }
    }

    /// Drops the entries of a painting that is gone: there is nothing to put them back on.
    pub(super) fn forget_parts(&mut self, parts: &PartsTool) {
        let lives = |step: &Step| match step {
            Step::Parts(kept) => parts.knows(kept),
            Step::Plate(_) | Step::Tools(_) | Step::Both(..) | Step::Machines(_) => true,
        };
        self.past.retain(|(_, step)| lives(step));
        self.future.retain(|(_, step)| lives(step));
    }

    pub(super) fn put_parts_back(&mut self, kept: Kept, tools: &mut Tools) -> Option<Kept> {
        let precision = kept.precision();
        let was = tools.cut.parts.put_back(kept)?;
        if was.precision() != precision {
            tools.cut.state.precision = precision;
            if let Some(last) = &mut self.tools {
                last.cut.precision = precision;
            }
        }
        Some(was)
    }
}

#[cfg(test)]
mod tests;
