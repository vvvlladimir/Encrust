//! What a cut face takes of the joint asked, told before it is built and after; see
//! `docs/design/joints.md`, "What fits".

use std::fmt;

use core_geometry::{Cut, Mesh, Scalar};
use serde::Serialize;

use crate::join::{Halves, Planned};
use crate::key::{KeyFound, KeySite};
use crate::pegs::{PegSite, PegsFound};
use crate::seam::Seam;
use crate::settings::{JointKind, Joints};
use crate::size::Size;

/// Steps a millimetre a size that fits is rounded down to: what a front end's field steps by.
const STEPS_PER_MM: Scalar = 10.0;
/// Steps the two sizes of a kind are brought down together by.
const SHARES: u32 = 20;

/// What a cut face takes of the joint asked.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Fit {
    /// Fixings asked over every piece of the face, or pieces of it a key was asked round.
    pub asked: usize,
    /// Pins, dowels or magnets put in, or pieces of the face a key runs round.
    pub placed: usize,
    /// Separate pieces of the cut face too small or too thin through to take any.
    pub bare: usize,
    /// What is built otherwise than asked.
    pub changes: Vec<Change>,
    /// The largest sizes that fit, where the one asked does not.
    pub most: Vec<Most>,
    /// Whether the sizes of `most` fit only all together, rather than any one of them alone.
    pub together: bool,
}

/// What of a joint is built otherwise than asked.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "change", rename_all = "kebab-case")]
pub enum Change {
    /// A size is built smaller, at the least where pieces differ.
    Smaller {
        size: Size,
        asked_mm: Scalar,
        built_mm: Scalar,
    },
    /// Less resin than usual is left round a socket or a groove.
    ThinWall { wall_mm: Scalar },
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Smaller {
                size,
                asked_mm,
                built_mm,
            } => write!(
                f,
                "{} {built_mm:.2} mm, not the {asked_mm:.2} mm asked",
                size.named()
            ),
            Self::ThinWall { wall_mm } => write!(f, "only {wall_mm:.1} mm of wall round it"),
        }
    }
}

/// The largest one size may be for the joint to fit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Most {
    pub size: Size,
    pub mm: Scalar,
}

impl fmt::Display for Most {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} up to {:.1} mm", self.size.named(), self.mm)
    }
}

/// What a joint would look like on its seam, in the halves' own space.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    /// The fixings that go in, as built.
    pub stands: Mesh,
    /// Fixings as asked on the pieces of the face that take none.
    pub refused: Mesh,
}

/// A cut to be joined, asked what it takes of one joint after another without building any.
#[derive(Debug)]
pub struct Joinable {
    pub(crate) cut: Cut,
    pub(crate) seam: Seam,
    pub(crate) printed: Mesh,
    pub(crate) solid: Option<Mesh>,
}

impl Joinable {
    /// What `joints` comes to on this cut, and what it looks like there;
    /// [`crate::JointError::BadSize`] for a size that cannot be built.
    pub fn fit(&self, joints: &Joints) -> Result<(Fit, Shown), crate::JointError> {
        joints.check()?;
        let face = Face {
            cut: &self.cut,
            seam: &self.seam,
            printed: &self.printed,
            solid: self.solid.as_ref(),
        };
        let Some(site) = Site::of(face, joints.kind) else {
            return Ok(Default::default());
        };
        let found = site.find(joints);
        Ok((site.fit(joints, &found), site.shown(joints, &found)))
    }
}

/// A cut's halves and what they were cut from, as a joint reads them.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Face<'a> {
    pub cut: &'a Cut,
    pub seam: &'a Seam,
    pub printed: &'a Mesh,
    pub solid: Option<&'a Mesh>,
}

impl<'a> Face<'a> {
    pub fn of(halves: &'a Halves<'a>) -> Self {
        Self {
            cut: &halves.cut,
            seam: &halves.seam,
            printed: halves.printed,
            solid: halves.solid,
        }
    }
}

/// A face read for one kind of joint, to find room for it at one size after another.
pub(crate) enum Site<'a> {
    Pegs(Box<PegSite<'a>>),
    Key(KeySite<'a>),
}

/// Where a joint goes on a face.
pub(crate) enum Found {
    Pegs(PegsFound),
    Key(Option<KeyFound>),
}

impl<'a> Site<'a> {
    /// `face` read for `kind`; none for a plain cut, or a face there is nothing of.
    pub fn of(face: Face<'a>, kind: Option<JointKind>) -> Option<Self> {
        match kind? {
            JointKind::Key => Some(Self::Key(KeySite::of(face))),
            _ => PegSite::of(face).map(|site| Self::Pegs(Box::new(site))),
        }
    }

    pub fn find(&self, joints: &Joints) -> Found {
        match self {
            Self::Pegs(site) => Found::Pegs(site.find(joints)),
            Self::Key(site) => Found::Key(site.find(joints.key)),
        }
    }

    pub fn built(&self, joints: &Joints, found: &Found) -> Planned {
        match (self, found) {
            (Self::Pegs(site), Found::Pegs(found)) => site.built(joints, found),
            (Self::Key(site), Found::Key(Some(found))) => site.built(found),
            _ => Planned::default(),
        }
    }

    fn shown(&self, joints: &Joints, found: &Found) -> Shown {
        match (self, found) {
            (Self::Pegs(site), Found::Pegs(found)) => site.shown(joints, found),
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
        let sizes = Size::set_by(joints).filter(|_| fit.placed < fit.asked);
        if let Some((most, together)) = sizes.and_then(|sizes| self.most(joints, sizes, &fit)) {
            (fit.most, fit.together) = (most, together);
        }
        fit
    }

    /// The largest sizes that put in more than `fit` does, as many as the least sizes do:
    /// each alone, the other as asked, or else both together; none where no size puts in more.
    fn most(&self, joints: &Joints, sizes: [Size; 2], fit: &Fit) -> Option<(Vec<Most>, bool)> {
        let alone: Vec<(Most, usize)> = (sizes.into_iter())
            .filter_map(|size| self.most_alone(joints, size, fit.placed))
            .collect();
        let best = alone.iter().map(|(_, placed)| *placed).max().unwrap_or(0);
        if best < fit.asked
            && let Some((together, placed)) = self.most_together(joints, sizes, fit.placed)
            && placed > best
        {
            return Some((together.to_vec(), true));
        }
        let most: Vec<Most> = (alone.into_iter())
            .filter(|(_, placed)| *placed == best)
            .map(|(most, _)| most)
            .collect();
        (!most.is_empty()).then_some((most, false))
    }

    /// How many of `joints` go in, where all go in at its own sizes.
    fn placed_as_asked(&self, joints: &Joints) -> Option<usize> {
        let fit = self.find(joints).tally();
        let smaller = |change: &Change| matches!(change, Change::Smaller { .. });
        (!fit.changes.iter().any(smaller)).then_some(fit.placed)
    }

    /// The largest `size` under the one asked that puts in more than `already`, the other as
    /// asked, with how many it puts in.
    fn most_alone(&self, joints: &Joints, size: Size, already: usize) -> Option<(Most, usize)> {
        let sized = |step: u32| {
            let mut joints = *joints;
            *size.held(&mut joints) = step as Scalar / STEPS_PER_MM;
            joints
        };
        let least = (size.range_mm().start() * STEPS_PER_MM).round() as u32;
        let asked = (size.of(joints) * STEPS_PER_MM).floor() as u32;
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
        sizes: [Size; 2],
        already: usize,
    ) -> Option<([Most; 2], usize)> {
        let scaled = |share: u32| {
            sizes.map(|size| {
                let asked = size.of(joints);
                let mm = stepped(asked * share as Scalar / SHARES as Scalar);
                Most {
                    size,
                    mm: mm.max(size.range_mm().start().min(asked)),
                }
            })
        };
        let placed = |share: u32| {
            let mut joints = *joints;
            for most in scaled(share) {
                *most.size.held(&mut joints) = most.mm;
            }
            self.placed_as_asked(&joints)
        };
        let (share, count) = last_placing((1, SHARES), already, placed)?;
        Some((scaled(share), count))
    }
}

impl Found {
    fn tally(&self) -> Fit {
        match self {
            Self::Pegs(found) => found.tally(),
            Self::Key(Some(found)) => found.tally(),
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

/// The last of `least..=most` that `takes` by bisection, `takes` turning false once; none
/// where not even the least does.
fn last_taken(least: u32, most: u32, takes: impl Fn(u32) -> bool) -> Option<u32> {
    if least > most || !takes(least) {
        return None;
    }
    let (mut taken, mut refused) = (least, most + 1);
    while refused - taken > 1 {
        let middle = taken + (refused - taken) / 2;
        if takes(middle) {
            taken = middle;
        } else {
            refused = middle;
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
