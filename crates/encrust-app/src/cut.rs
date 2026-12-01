use std::sync::Arc;

use anyhow::{Result, anyhow};
use core_document::{CutAsked, CutModel, axis_normal};
use core_geometry::{CutLine, Plane, Scalar, Vec3, transform_mesh};
use core_joint::{Drift, Joints};
use core_volume::PartSettings;

pub use core_engine::project::Keep;

use core_engine::project::{Axis, CutState, PartsPrecision};

use crate::i18n::tr;
use crate::job::{
    Counted, CutBy, CutJob, CutRequest, FitRead, LineCutRequest, SplitJob, SplitOutcome,
    SplitRequest, spawn_cut, spawn_cut_along, spawn_split,
};
use crate::measure::Snap;
use crate::scene::{ObjectId, Scene, SceneObject, Taken};
use crate::status::Status;

mod fitting;
pub mod joint_notes;
mod landing;
mod line;
pub mod parts;
mod placing;
pub mod steps;

use landing::land_parts;

pub use fitting::Fitting;
use fitting::Wanted;
pub use line::{CLOSED_POINTS, CutMode, DrawnLine, Preview, refusal};
pub use placing::{Placing, drift_of};

/// Where the Cut tool's plane is, and what it does with the halves.
#[derive(Debug, Default)]
pub struct CutTool {
    /// What the panel is set to, in the shape a project writes it down in (ADR 0191),
    /// joints included (ADR 0306). Its `height_mm` is where the plane crosses the axis:
    /// across Z the height above the plate, across X or Y the distance from the model's
    /// centre of mass.
    pub state: CutState,
    /// Whether each half is turned to stand on the face the cut left. The window's own,
    /// like a view switch: a project does not write it down.
    pub lay_flat: bool,
    /// The model the plane was last put through the middle of, so picking another one
    /// moves the plane to it.
    pub centred_on: Option<ObjectId>,
    running: Option<Running>,
    /// A split under way, and the model it splits.
    splitting: Option<(SplitJob, Taken)>,
    /// Whether the next click on a model marks the part Split cuts off it.
    pub picking_part: bool,
    /// The model a part is marked on, and the point, in the model's own coordinates so
    /// that it moves with it. A mark on a mesh that has since been replaced marks nothing.
    part_mark: Option<(Taken, Vec3)>,
    /// What the tool cuts by; the window's, like a view switch (ADR 0334).
    pub mode: CutMode,
    /// What a point of the line is caught by, as Measure's are.
    pub snap: Snap,
    pub line: DrawnLine,
    /// Whether the tool is the one in hand, the only time what its joint takes is read.
    pub in_hand: bool,
    pub fitting: Fitting,
    pub placing: Placing,
    /// How far the resin in hand opens a fit, taken off what the joints are drawn with.
    pub drift: Drift,
    pub parts: parts::PartsTool,
}

/// A cut along a line asked for, plate millimetres.
#[derive(Debug, Clone, PartialEq)]
pub struct LineCutAsked {
    pub line: CutLine,
    pub keep: Keep,
    pub joints: Joints,
    pub lay_flat: bool,
}

/// A cut under way, with what the tool was set to when it started.
#[derive(Debug)]
struct Running {
    job: CutJob,
    taken: Taken,
    keep: Keep,
    joints: Joints,
    /// The axis and the position across it a plane cut at; none for a line.
    plane: Option<(Axis, Scalar)>,
}

impl CutTool {
    /// The plane the tool is set to for one model, in plate coordinates.
    pub fn plane(&self, object: &SceneObject) -> Option<Plane> {
        Plane::at(axis_normal(self.state.axis), self.position_mm(object))
    }

    /// Where the plane crosses its axis for one model, in plate millimetres.
    pub fn position_mm(&self, object: &SceneObject) -> Scalar {
        match self.state.axis {
            Axis::X => object.pivot().translation.x + self.state.height_mm,
            Axis::Y => object.pivot().translation.y + self.state.height_mm,
            Axis::Z => self.state.height_mm,
        }
    }

    /// Turns the plane to `axis`, through the model's centre of mass across X or Y and
    /// halfway up it across Z: the offset meant for one axis means nothing on another.
    pub fn set_axis(&mut self, axis: Axis, object: &SceneObject) {
        self.state.axis = axis;
        self.state.height_mm = match axis {
            Axis::X | Axis::Y => 0.0,
            Axis::Z => object
                .world_bounds()
                .map_or(object.pivot().translation.z, |bounds| {
                    (bounds.mins.z + bounds.maxs.z) / 2.0
                }),
        };
    }

    /// Puts the plane through the middle of `id` on the axis it is set to, unless it was
    /// already put through this model.
    pub fn centre_on(&mut self, id: ObjectId, object: &SceneObject) {
        if self.centred_on != Some(id) {
            self.centred_on = Some(id);
            self.set_axis(self.state.axis, object);
        }
    }

    /// Starts cutting one model in two off the drawing thread; [`CutTool::poll`] puts the
    /// halves in its place: new geometry, its holes cut into it, with no supports.
    pub fn start(&mut self, scene: &Scene, id: ObjectId) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        if self.plane(object).is_none() {
            return Err(anyhow!(tr!("cut-no-direction")));
        }
        let asked = CutAsked {
            axis: self.state.axis,
            at_mm: self.position_mm(object),
            keep: self.state.keep,
            joints: self.joints_for(object),
            lay_flat: self.lay_flat,
        };
        self.start_asked(scene, id, asked)
    }

    /// Starts the cut `asked` describes on one model, as [`CutTool::start`] does, whatever the
    /// panel is set to: what an edit handed over the window link asks (ADR 0456).
    pub fn start_asked(&mut self, scene: &Scene, id: ObjectId, asked: CutAsked) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        let (keep, joints) = (asked.keep, asked.joints.clone());
        let plane = Some((asked.axis, asked.at_mm));
        let job = spawn_cut(CutRequest {
            id,
            model: cut_model(object),
            asked,
        });
        self.running = Some(Running {
            job,
            taken: Taken::of(object),
            keep,
            joints,
            plane,
        });
        Ok(())
    }

    /// Starts cutting one model along the line drawn on it off the drawing thread, as
    /// [`CutTool::start`] cuts by the plane.
    pub fn start_line(&mut self, scene: &Scene, id: ObjectId) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        let line = (self.line)
            .cut_line(object, &self.state.line)
            .ok_or_else(|| anyhow!(tr!("cut-line-unfinished")))?;
        let asked = LineCutAsked {
            line,
            keep: self.state.keep,
            joints: self.joints_for(object),
            lay_flat: self.lay_flat,
        };
        self.start_line_asked(scene, id, asked)
    }

    /// Starts the cut along a line `asked` describes on one model, whatever is drawn: what an
    /// edit handed over the window link asks (ADR 0456).
    pub fn start_line_asked(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        asked: LineCutAsked,
    ) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        let (keep, joints) = (asked.keep, asked.joints);
        let job = spawn_cut_along(LineCutRequest {
            id,
            model: cut_model(object),
            line: asked.line,
            keep,
            joints: joints.clone(),
            lay_flat: asked.lay_flat,
        });
        self.running = Some(Running {
            job,
            taken: Taken::of(object),
            keep,
            joints,
            plane: None,
        });
        Ok(())
    }

    /// Lands a finished cut in the scene. Returns whether one is still going, which is
    /// what tells the window to keep repainting.
    pub fn poll(&mut self, scene: &mut Scene, status: &mut Status) -> bool {
        if let Some(outcome) = self.running.as_mut().and_then(|running| running.job.poll())
            && let Some(running) = self.running.take()
        {
            *status = running.land(scene, outcome);
        }
        if let Some(outcome) = self.splitting.as_mut().and_then(|(job, _)| job.poll())
            && let Some((_, taken)) = self.splitting.take()
        {
            if matches!(outcome, SplitOutcome::PartedOff(_)) {
                self.part_mark = None;
            }
            *status = land_parts(scene, &taken, outcome);
        }
        let painted = self.in_hand && self.mode == CutMode::Parts;
        let selected = painted.then(|| scene.selected()).flatten();
        let parting = (self.parts).poll(scene, selected, status);
        if let Some(precision) = self.parts.take_repainted() {
            self.state.precision = precision;
        }
        let line_settings = self.state.line;
        let reading = self.line_in_hand_mut().poll(scene, &line_settings);
        let wanted = self.fit_wanted(scene);
        let fitting = self.fitting.poll(wanted);
        let object = selected.and_then(|id| scene.get(id));
        let joints = self.joints();
        let parts_fitting = self.parts.poll_fits(object, &joints);
        self.is_busy() || parting || reading || fitting || parts_fitting
    }

    /// The cut the tool is set to with a joint across it, while there is one to ask of.
    fn fit_wanted(&self, scene: &Scene) -> Option<Wanted> {
        let joins = self.state.joints.kind.is_some() && self.state.keep == Keep::Both;
        if !self.in_hand || !joins || self.is_busy() {
            return None;
        }
        let object = scene.get(scene.selected()?)?;
        let by = match self.mode {
            CutMode::Plane => CutBy::Plane(self.plane(object)?),
            CutMode::Line if self.line.held.is_none() => {
                CutBy::Line(self.line.cut_line(object, &self.state.line)?)
            }
            CutMode::Line | CutMode::Parts => return None,
        };
        Some(Wanted {
            id: object.id,
            model: cut_model(object),
            by,
            joints: self.joints_for(object),
        })
    }

    /// What the joint set comes to on the cut the tool is set to, once read; nothing in the
    /// Parts mode, which is set to no one cut.
    pub fn fit(&self) -> Option<&FitRead> {
        let fitting = (self.mode != CutMode::Parts).then_some(&self.fitting)?;
        fitting.read_for(&self.state.joints)
    }

    /// Whether clicks on the model draw a line: the Line mode's, or a cut of the Parts mode.
    pub fn draws_line(&self) -> bool {
        match self.mode {
            CutMode::Line => true,
            CutMode::Parts => self.parts.draws_cut(),
            CutMode::Plane => false,
        }
    }

    /// The line clicks draw: the Parts mode's own there, the Line mode's elsewhere.
    pub fn line_in_hand(&self) -> &DrawnLine {
        match self.mode {
            CutMode::Parts => &self.parts.line,
            CutMode::Plane | CutMode::Line => &self.line,
        }
    }

    pub fn line_in_hand_mut(&mut self) -> &mut DrawnLine {
        match self.mode {
            CutMode::Parts => &mut self.parts.line,
            CutMode::Plane | CutMode::Line => &mut self.line,
        }
    }

    /// The line clicks draw, to change: the Parts mode's is kept for the history first.
    pub fn edit_line(&mut self) -> &mut DrawnLine {
        if self.mode == CutMode::Parts {
            self.parts.before_edit();
        }
        self.line_in_hand_mut()
    }

    /// The precision `object` is painted into parts at, or would be.
    pub fn precision(&self, object: &SceneObject) -> PartsPrecision {
        (self.parts.precision(object)).unwrap_or(self.state.precision)
    }

    /// Sets that precision: a painting of `object` is painted again, and takes it once it is.
    pub fn set_precision(&mut self, object: &SceneObject, precision: PartsPrecision) {
        match self.parts.painting(object) {
            Some(_) => self.parts.want(precision),
            None => self.state.precision = precision,
        }
    }

    pub fn is_busy(&self) -> bool {
        self.running.is_some() || self.splitting.is_some() || self.parts.is_busy()
    }

    /// How far the split going has got, while it has counted something; a cut counts
    /// nothing.
    pub fn counted(&self) -> Option<Counted> {
        match &self.splitting {
            Some((job, _)) => job.counted(),
            None => self.parts.counted(),
        }
    }

    /// Gives up on the cut or split going, which leaves the model as it is.
    pub fn cancel(&mut self, status: &mut Status) {
        if self.running.take().is_some() | self.splitting.take().is_some() | self.parts.cancel() {
            *status = Status::Info(tr!("cut-cancelled"));
        }
    }

    /// Gives up on painting the model into parts, which leaves it painted as it was.
    pub fn cancel_painting(&mut self, status: &mut Status) {
        self.parts.cancel_painting();
        *status = Status::Info(tr!("cut-parts-paint-cancelled"));
    }

    /// Marks the part at `point` on the plate as the one Split cuts off `object`, and
    /// ends the picking.
    pub fn mark_part(&mut self, object: &SceneObject, point: Vec3) {
        let local = object
            .transform
            .to_matrix()
            .inverse()
            .transform_point3(point);
        self.part_mark = Some((Taken::of(object), local));
        self.picking_part = false;
    }

    /// Where the part is marked on `object`, in plate coordinates, if it is.
    pub fn marked_on(&self, object: &SceneObject) -> Option<Vec3> {
        let (marked, local) = self.part_mark.as_ref()?;
        marked
            .is_model(object)
            .then(|| object.transform.to_matrix().transform_point3(*local))
    }

    /// Forgets the part marked, as the toggle that marked it does.
    pub fn unmark_part(&mut self) {
        self.part_mark = None;
    }

    /// Starts breaking one model into the parts it is made of, or cutting off the part
    /// marked on it, off the drawing thread, as the tool's `parts` settings say;
    /// [`CutTool::poll`] puts them on the plate.
    pub fn start_split(&mut self, scene: &Scene, id: ObjectId) -> Result<()> {
        let at = (scene.get(id)).and_then(|object| self.marked_on(object));
        self.start_split_asked(scene, id, self.state.parts, at)
    }

    /// Starts the split of one model into `settings`' parts, or the part at plate point `at` cut
    /// off, whatever the panel is set to, as an edit over the window link asks (ADR 0456).
    pub fn start_split_asked(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        settings: PartSettings,
        at: Option<Vec3>,
    ) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-to-split")))?;
        let mesh = object.printed();
        let job = spawn_split(SplitRequest {
            id,
            placed: transform_mesh(mesh, object.transform),
            settings,
            at,
        });
        self.splitting = Some((job, Taken::of(object)));
        Ok(())
    }
}

/// What a cut of `object` starts from: what prints, its holes still to take out, and its
/// outside where it is hollowed.
fn cut_model(object: &SceneObject) -> CutModel {
    let uncut = object.uncut();
    let drilled = object.hollow.drilled(uncut).map(|drilled| &drilled.mesh);
    CutModel {
        printed: Arc::clone(drilled.unwrap_or(uncut)),
        cuts: drilled
            .is_none()
            .then(|| object.hollow.cut_bodies().cloned())
            .flatten(),
        solid: object.hollow.shell().map(|_| Arc::clone(&object.mesh)),
        transform: object.transform,
    }
}

#[cfg(test)]
mod tests;
