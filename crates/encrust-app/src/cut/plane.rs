//! The Cut tool's plane on one model: where it crosses the line along its axis through the
//! model's centre of mass, its tilt about that point, and a plane through three points picked.

use core_geometry::{Plane, Vec3};

use super::CutTool;
use crate::i18n::tr;
use crate::scene::{Axis, SceneObject};

/// How many points stand a plane through them.
pub const THROUGH_POINTS: usize = 3;

impl CutTool {
    /// The plane the tool is set to for one model, in plate coordinates.
    pub fn plane(&self, object: &SceneObject) -> Plane {
        Plane {
            point: self.pivot_mm(object),
            normal: self.state.normal(),
        }
    }

    /// Where the plane crosses the line along its axis through `object`'s centre of mass, and
    /// tilts about, plate mm.
    pub fn pivot_mm(&self, object: &SceneObject) -> Vec3 {
        let (start, along) = self.axis_line(object);
        start + along * self.state.height_mm
    }

    /// The line `height_mm` is measured along: up from the plate under the centre of mass
    /// across Z, out from the centre itself across X or Y.
    fn axis_line(&self, object: &SceneObject) -> (Vec3, Vec3) {
        let centre = object.pivot().translation;
        let along = self.state.axis.unit();
        let start = match self.state.axis {
            Axis::Z => centre.with_z(0.0),
            Axis::X | Axis::Y => centre,
        };
        (start, along)
    }

    /// Stands the tool's plane on `plane` for `object`: the axis it is nearest, tilted onto
    /// it, crossing that axis's line where `plane` does.
    pub fn stand_on(&mut self, plane: Plane, object: &SceneObject) {
        self.state.turn_to(plane.normal);
        let normal = self.state.normal();
        let (start, along) = self.axis_line(object);
        self.state.height_mm = normal.dot(plane.point - start) / normal.dot(along);
    }

    /// Starts picking a plane through three points, or gives it up.
    pub fn toggle_through(&mut self) {
        self.through = match self.through {
            Some(_) => None,
            None => Some(Vec::new()),
        };
    }

    /// Puts down the next point of a plane through three; the third stands the plane through
    /// them, or, on one line with the others, is refused with why and the picking starts again.
    pub fn pick_through(&mut self, object: &SceneObject, point: Vec3) -> Result<(), String> {
        let Some(points) = self.through.as_mut() else {
            return Ok(());
        };
        points.push(point);
        let Ok(three) = <[Vec3; THROUGH_POINTS]>::try_from(points.as_slice()) else {
            return Ok(());
        };
        let Some(plane) = Plane::through(three) else {
            points.clear();
            return Err(tr!("cut-through-in-line"));
        };
        self.through = None;
        self.centred_on = Some(object.id);
        self.stand_on(plane, object);
        Ok(())
    }
}
