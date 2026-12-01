use core_geometry::{Scalar, Vec3};
use serde::{Deserialize, Serialize};

mod asked;
mod check;
mod kinds;

pub use asked::JointAsked;
pub(crate) use check::LEAST_TIP_MM;
pub use check::{FLANK_DEG, GRIP_PCT, SWING_DEG, TAPER_DEG};
pub use kinds::{Ball, Dovetail, Frustum, JointKind, Key, Magnets, Pegs, Profile, Rod};

/// The tightest a fit is drawn for a resin whose own offsets open it, millimetres a side.
const TIGHTEST_MM: Scalar = -0.2;

/// How the two halves of a cut are joined, and what every kind is set to, so switching
/// between kinds keeps each one's numbers.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Joints {
    /// The kind a cut is joined by, or `None` for a plain cut.
    pub kind: Option<JointKind>,
    /// Whether the upper half carries what goes into the lower.
    pub flipped: bool,
    /// Socket depth past what goes into it, mm, where spare glue goes.
    pub glue_mm: Scalar,
    /// What pins and dowels are set to.
    pub pegs: Pegs,
    pub frustum: Frustum,
    pub magnets: Magnets,
    pub rod: Rod,
    pub key: Key,
    pub dovetail: Dovetail,
    pub ball: Ball,
    /// Where each fixing stands, in the cut model's space; where empty they are spread over
    /// the face.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub at: Vec<Vec3>,
    #[serde(skip_serializing_if = "Drift::is_none")]
    pub drift: Drift,
}

impl Default for Joints {
    fn default() -> Self {
        Self {
            kind: None,
            flipped: false,
            glue_mm: 0.2,
            pegs: Pegs::default(),
            frustum: Frustum::default(),
            magnets: Magnets::default(),
            rod: Rod::default(),
            key: Key::default(),
            dovetail: Dovetail::default(),
            ball: Ball::default(),
            at: Vec::new(),
            drift: Drift::default(),
        }
    }
}

/// How much wider a fit prints than it is drawn, by a resin's offsets while its tolerance
/// compensation is off, millimetres a side.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
pub struct Drift {
    /// A hole about something not printed: a magnet or a rod.
    pub hole_mm: Scalar,
    /// A hole about something printed with it.
    pub fit_mm: Scalar,
}

impl Drift {
    #[expect(
        clippy::trivially_copy_pass_by_ref,
        reason = "serde hands what it may skip by reference"
    )]
    fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

impl Joints {
    /// What the pegs of the kind chosen are set to; none for a kind with no pegs.
    pub fn pegs_set(&self) -> Option<&Pegs> {
        match self.kind? {
            JointKind::Pins | JointKind::Dowels => Some(&self.pegs),
            JointKind::Frustum => Some(&self.frustum.pegs),
            _ => None,
        }
    }

    /// Whether the upper half carries what goes into the lower: only where one half carries.
    pub fn is_flipped(&self) -> bool {
        self.flipped && self.kind.is_some_and(JointKind::is_carried)
    }

    /// The gap the kind chosen is asked to print with, millimetres a side.
    fn clearance_mm(&self) -> Scalar {
        match self.kind {
            None | Some(JointKind::Pins | JointKind::Dowels) => self.pegs.clearance_mm,
            Some(JointKind::Frustum) => self.frustum.pegs.clearance_mm,
            Some(JointKind::Magnets) => self.magnets.clearance_mm,
            Some(JointKind::Rod) => self.rod.clearance_mm,
            Some(JointKind::Key) => self.key.clearance_mm,
            Some(JointKind::Dovetail) => self.dovetail.clearance_mm,
            Some(JointKind::Ball) => self.ball.clearance_mm,
        }
    }

    /// The gap the kind chosen is drawn with to print as asked, millimetres a side.
    pub(crate) fn drawn_mm(&self) -> Scalar {
        let drift = match self.kind {
            Some(JointKind::Magnets | JointKind::Rod) => self.drift.hole_mm,
            _ => self.drift.fit_mm,
        };
        (self.clearance_mm() - drift).max(TIGHTEST_MM)
    }
}

#[cfg(test)]
mod tests;
