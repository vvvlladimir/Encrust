//! What nothing holds: islands, what is left hanging over one taken out, and the specks
//! either may start on.

use super::{Carried, Measured, Risk, RiskKind};
use crate::contact::{Contact, MIN_ISLAND_MM2};
use crate::layer::Piece;

/// A part over nothing whose first piece is too small to name. The pieces it splits into
/// share it, so that it is named once.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Speck {
    /// What it is named as once a piece of it is large enough: where it starts.
    start: Risk,
    named: bool,
}

impl Measured {
    /// An island: named, kept as a speck, or taken out and so not named.
    pub(super) fn start_over_nothing(&mut self, index: usize, piece: &Piece) -> Carried {
        let area_mm2 = piece.area_mm2;
        let start = starting(index, piece, RiskKind::Island { area_mm2 });
        let (gone, speck) = if self.removing {
            (Some(0), None)
        } else {
            (None, self.name_start(start, piece))
        };
        Carried {
            island: true,
            gone,
            speck,
            ..Carried::FLOATING
        }
    }

    /// What a piece on floating ones alone is: taken out with them, left hanging over one
    /// taken out, or more of the part they started.
    pub(super) fn hang(
        &mut self,
        index: usize,
        piece: &Piece,
        touching: &[Contact],
        under: &[Carried],
    ) -> Carried {
        let below = || {
            touching
                .iter()
                .map(|contact| &under[contact.below as usize])
        };
        let over = below().filter_map(|piece| piece.gone).min();
        if let Some(depth) = over.filter(|depth| *depth < self.passes) {
            return Carried {
                gone: Some(depth + 1),
                ..Carried::FLOATING
            };
        }
        // Only an island taken out leaves what stood on it to name: one kept is named
        // itself, and what stands on it goes with it.
        let speck = if over.is_some() {
            let area_mm2 = piece.area_mm2;
            let start = starting(index, piece, RiskKind::Floating { area_mm2 });
            self.name_start(start, piece)
        } else {
            // On specks alone, it is more of the one that started first.
            let first = below().map(|piece| piece.speck).min().flatten();
            first.and_then(|speck| self.name_grown(speck, piece))
        };
        Carried {
            speck,
            ..Carried::FLOATING
        }
    }

    /// Names `start`, where `piece` starts over nothing, or keeps it while it is too small and
    /// hands back which speck it is.
    fn name_start(&mut self, start: Risk, piece: &Piece) -> Option<usize> {
        if piece.area_mm2 >= MIN_ISLAND_MM2 {
            self.name_over_nothing(start);
            return None;
        }
        self.specks.push(Speck {
            start,
            named: false,
        });
        Some(self.specks.len() - 1)
    }

    /// Names `speck` once `piece`, grown from it, is large enough, or hands it on until then.
    fn name_grown(&mut self, speck: usize, piece: &Piece) -> Option<usize> {
        let found = self.specks.get_mut(speck).filter(|found| !found.named)?;
        if piece.area_mm2 < MIN_ISLAND_MM2 {
            return Some(speck);
        }
        found.named = true;
        let mut start = found.start;
        if let RiskKind::Island { area_mm2 } | RiskKind::Floating { area_mm2 } = &mut start.kind {
            *area_mm2 = piece.area_mm2;
        }
        self.name_over_nothing(start);
        None
    }

    fn name_over_nothing(&mut self, risk: Risk) {
        match risk.kind {
            RiskKind::Floating { .. } => self.floating.push(risk),
            _ => self.islands.push(risk),
        }
    }
}

/// `piece` as a risk of `kind` that starts on `layer`.
fn starting(layer: usize, piece: &Piece, kind: RiskKind) -> Risk {
    Risk {
        layer,
        at_mm: piece.centre_mm,
        kind,
    }
}
