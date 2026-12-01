//! The Parts mode as the window's history keeps it before each edit.

use core_edit::PartsPrecision;

use super::cuts::CutsKept;
use super::painting::PaintingKept;
use super::{PartsTool, Stroke};
use crate::cut::line::LineKept;

/// A painting, its cuts and the line being drawn, as they stood.
#[derive(Debug, Clone)]
pub struct Kept {
    session: u64,
    painting: PaintingKept,
    cuts: CutsKept,
    line: LineKept,
}

impl Kept {
    pub fn precision(&self) -> PartsPrecision {
        self.painting.precision()
    }
}

impl PartsTool {
    /// Keeps the state for the history, ahead of an edit; a gesture's first edit keeps it for
    /// the whole gesture.
    pub fn before_edit(&mut self) {
        if self.unrecorded.is_none() {
            self.unrecorded = self.keep();
        }
    }

    fn keep(&mut self) -> Option<Kept> {
        let (_, painting) = self.painting.as_mut()?;
        Some(Kept {
            session: painting.session,
            painting: painting.keep(),
            cuts: self.cuts.keep(),
            line: self.line.keep(),
        })
    }

    /// The state before the edit made since it was last taken, unless that changed nothing.
    pub fn take_unrecorded(&mut self) -> Option<Kept> {
        let was = self.unrecorded.take()?;
        let (_, painting) = self.painting.as_ref()?;
        let is_same = painting.session == was.session
            && painting.painted() == was.painting.painted()
            && self.cuts.keep() == was.cuts
            && self.line.keep() == was.line;
        (!is_same).then_some(was)
    }

    /// Whether `kept` is of a painting held, the one up or the one put by.
    pub fn knows(&self, kept: &Kept) -> bool {
        let up = self.painting.as_ref().map(|(_, painting)| painting);
        let resting = self.resting.as_ref().map(|(_, painting, _)| painting);
        (up.into_iter().chain(resting)).any(|painting| painting.session == kept.session)
    }

    /// Puts `kept` back; answers the state it took the place of, none where its painting is
    /// gone.
    pub fn put_back(&mut self, kept: Kept) -> Option<Kept> {
        self.unrecorded = None;
        self.stroke = Stroke::default();
        let is_resting = (self.resting.as_ref())
            .is_some_and(|(_, painting, _)| painting.session == kept.session);
        if is_resting {
            let (_, painting, cuts) = self.resting.as_mut()?;
            let was = Kept {
                painting: painting.keep(),
                cuts: cuts.keep(),
                ..kept.clone()
            };
            painting.put_back(&kept.painting);
            cuts.put_back(kept.cuts);
            return Some(was);
        }
        let was = self.keep().filter(|was| was.session == kept.session)?;
        let (_, painting) = self.painting.as_mut()?;
        painting.put_back(&kept.painting);
        (self.wanted, self.levelling) = (None, None);
        let is_part = |label: &u32| painting.parts().any(|(part, _)| part == *label);
        self.checked.retain(is_part);
        self.active = self.active.filter(is_part);
        self.cuts.put_back(kept.cuts);
        self.line.put_back(kept.line);
        Some(was)
    }
}
