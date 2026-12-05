//! What the Cut tool is set to, kept with the project: its plane, the halves it keeps, its
//! joint, and how its Line and Parts modes cut.

use core_geometry::{LineShape, Scalar, Vec3};
use core_joint::Joints;
use core_volume::PartSettings;
use serde::{Deserialize, Serialize};

use super::{Axis, Keep, PartsPrecision};

/// Where the cut tool's plane stands, which halves it keeps and how they are joined.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CutState {
    pub axis: Axis,
    /// Across Z, millimetres above the plate; across X or Y, millimetres from the model's
    /// centre of mass. Named for the Z cut it began as.
    pub height_mm: Scalar,
    pub keep: Keep,
    /// A file without them reads as a plain cut (ADR 0306).
    #[serde(default)]
    pub joints: Joints,
    /// What Split into its parts goes by; a file without it reads the defaults (ADR 0307).
    #[serde(default)]
    pub parts: PartSettings,
    /// How a line drawn in the Line mode cuts once closed; a file without it reads the defaults.
    #[serde(default)]
    pub line: LineSettings,
    /// How finely the Parts mode paints a model; a file without it reads the middle.
    #[serde(default)]
    pub precision: PartsPrecision,
    /// How far the Parts mode's brush reaches, mm; a file without it reads the default.
    #[serde(default = "parts_brush")]
    pub brush_radius_mm: Scalar,
}

fn parts_brush() -> Scalar {
    PARTS_BRUSH_MM
}

/// How far the Parts mode's brush reaches at first, mm.
pub const PARTS_BRUSH_MM: Scalar = 2.0;

/// What a closed line drawn on a model cuts along.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct LineSettings {
    /// The loop is pressed straight through the model along the view, as a cutter.
    pub through: bool,
}

impl LineSettings {
    /// What a line cuts: an open one along `toward` as a knife, a closed one as these say.
    pub fn shape(&self, closed: bool, toward: Vec3) -> LineShape {
        match (closed, self.through) {
            (false, _) => LineShape::Knife { toward },
            (true, true) => LineShape::Through { toward },
            (true, false) => LineShape::Loop,
        }
    }
}
