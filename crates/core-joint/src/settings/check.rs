use std::ops::RangeInclusive;

use core_geometry::Scalar;

use super::{JointKind, Joints};
use crate::error::JointError;
use crate::outline::inner_share;

/// How far a frustum's sides may lean in, degrees.
pub const TAPER_DEG: RangeInclusive<Scalar> = 0.0..=45.0;
/// How far a dovetail's flanks may lean out, degrees.
pub const FLANK_DEG: RangeInclusive<Scalar> = 5.0..=45.0;
/// How much of a ball its cup may hold, percent: past this cured resin cracks going on.
pub const GRIP_PCT: RangeInclusive<Scalar> = 52.0..=75.0;
/// How far a half may lean over on its ball, degrees: past this the neck is too thin.
pub const SWING_DEG: RangeInclusive<Scalar> = 0.0..=30.0;

/// The least a frustum's tip may be across its flats, as a radius, mm.
pub(crate) const LEAST_TIP_MM: Scalar = 0.2;

impl Joints {
    /// Refuses a size of the kind chosen that cannot be built, as a project file or a typed
    /// field may carry: [`JointError::BadSize`], [`JointError::OutOfRange`]
    /// [`JointError::NoTip`] or [`JointError::NoGrip`].
    pub fn check(&self) -> Result<(), JointError> {
        let Some(kind) = self.kind else {
            return Ok(());
        };
        for (what, value_mm) in self.lengths(kind) {
            if !value_mm.is_finite() || value_mm <= 0.0 {
                return Err(JointError::BadSize { what, value_mm });
            }
        }
        let drift_mm = self.drift.fit_mm + self.drift.hole_mm;
        for (what, value_mm) in [
            (clearance_name(kind), self.clearance_mm()),
            ("glue gap", self.glue_mm),
            (
                "fit drift",
                if drift_mm.is_finite() { 0.0 } else { drift_mm },
            ),
        ] {
            if !value_mm.is_finite() || value_mm < 0.0 {
                return Err(JointError::BadSize { what, value_mm });
            }
        }
        for (what, value, range) in self.ranges(kind) {
            if !range.contains(&value) {
                return Err(JointError::OutOfRange { what, value, range });
            }
        }
        self.tipped(kind)?;
        self.gripped(kind)
    }

    /// Every length of `kind` that has to be above nought.
    fn lengths(&self, kind: JointKind) -> Vec<(&'static str, Scalar)> {
        let (pegs, cone) = (&self.pegs, &self.frustum.pegs);
        match kind {
            JointKind::Pins | JointKind::Dowels => vec![
                ("peg diameter", pegs.diameter_mm),
                ("peg length", pegs.length_mm),
            ],
            JointKind::Frustum => vec![
                ("cone diameter", cone.diameter_mm),
                ("cone height", cone.length_mm),
            ],
            JointKind::Magnets => vec![
                ("magnet diameter", self.magnets.diameter_mm),
                ("magnet thickness", self.magnets.thickness_mm),
            ],
            JointKind::Rod => vec![
                ("rod diameter", self.rod.diameter_mm),
                ("rod depth", self.rod.depth_mm),
            ],
            JointKind::Key => vec![
                ("key width", self.key.width_mm),
                ("key height", self.key.height_mm),
            ],
            JointKind::Dovetail => vec![
                ("dovetail width", self.dovetail.width_mm),
                ("dovetail depth", self.dovetail.depth_mm),
            ],
            JointKind::Ball => vec![("ball diameter", self.ball.diameter_mm)],
        }
    }

    /// Every angle and share of `kind` with what it is held to.
    fn ranges(&self, kind: JointKind) -> Vec<(&'static str, Scalar, RangeInclusive<Scalar>)> {
        let turn = |what, value| (what, value, -360.0..=360.0);
        match kind {
            JointKind::Pins | JointKind::Dowels => {
                vec![turn("peg rotation", self.pegs.rotation_deg)]
            }
            JointKind::Frustum => vec![
                ("cone angle", self.frustum.taper_deg, TAPER_DEG),
                turn("cone rotation", self.frustum.pegs.rotation_deg),
            ],
            JointKind::Dovetail => vec![
                ("dovetail angle", self.dovetail.flank_deg, FLANK_DEG),
                turn("dovetail direction", self.dovetail.direction_deg),
            ],
            JointKind::Ball => vec![
                ("ball grip", self.ball.grip_pct, GRIP_PCT),
                ("ball swing", self.ball.swing_deg, SWING_DEG),
            ],
            JointKind::Magnets | JointKind::Rod | JointKind::Key => Vec::new(),
        }
    }

    /// Refuses a ball its cup's lip, the clearance wider, would slip off.
    fn gripped(&self, kind: JointKind) -> Result<(), JointError> {
        if kind != JointKind::Ball {
            return Ok(());
        }
        let ball = &self.ball;
        let radius = ball.diameter_mm / 2.0;
        let cup = radius + ball.clearance_mm;
        let under = (cup * cup - radius * radius).sqrt();
        let least_pct = 50.0 * (1.0 + under / radius);
        if ball.grip_pct <= least_pct {
            return Err(JointError::NoGrip { least_pct });
        }
        Ok(())
    }

    /// Refuses a frustum that comes to a point before its height; one sized from the face is
    /// as tall as its tip lets it be.
    fn tipped(&self, kind: JointKind) -> Result<(), JointError> {
        let cone = &self.frustum.pegs;
        if kind != JointKind::Frustum || cone.auto_size {
            return Ok(());
        }
        let flat = cone.diameter_mm / 2.0 * inner_share(cone.profile);
        let lean = self.frustum.taper_deg.to_radians().tan();
        let most_mm = if lean > 0.0 {
            (flat - LEAST_TIP_MM).max(0.0) / lean
        } else {
            Scalar::MAX
        };
        if cone.length_mm > most_mm {
            return Err(JointError::NoTip { most_mm });
        }
        Ok(())
    }
}

fn clearance_name(kind: JointKind) -> &'static str {
    match kind {
        JointKind::Pins | JointKind::Dowels => "peg clearance",
        JointKind::Frustum => "cone clearance",
        JointKind::Magnets => "magnet clearance",
        JointKind::Rod => "rod clearance",
        JointKind::Key => "key clearance",
        JointKind::Dovetail => "dovetail clearance",
        JointKind::Ball => "ball clearance",
    }
}
