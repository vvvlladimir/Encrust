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
    MagnetDiameter,
    MagnetThickness,
    KeyWidth,
    KeyHeight,
}

impl Size {
    /// The two sizes `joints` is set by; none where its pegs are sized from the face.
    pub fn set_by(joints: &Joints) -> Option<[Self; 2]> {
        match joints.kind? {
            JointKind::Pins | JointKind::Dowels => {
                (!joints.pegs.auto_size).then_some([Self::PegDiameter, Self::PegLength])
            }
            JointKind::Magnets => Some([Self::MagnetDiameter, Self::MagnetThickness]),
            JointKind::Key => Some([Self::KeyWidth, Self::KeyHeight]),
        }
    }

    /// The least and the most it is set to, mm, whatever the face.
    pub fn range_mm(self) -> RangeInclusive<Scalar> {
        match self {
            Self::PegDiameter => 1.0..=20.0,
            Self::PegLength | Self::MagnetDiameter => 1.0..=30.0,
            Self::MagnetThickness => 0.5..=20.0,
            Self::KeyWidth => 0.4..=10.0,
            Self::KeyHeight => 0.5..=10.0,
        }
    }

    /// What `joints` sets it to, mm.
    pub fn of(self, joints: &Joints) -> Scalar {
        let mut read = *joints;
        *self.held(&mut read)
    }

    /// Where `joints` holds it, mm.
    pub fn held(self, joints: &mut Joints) -> &mut Scalar {
        match self {
            Self::PegDiameter => &mut joints.pegs.diameter_mm,
            Self::PegLength => &mut joints.pegs.length_mm,
            Self::MagnetDiameter => &mut joints.magnets.diameter_mm,
            Self::MagnetThickness => &mut joints.magnets.thickness_mm,
            Self::KeyWidth => &mut joints.key.width_mm,
            Self::KeyHeight => &mut joints.key.height_mm,
        }
    }

    /// Its name in a report.
    pub fn named(self) -> &'static str {
        match self {
            Self::PegDiameter => "peg diameter",
            Self::PegLength => "peg length",
            Self::MagnetDiameter => "magnet diameter",
            Self::MagnetThickness => "magnet thickness",
            Self::KeyWidth => "key width",
            Self::KeyHeight => "key height",
        }
    }
}
