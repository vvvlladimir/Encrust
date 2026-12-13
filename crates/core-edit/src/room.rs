use core_geometry::Scalar;
use serde::{Deserialize, Serialize};

use crate::defaults::arrange_clearance_mm;

/// The usable area of the plate and the clearance kept on it, as each placing edit takes them.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Room {
    /// The usable area's corner: the plate less its inset, mm.
    #[serde(default)]
    pub low_mm: [Scalar; 2],
    /// The usable area's size from `low_mm`, mm.
    pub plate_mm: [Scalar; 2],
    /// How far apart models stand, mm.
    #[serde(default = "arrange_clearance_mm")]
    pub clearance_mm: Scalar,
    /// The plate stands in for a printer not named, so nothing counts as past it (ADR 0489).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub stand_in: bool,
}

impl Room {
    /// The usable area `plate_mm` across from `low_mm`, models the window's clearance apart.
    pub fn of(low_mm: [Scalar; 2], plate_mm: [Scalar; 2]) -> Self {
        Self {
            low_mm,
            plate_mm,
            clearance_mm: arrange_clearance_mm(),
            stand_in: false,
        }
    }

    /// The same, on a plate standing in for a printer not named, so nothing counts as past it.
    pub fn stand_in(low_mm: [Scalar; 2], plate_mm: [Scalar; 2]) -> Self {
        Self {
            stand_in: true,
            ..Self::of(low_mm, plate_mm)
        }
    }
}
