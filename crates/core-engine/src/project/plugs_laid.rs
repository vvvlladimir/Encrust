use core_geometry::Scalar;
use core_volume::DrainHole;
use serde::{Deserialize, Serialize};

/// What a model's plugs were last cut for, in its own space, so the next cut keeps those that
/// still hold (ADR 0490). The default is cut for nothing.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PlugsLaid {
    pub holes: Vec<DrainHole>,
    /// How far a plug reaches past its hole's mouth into the wall, mm; `None` for no wall.
    pub wall_mm: Option<Scalar>,
    /// How much narrower a side than its hole a plug is, mm.
    pub gap_mm: Scalar,
    /// The holes of `holes` drilled while plugs were off, which get none; a file without it
    /// plugs every hole.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unplugged: Vec<DrainHole>,
}

impl PlugsLaid {
    /// These plugs with the holes `laid` left without a plug that still stand, and, unless
    /// `plugging`, every hole `laid` was not cut for; with no `laid` to go by, none is new.
    #[must_use]
    pub fn unplugged_after(mut self, laid: Option<&PlugsLaid>, plugging: bool) -> Self {
        let Some(laid) = laid else {
            return self;
        };
        let new = |hole: &DrainHole| !plugging && !among(&laid.holes, hole);
        self.unplugged = (self.holes.iter())
            .filter(|hole| among(&laid.unplugged, hole) || new(hole))
            .copied()
            .collect();
        self
    }

    /// The record a copy of the model starts from: no plug laid, the same holes left bare.
    #[must_use]
    pub fn for_copy(&self) -> Self {
        Self {
            unplugged: self.unplugged.clone(),
            ..Self::default()
        }
    }

    /// Which of `holes` get a plug: those not left unplugged.
    pub fn plugged(&self) -> Vec<bool> {
        (self.holes.iter())
            .map(|hole| !among(&self.unplugged, hole))
            .collect()
    }
}

/// Whether `hole` is one of `holes` at any depth: a wall built or changed drills a drain on
/// through it (`core_volume::pierce`), and it stays the hole it was.
fn among(holes: &[DrainHole], hole: &DrainHole) -> bool {
    (holes.iter()).any(|each| {
        DrainHole {
            depth_mm: hole.depth_mm,
            ..*each
        } == *hole
    })
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_volume::HoleSize;

    use super::*;

    fn hole(x: Scalar) -> DrainHole {
        DrainHole::sized(
            Vec3::new(x, 0.0, 0.0),
            Vec3::NEG_Z,
            HoleSize::default(),
            0.0,
        )
    }

    fn laid(holes: &[DrainHole], unplugged: &[DrainHole]) -> PlugsLaid {
        PlugsLaid {
            holes: holes.to_vec(),
            unplugged: unplugged.to_vec(),
            ..PlugsLaid::default()
        }
    }

    #[test]
    fn a_hole_drilled_while_plugs_are_off_is_left_bare_and_stays_so() {
        let (old, new) = (hole(1.0), hole(2.0));
        let before = laid(&[old], &[]);
        let off = laid(&[old, new], &[]).unplugged_after(Some(&before), false);
        assert_eq!(off.plugged(), [true, false], "only the new hole goes bare");

        let later = laid(&[old, new, hole(3.0)], &[]).unplugged_after(Some(&off), true);
        assert_eq!(
            later.plugged(),
            [true, false, true],
            "bare stays bare once plugs are on"
        );
    }

    #[test]
    fn a_bare_hole_drilled_on_through_a_wall_stays_bare() {
        let bare = hole(2.0);
        let off = laid(&[hole(1.0), bare], &[bare]);
        let through = DrainHole {
            depth_mm: bare.depth_mm + 2.5,
            ..bare
        };
        let walled = laid(&[hole(1.0), through], &[]).unplugged_after(Some(&off), true);
        assert_eq!(
            walled.plugged(),
            [true, false],
            "a wall deepens the hole, it does not plug it"
        );
    }

    #[test]
    fn a_copy_keeps_its_bare_holes_bare_and_plugs_the_rest() {
        let bare = hole(2.0);
        let copy = laid(&[hole(1.0), bare], &[bare]).for_copy();
        let wanted = laid(&[hole(1.0), bare], &[]).unplugged_after(Some(&copy), true);
        assert_eq!(
            wanted.plugged(),
            [true, false],
            "the bare hole stays bare in the copy"
        );
    }

    #[test]
    fn a_bare_hole_taken_away_is_forgotten_and_nothing_is_new_without_a_record() {
        let (old, new) = (hole(1.0), hole(2.0));
        let off = laid(&[old, new], &[new]);
        assert!(
            laid(&[old], &[])
                .unplugged_after(Some(&off), true)
                .unplugged
                .is_empty()
        );
        assert_eq!(
            laid(&[old, new], &[])
                .unplugged_after(None, false)
                .plugged(),
            [true, true]
        );
    }
}
