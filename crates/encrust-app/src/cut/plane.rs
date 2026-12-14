//! The Cut tool's plane on one model: where it crosses the line along its axis through the
//! model's centre of mass, its tilt about that point, and a plane through three points picked.

use core_geometry::{Plane, Vec3};

use super::CutTool;
use crate::i18n::tr;
use crate::scene::SceneObject;

/// How many points stand a plane through them.
pub const THROUGH_POINTS: usize = 3;

impl CutTool {
    /// The plane the tool is set to for one model, in plate coordinates.
    pub fn plane(&self, object: &SceneObject) -> Plane {
        self.state.plane(object.pivot().translation)
    }

    /// Starts picking a plane through three points, or gives it up.
    pub fn toggle_through(&mut self) {
        self.through = match self.through {
            Some(_) => None,
            None => Some(Vec::new()),
        };
    }

    /// Puts down the next point of a plane through three, starting afresh on another model; the
    /// third stands the plane through them, or, on one line, is refused and picking restarts.
    pub fn pick_through(&mut self, object: &SceneObject, point: Vec3) -> Result<(), String> {
        let Some(mut points) = self.through.take() else {
            return Ok(());
        };
        if self.centred_on != Some(object.id) {
            self.centre_on(object.id, object);
            points.clear();
        }
        points.push(point);
        let Ok(three) = <[Vec3; THROUGH_POINTS]>::try_from(points.as_slice()) else {
            self.through = Some(points);
            return Ok(());
        };
        let Some(plane) = Plane::through(three) else {
            self.through = Some(Vec::new());
            return Err(tr!("cut-through-in-line"));
        };
        self.state.stand_on(plane, object.pivot().translation);
        Ok(())
    }
}
