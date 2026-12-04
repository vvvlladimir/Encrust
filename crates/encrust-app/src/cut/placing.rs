//! Where the fixings of a joint are put down by hand, on the seam of the cut the tool is set to
//! (`docs/design/joints.md`, "Placed by hand").

use core_geometry::{Ray, Vec3};
use core_joint::{Drift, Fit, JointKind, Joints, Spot};

use super::{CutMode, CutTool, Keep};
use crate::job::FitRead;
use crate::scene::{SceneObject, Taken};

/// The fixings put down by hand on one model, in its own coordinates so they move with it; like
/// a line drawn, never written to a project.
#[derive(Debug, Default)]
pub struct Placing {
    on: Option<Taken>,
    at: Vec<Vec3>,
    /// Whether fixings are put down by hand rather than spread over the face.
    pub by_hand: bool,
    /// The fixing a drag holds, by index.
    pub held: Option<usize>,
}

impl Placing {
    fn is_on(&self, object: &SceneObject) -> bool {
        self.on.as_ref().is_some_and(|on| on.is_model(object))
    }

    /// Where the fixings stand on `object`, plate coordinates; none where they are spread.
    pub fn at_on(&self, object: &SceneObject) -> Vec<Vec3> {
        if !self.by_hand || !self.is_on(object) {
            return Vec::new();
        }
        let matrix = object.transform.to_matrix();
        let placed = self.at.iter().map(|at| matrix.transform_point3(*at));
        placed.collect()
    }

    /// Starts placing by hand on `object` from where `fit` put the fixings.
    pub fn start(&mut self, object: &SceneObject, fit: Option<&Fit>) {
        *self = Self {
            by_hand: true,
            ..Self::default()
        };
        let spots = fit.map_or(&[][..], |fit| &fit.spots);
        for spot in spots.iter().filter(|spot| spot.refused.is_none()) {
            self.add(object, spot.at_mm);
        }
    }

    /// Puts a fixing down at plate point `point`; on another model it starts anew.
    pub fn add(&mut self, object: &SceneObject, point: Vec3) {
        if !self.is_on(object) {
            *self = Self {
                on: Some(Taken::of(object)),
                by_hand: self.by_hand,
                ..Self::default()
            };
        }
        self.at.extend(local(object, point));
    }

    /// Moves fixing `index` to plate point `point`.
    pub fn move_to(&mut self, index: usize, object: &SceneObject, point: Vec3) {
        if let (true, Some(to)) = (self.is_on(object), local(object, point))
            && let Some(held) = self.at.get_mut(index)
        {
            *held = to;
        }
    }

    /// Takes fixing `index` away; with none left they are spread over the face again.
    pub fn remove(&mut self, index: usize) {
        if index < self.at.len() {
            self.at.remove(index);
        }
        self.by_hand = !self.at.is_empty();
    }
}

/// `point` in `object`'s own coordinates; `None` for a model scaled flat.
fn local(object: &SceneObject, point: Vec3) -> Option<Vec3> {
    Some(object.transform.inverse_matrix()?.transform_point3(point))
}

impl CutTool {
    /// Whether the fixings of the joint set may be put down by hand: one cut, both sides kept,
    /// and a kind that stands in spots.
    pub fn may_place(&self) -> bool {
        self.mode != CutMode::Parts
            && self.state.keep == Keep::Both
            && (self.state.joints.kind).is_some_and(JointKind::stands_in_spots)
    }

    /// Whether clicks on the seam put fixings down: on the cut, or the chosen cut in Parts.
    pub fn places(&self) -> bool {
        match self.mode {
            CutMode::Parts => self.parts.placing_cut().is_some(),
            CutMode::Plane | CutMode::Line => self.placing.by_hand && self.may_place(),
        }
    }

    /// Where the fixings put down by hand stand on `object`, plate mm.
    pub fn spots_on(&self, object: &SceneObject) -> Vec<Vec3> {
        match self.mode {
            CutMode::Parts => self.parts.spots(),
            CutMode::Plane | CutMode::Line => self.placing.at_on(object),
        }
    }

    /// Puts a fixing down at plate point `point` of `object`.
    pub fn put_spot(&mut self, object: &SceneObject, point: Vec3) {
        match self.mode {
            CutMode::Parts => self.parts.put_spot(point),
            CutMode::Plane | CutMode::Line => self.placing.add(object, point),
        }
    }

    /// Moves fixing `index` to plate point `point` of `object`.
    pub fn move_spot(&mut self, index: usize, object: &SceneObject, point: Vec3) {
        match self.mode {
            CutMode::Parts => self.parts.move_spot(index, point),
            CutMode::Plane | CutMode::Line => self.placing.move_to(index, object, point),
        }
    }

    /// Takes fixing `index` away.
    pub fn take_spot(&mut self, index: usize) {
        match self.mode {
            CutMode::Parts => self.parts.take_spot(index),
            CutMode::Plane | CutMode::Line => self.placing.remove(index),
        }
    }

    /// The read the fixings put down by hand stand on: the cut's, or the chosen cut's in Parts.
    fn placed_read(&self) -> Option<&FitRead> {
        match self.mode {
            CutMode::Parts => self.parts.placing_read(),
            CutMode::Plane | CutMode::Line => self.fit(),
        }
    }

    /// The joint set, as it is asked of a cut of `object`: where its fixings are put down, for
    /// the resin in hand.
    pub fn joints_for(&self, object: &SceneObject) -> Joints {
        let at = match self.places() {
            true => self.placing.at_on(object),
            false => Vec::new(),
        };
        Joints {
            at,
            ..self.joints()
        }
    }

    /// The joint set, for the resin in hand.
    pub fn joints(&self) -> Joints {
        Joints {
            drift: self.drift,
            ..self.state.joints.clone()
        }
    }

    /// Where `ray` meets the seam of the cut, once its joint is read.
    pub fn seam_under(&self, ray: &Ray) -> Option<Vec3> {
        match self.placed_read()? {
            FitRead::Fits(shown) => shown.held.face_under(ray),
            FitRead::Unjoined(_) | FitRead::Nothing => None,
        }
    }

    /// What became of each of the `count` fixings put down, as last read; none while they are
    /// not read yet.
    pub fn spots_read(&self, count: usize) -> Option<&[Spot]> {
        match self.placed_read()? {
            FitRead::Fits(shown) if shown.fit.spots.len() == count => Some(&shown.fit.spots),
            _ => None,
        }
    }
}

/// How far `resin` opens a fit drawn for it.
pub fn drift_of(resin: &printer_profiles::MaterialProfile) -> Drift {
    Drift {
        hole_mm: resin.compensation.hole_drift_mm(),
        fit_mm: resin.compensation.fit_drift_mm(),
    }
}

#[cfg(test)]
mod tests;
