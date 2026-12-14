//! What the Cut tool is set to, kept with the project: its plane, the halves it keeps, its
//! joint, and how its Line and Parts modes cut.

use core_geometry::{LineShape, Plane, Quat, Scalar, Vec3, toward_nearest_axis};
use core_joint::Joints;
use core_volume::PartSettings;
use serde::{Deserialize, Serialize};

use super::{Axis, Keep, PartsPrecision};

/// Where the cut tool's plane stands, which halves it keeps and how they are joined.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CutState {
    pub axis: Axis,
    /// Where the plane crosses `axis`'s line through the centre of mass, mm: across Z above
    /// the plate, across X or Y from that centre. Named for the Z cut it began as.
    pub height_mm: Scalar,
    /// The plane's turn off square to `axis` about that crossing, degrees: about each of
    /// `axis.others()` in turn. A file without it reads square (ADR 0493).
    #[serde(default)]
    pub tilt_deg: [Scalar; 2],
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

impl CutState {
    /// The turn `tilt_deg` makes of the plane square to `axis`.
    pub fn tilt(&self) -> Quat {
        let [first, then] = self.axis.others().map(Axis::unit);
        let [first_rad, then_rad] = self.tilt_deg.map(Scalar::to_radians);
        Quat::from_axis_angle(then, then_rad) * Quat::from_axis_angle(first, first_rad)
    }

    /// The plane's unit normal: `axis` turned by the tilt.
    pub fn normal(&self) -> Vec3 {
        self.tilt() * self.axis.unit()
    }

    /// Sets the axis and tilt to stand the plane square to `normal`: the axis it is nearest,
    /// tilted onto it. Leaves them as they were for a `normal` with no direction.
    pub fn turn_to(&mut self, normal: Vec3) {
        let Some(normal) = normal.try_normalize() else {
            return;
        };
        let (nearest, normal) = toward_nearest_axis(normal);
        let axis = Axis::ALL[nearest];
        let [first, then] = axis.others().map(Axis::unit);
        let first_rad = -normal.dot(then).clamp(-1.0, 1.0).asin();
        let then_rad = normal.dot(first).atan2(normal.dot(axis.unit()));
        self.axis = axis;
        self.tilt_deg = [first_rad, then_rad].map(Scalar::to_degrees);
    }

    /// The plane set for a model whose centre of mass is `centre`, plate mm.
    pub fn plane(&self, centre: Vec3) -> Plane {
        Plane {
            point: self.pivot_mm(centre),
            normal: self.normal(),
        }
    }

    /// Where the plane crosses `axis`'s line through `centre` and tilts about, plate mm.
    pub fn pivot_mm(&self, centre: Vec3) -> Vec3 {
        self.axis_start(centre) + self.axis.unit() * self.height_mm
    }

    /// Stands the plane on `plane` for a model centred at `centre`: the axis it is nearest,
    /// tilted onto it, crossing that axis's line where `plane` does.
    pub fn stand_on(&mut self, plane: Plane, centre: Vec3) {
        self.turn_to(plane.normal);
        let normal = self.normal();
        let start = self.axis_start(centre);
        self.height_mm = normal.dot(plane.point - start) / normal.dot(self.axis.unit());
    }

    /// Where `height_mm` is measured from: the plate under `centre` across Z, else `centre`.
    fn axis_start(&self, centre: Vec3) -> Vec3 {
        match self.axis {
            Axis::Z => centre.with_z(0.0),
            Axis::X | Axis::Y => centre,
        }
    }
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

#[cfg(test)]
mod tests;
