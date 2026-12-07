//! A cut face read for one kind of joint, and the search for the largest sizes it takes; see
//! `docs/design/joints.md`, "What fits".

use core_geometry::{Cut, Mesh, Scalar};

use crate::dovetail::{DovetailFound, DovetailSite};
use crate::error::JointError;
use crate::fit::{Change, Fit, Most, Shown};
use crate::join::Planned;
use crate::key::{KeyFound, KeySite};
use crate::nearby::Nearby;
use crate::pegs::{PegSite, PegsFound};
use crate::probe::{Probe, Probes};
use crate::seam::Seam;
use crate::section::Section;
use crate::settings::{JointKind, Joints};
use crate::size::Size;

/// Steps a millimetre a size that fits is rounded down to: what a front end's field steps by.
const STEPS_PER_MM: Scalar = 10.0;
/// Steps the two sizes of a kind are brought down together by.
const SHARES: u32 = 20;

/// A cut's halves and what they were cut from, as a joint reads them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Face<'a> {
    pub cut: &'a Cut,
    pub seam: &'a Seam,
    pub printed: &'a Mesh,
    pub solid: Option<&'a Mesh>,
    pub probes: &'a Probes,
    pub nearby: &'a Nearby,
    /// How far the halves go together before they meet, mm: as far as a fixing may stand out.
    pub free_mm: Scalar,
}

impl Face<'_> {
    /// What prints, as sounded from the seam.
    pub fn printed_probe(&self) -> Probe {
        self.probes
            .printed(self.printed, self.nearby.walls.as_ref())
    }

    /// The model's material, as sounded from the seam.
    pub fn material(&self) -> Probe {
        (self.probes).material(self.printed, self.solid, self.nearby.walls.as_ref())
    }

    /// The face as the model's outside meets the plane, which in a hollow model takes in its
    /// shell's room too; none where the cut left no cap.
    pub fn outside_section(&self) -> Option<Section> {
        let plane = self.seam.plane;
        let outside = self.solid.map(|solid| core_geometry::cut(solid, plane));
        Section::of(outside.as_ref().unwrap_or(self.cut), plane)
    }
}

/// A face read for one kind of joint, to find room for it at one size after another.
pub(crate) enum Site<'a> {
    Pegs(Box<PegSite<'a>>),
    Key(Box<KeySite<'a>>),
    Dovetail(Box<DovetailSite<'a>>),
}

/// Where a joint goes on a face.
pub(crate) enum Found {
    Pegs(PegsFound),
    Key(Option<KeyFound>),
    Dovetail(DovetailFound),
}

impl<'a> Site<'a> {
    /// The face for the requested joint, with dovetails limited to planes and keys to
    /// the assembly travel.
    pub fn of(face: Face<'a>, joints: &Joints) -> Result<Option<Self>, JointError> {
        Ok(match joints.kind {
            None => None,
            Some(JointKind::Key) if joints.key.height_mm > face.free_mm => {
                return Err(JointError::Blocked);
            }
            Some(JointKind::Key) => Some(Self::Key(Box::new(KeySite::of(face)))),
            Some(JointKind::Dovetail) if face.seam.is_curved() => {
                return Err(JointError::NotFlat);
            }
            Some(JointKind::Dovetail) => {
                DovetailSite::of(face).map(|site| Self::Dovetail(Box::new(site)))
            }
            Some(_) => PegSite::of(face).map(|site| Self::Pegs(Box::new(site))),
        })
    }

    pub fn find(&self, joints: &Joints) -> Found {
        match self {
            Self::Pegs(site) => Found::Pegs(site.find(joints)),
            Self::Key(site) => Found::Key(site.find(joints)),
            Self::Dovetail(site) => Found::Dovetail(site.find(joints)),
        }
    }

    pub fn built(&self, found: &Found) -> Planned {
        match (self, found) {
            (Self::Pegs(site), Found::Pegs(found)) => site.built(found),
            (Self::Dovetail(site), Found::Dovetail(found)) => site.built(found),
            (Self::Key(site), Found::Key(Some(found))) => site.built(found),
            _ => Planned::default(),
        }
    }

    pub fn shown(&self, joints: &Joints, found: &Found) -> Shown {
        match (self, found) {
            (Self::Pegs(site), Found::Pegs(found)) => site.shown(found),
            (Self::Dovetail(site), Found::Dovetail(found)) => site.shown(found),
            (Self::Key(site), Found::Key(Some(found))) => site.shown(joints.key, found),
            _ => Shown::default(),
        }
    }

    /// What `found`, where `joints` goes, comes to, and what would fit where it does not.
    pub fn fit(&self, joints: &Joints, found: &Found) -> Fit {
        let mut fit = found.tally();
        let smaller: Vec<Most> = (fit.changes.iter())
            .filter_map(|change| match *change {
                Change::Smaller { size, built_mm, .. } => Some(Most {
                    size,
                    mm: stepped(built_mm).max(*size.range_mm().start()),
                }),
                Change::ThinWall { .. } => None,
            })
            .collect();
        fit.together = smaller.len() > 1;
        fit.most = smaller;
        if fit.placed < fit.asked
            && let Some((most, together)) = self.most(joints, Size::set_by(joints), &fit)
        {
            (fit.most, fit.together) = (most, together);
        }
        fit
    }

    /// The largest sizes that put in more than `fit` does, as many as the least sizes do:
    /// each alone, the other as asked, or else both together; none where no size puts in more.
    fn most(&self, joints: &Joints, sizes: &[Size], fit: &Fit) -> Option<(Vec<Most>, bool)> {
        let alone: Vec<(Most, usize)> = (sizes.iter())
            .filter_map(|size| self.most_alone(joints, *size, fit.placed))
            .collect();
        let best = alone.iter().map(|(_, placed)| *placed).max().unwrap_or(0);
        if best < fit.asked
            && sizes.len() > 1
            && let Some((together, placed)) = self.most_together(joints, sizes, fit.placed)
            && placed > best
        {
            return Some((together, true));
        }
        let most: Vec<Most> = (alone.into_iter())
            .filter(|(_, placed)| *placed == best)
            .map(|(most, _)| most)
            .collect();
        (!most.is_empty()).then_some((most, false))
    }

    /// How many of `joints` go in, where all go in at its own sizes.
    fn placed_as_asked(&self, joints: &Joints) -> Option<usize> {
        joints.check().ok()?;
        let fit = self.find(joints).tally();
        let smaller = |change: &Change| matches!(change, Change::Smaller { .. });
        (!fit.changes.iter().any(smaller)).then_some(fit.placed)
    }

    /// The largest `size` under the one asked that puts in more than `already`, the other as
    /// asked, with how many it puts in.
    fn most_alone(&self, joints: &Joints, size: Size, already: usize) -> Option<(Most, usize)> {
        let sized = |step: u32| {
            let mut joints = joints.clone();
            *size.held(&mut joints) = step as Scalar / STEPS_PER_MM;
            joints
        };
        let least = (size.range_mm().start() * STEPS_PER_MM).round() as u32;
        let asked = (size.of(joints).min(*size.range_mm().end()) * STEPS_PER_MM).floor() as u32;
        let least = first_valid(least, asked, |step| sized(step).check().is_ok())?;
        let placed = |step| self.placed_as_asked(&sized(step));
        let (step, count) = last_placing((least, asked), already, placed)?;
        let mm = step as Scalar / STEPS_PER_MM;
        Some((Most { size, mm }, count))
    }

    /// The largest of both sizes, in the proportion asked, that put in more than `already`,
    /// with how many they put in.
    fn most_together(
        &self,
        joints: &Joints,
        sizes: &[Size],
        already: usize,
    ) -> Option<(Vec<Most>, usize)> {
        let scaled = |share: u32| {
            let most = |size: &Size| {
                let size = *size;
                let asked = size.of(joints);
                let mm = stepped(asked * share as Scalar / SHARES as Scalar);
                Most {
                    size,
                    mm: mm.max(size.range_mm().start().min(asked)),
                }
            };
            sizes.iter().map(most).collect::<Vec<Most>>()
        };
        let sized = |share| {
            let mut joints = joints.clone();
            for most in scaled(share) {
                *most.size.held(&mut joints) = most.mm;
            }
            joints
        };
        let least = first_valid(1, SHARES, |share| sized(share).check().is_ok())?;
        let placed = |share| self.placed_as_asked(&sized(share));
        let (share, count) = last_placing((least, SHARES), already, placed)?;
        Some((scaled(share), count))
    }
}

impl Found {
    fn tally(&self) -> Fit {
        match self {
            Self::Pegs(found) => found.tally(),
            Self::Key(Some(found)) => found.tally(),
            Self::Dovetail(found) => found.tally(),
            Self::Key(None) => Fit::default(),
        }
    }
}

/// `mm` rounded down to a step, a hair of rounding forgiven.
fn stepped(mm: Scalar) -> Scalar {
    (mm * STEPS_PER_MM + 1e-3).floor() / STEPS_PER_MM
}

/// The largest step of `least..=most` at which `placed` puts in as many as at `least`, with
/// how many; none where `least` puts in no more than `already`.
fn last_placing(
    (least, most): (u32, u32),
    already: usize,
    placed: impl Fn(u32) -> Option<usize>,
) -> Option<(u32, usize)> {
    let target = placed(least).filter(|count| *count > already)?;
    let step = last_taken(least, most, |step| {
        placed(step).is_some_and(|n| n >= target)
    })?;
    Some((step, target))
}

/// Sizes can need a minimum diameter to hold a ball or leave a cone's tip intact.
fn first_valid(least: u32, most: u32, valid: impl Fn(u32) -> bool) -> Option<u32> {
    let span = most.checked_sub(least)?;
    if valid(least) {
        return Some(least);
    }
    last_taken(0, span, |back| valid(most - back)).map(|back| most - back)
}

/// The last of `least..=most` that `takes` by bisection, `takes` turning false once; none
/// where not even the least does.
fn last_taken(least: u32, most: u32, takes: impl Fn(u32) -> bool) -> Option<u32> {
    if least > most || !takes(least) {
        return None;
    }
    let (mut taken, mut upper) = (least, most);
    while upper > taken {
        let middle = taken + (upper - taken).div_ceil(2);
        if takes(middle) {
            taken = middle;
        } else {
            upper = middle - 1;
        }
    }
    Some(taken)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_taken_step_is_found_at_either_end_and_between() {
        for last in 5..=40 {
            assert_eq!(last_taken(5, 40, |step| step <= last), Some(last));
        }
        assert_eq!(last_taken(5, 40, |_| false), None);
        assert_eq!(last_taken(5, 4, |_| true), None, "an empty range has none");
    }

    #[test]
    fn a_size_is_rounded_down_to_its_step() {
        for (mm, expected) in [(2.49, 2.4), (2.5, 2.5), (0.09, 0.0)] {
            assert!((stepped(mm) - expected).abs() < 1e-4, "{mm} to {expected}");
        }
    }
}
