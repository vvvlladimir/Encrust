use std::ops::RangeInclusive;

use core_geometry::Scalar;
use serde::{Deserialize, Serialize};

use crate::settings::{JointKind, Joints};

/// A size of a joint a front end sets, so what a face takes of it can be named.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Size {
    PegDiameter,
    PegLength,
    ConeDiameter,
    ConeHeight,
    MagnetDiameter,
    MagnetThickness,
    RodDiameter,
    RodDepth,
    KeyWidth,
    KeyHeight,
    DovetailWidth,
    DovetailDepth,
    BallDiameter,
}

impl Size {
    /// The most any size is set to, mm.
    pub const LONGEST_MM: Scalar = 30.0;

    /// The sizes `joints` is set by; none where its pegs are sized from the face.
    pub fn set_by(joints: &Joints) -> &'static [Self] {
        if joints.pegs_set().is_some_and(|pegs| pegs.auto_size) {
            return &[];
        }
        joints.kind.map_or(&[], Self::of_kind)
    }

    /// Every size a joint of `kind` has.
    pub fn of_kind(kind: JointKind) -> &'static [Self] {
        match kind {
            JointKind::Pins | JointKind::Dowels => &[Self::PegDiameter, Self::PegLength],
            JointKind::Frustum => &[Self::ConeDiameter, Self::ConeHeight],
            JointKind::Magnets => &[Self::MagnetDiameter, Self::MagnetThickness],
            JointKind::Rod => &[Self::RodDiameter, Self::RodDepth],
            JointKind::Key => &[Self::KeyWidth, Self::KeyHeight],
            JointKind::Dovetail => &[Self::DovetailWidth, Self::DovetailDepth],
            JointKind::Ball => &[Self::BallDiameter],
        }
    }

    /// The least and the most it is set to, mm, whatever the face.
    pub fn range_mm(self) -> RangeInclusive<Scalar> {
        match self {
            Self::PegDiameter | Self::ConeDiameter | Self::DovetailWidth => 1.0..=20.0,
            Self::PegLength | Self::ConeHeight | Self::MagnetDiameter | Self::RodDepth => {
                1.0..=Self::LONGEST_MM
            }
            Self::MagnetThickness => 0.5..=20.0,
            Self::RodDiameter => 0.5..=5.0,
            Self::KeyWidth => 0.4..=10.0,
            Self::KeyHeight | Self::DovetailDepth => 0.5..=10.0,
            Self::BallDiameter => 2.0..=Self::LONGEST_MM,
        }
    }

    /// What `joints` sets it to, mm.
    pub fn of(self, joints: &Joints) -> Scalar {
        match self {
            Self::PegDiameter => joints.pegs.diameter_mm,
            Self::PegLength => joints.pegs.length_mm,
            Self::ConeDiameter => joints.frustum.pegs.diameter_mm,
            Self::ConeHeight => joints.frustum.pegs.length_mm,
            Self::MagnetDiameter => joints.magnets.diameter_mm,
            Self::MagnetThickness => joints.magnets.thickness_mm,
            Self::RodDiameter => joints.rod.diameter_mm,
            Self::RodDepth => joints.rod.depth_mm,
            Self::KeyWidth => joints.key.width_mm,
            Self::KeyHeight => joints.key.height_mm,
            Self::DovetailWidth => joints.dovetail.width_mm,
            Self::DovetailDepth => joints.dovetail.depth_mm,
            Self::BallDiameter => joints.ball.diameter_mm,
        }
    }

    /// Where `joints` holds it, mm.
    pub fn held(self, joints: &mut Joints) -> &mut Scalar {
        match self {
            Self::PegDiameter => &mut joints.pegs.diameter_mm,
            Self::PegLength => &mut joints.pegs.length_mm,
            Self::ConeDiameter => &mut joints.frustum.pegs.diameter_mm,
            Self::ConeHeight => &mut joints.frustum.pegs.length_mm,
            Self::MagnetDiameter => &mut joints.magnets.diameter_mm,
            Self::MagnetThickness => &mut joints.magnets.thickness_mm,
            Self::RodDiameter => &mut joints.rod.diameter_mm,
            Self::RodDepth => &mut joints.rod.depth_mm,
            Self::KeyWidth => &mut joints.key.width_mm,
            Self::KeyHeight => &mut joints.key.height_mm,
            Self::DovetailWidth => &mut joints.dovetail.width_mm,
            Self::DovetailDepth => &mut joints.dovetail.depth_mm,
            Self::BallDiameter => &mut joints.ball.diameter_mm,
        }
    }

    /// Its name in a report.
    pub fn named(self) -> &'static str {
        match self {
            Self::PegDiameter => "peg diameter",
            Self::PegLength => "peg length",
            Self::ConeDiameter => "cone diameter",
            Self::ConeHeight => "cone height",
            Self::MagnetDiameter => "magnet diameter",
            Self::MagnetThickness => "magnet thickness",
            Self::RodDiameter => "rod diameter",
            Self::RodDepth => "rod depth",
            Self::KeyWidth => "key width",
            Self::KeyHeight => "key height",
            Self::DovetailWidth => "dovetail width",
            Self::DovetailDepth => "dovetail depth",
            Self::BallDiameter => "ball diameter",
        }
    }
}
