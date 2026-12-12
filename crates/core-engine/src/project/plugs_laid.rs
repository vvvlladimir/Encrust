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
}
