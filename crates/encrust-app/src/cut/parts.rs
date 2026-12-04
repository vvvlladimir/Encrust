//! The Cut tool's Parts mode: the model painted into parts, the cuts between them, and the cut
//! into parts along them (`docs/design/segmentation.md`, "In the window").

use anyhow::{Result, anyhow};
use core_edit::{PartCuts, PartsPrecision};
use core_geometry::{Scalar, Vec2, Vec3};
use core_joint::Joints;
use serde::{Deserialize, Serialize};

use super::{DrawnLine, cut_model};
use crate::highlight::Spot;
use crate::i18n::tr;
use crate::job::{Counted, LevelJob, PaintJob, PartsJob, PartsRequest, spawn_parts};
use crate::scene::{ObjectId, Scene, SceneObject, Taken};
use crate::status::Status;

mod by_hand;
mod check;
mod cuts;
mod fits;
#[cfg(test)]
pub(crate) mod fixtures;
mod kept;
mod landing;
mod painting;
mod reading;

pub use cuts::{Cuts, PartCut};
pub use kept::Kept;
pub use painting::{Painting, PartFacts};

/// Where the Parts mode is: painting the parts, going over the cuts, or joining them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartsStep {
    #[default]
    Parts,
    Cuts,
    Joints,
}

/// Whether the joints set are those of every cut or the chosen cut's own.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum JointsFor {
    #[default]
    All,
    Chosen,
}

/// What the Parts mode holds of one model; none of it is written to a project (plan stage 5).
#[derive(Debug, Default)]
pub struct PartsTool {
    /// The window's, like a mode (ADR 0334).
    pub step: PartsStep,
    pub joints_for: JointsFor,
    painting: Option<(Taken, Painting)>,
    reading: Option<(Taken, PaintJob)>,
    /// The precision a painting is to be painted at again, and the painting on its way.
    wanted: Option<PartsPrecision>,
    levelling: Option<LevelJob>,
    /// A painting put by with its cuts while its model is gone, should an undo bring it back.
    resting: Option<(Taken, Painting, Cuts)>,
    /// The state before the edit under way, until the history takes it.
    unrecorded: Option<Kept>,
    /// The precision the painting was painted at again, until the tool's settings take it.
    repainted: Option<PartsPrecision>,
    /// Counts the paintings, so the history knows which one an edit was of.
    sessions: u64,
    refused: Option<(Taken, String)>,
    /// The parts ticked in the list, by label.
    pub checked: Vec<u32>,
    /// The part the brush paints with, the one clicked last.
    pub active: Option<u32>,
    /// The part under the pointer in the list, drawn above the others.
    pub hovered: Option<u32>,
    /// Whether a drag over the model paints rather than turns the view.
    pub brushing: bool,
    pub stroke: Stroke,
    pub cuts: Cuts,
    /// The line being drawn for a cut of its own, apart from the Line mode's.
    pub line: DrawnLine,
    fits: fits::Fits,
    /// A cut asked for, waiting on its joints to be read or on the user.
    check: Option<check::Check>,
    /// The cut whose fixings are put down by hand, by index.
    hand: Option<usize>,
    cutting: Option<(PartsJob, Taken)>,
    flight: Option<Spot>,
}

/// A stroke of the brush.
#[derive(Debug, Clone, Copy, Default)]
pub struct Stroke {
    pub going: bool,
    /// Where it last went down, panel points.
    pub last: Option<Vec2>,
    /// Whether it gives faces to the parts beside rather than paints them.
    pub erase: bool,
}

impl PartsTool {
    /// The painting of `object` as it stands, once read.
    pub fn painting(&self, object: &SceneObject) -> Option<&Painting> {
        let (on, painting) = self.painting.as_ref()?;
        on.stands_as(object).then_some(painting)
    }

    pub fn painting_mut(&mut self) -> Option<&mut Painting> {
        self.painting.as_mut().map(|(_, painting)| painting)
    }

    /// Why `object` cannot be painted, where reading it failed.
    pub fn refused(&self, object: &SceneObject) -> Option<&str> {
        let (on, why) = self.refused.as_ref()?;
        on.stands_as(object).then_some(why.as_str())
    }

    /// Keeps the painting up with `precision` while its model is `selected`, the one the panel
    /// shows, and with the line drawn for a cut of its own. Answers whether work is going.
    pub fn poll(
        &mut self,
        scene: &mut Scene,
        selected: Option<ObjectId>,
        status: &mut Status,
    ) -> bool {
        if let Some(outcome) = self.cutting.as_mut().and_then(|(job, _)| job.poll())
            && let Some((_, taken)) = self.cutting.take()
        {
            *status = landing::land(scene, &taken, outcome);
            self.forget();
        }
        let object = selected.and_then(|id| scene.get(id));
        let painting = self.poll_painting(scene, object);
        if let Some(object) = object.filter(|object| self.painting(object).is_some())
            && let Some(cut) = self.cuts.take_drawn(object, &mut self.line)
        {
            self.cuts.add_drawn(cut);
        }
        let held = self.stroke.going;
        let finding = match self.painting.as_mut() {
            Some((_, painting)) => {
                let finding = self.cuts.poll(painting, held);
                let drawing = painting.poll_drawn(held);
                let walking = self.cuts.poll_walks(painting) | self.cuts.poll_repaint(painting);
                drawing | finding | walking
            }
            None => false,
        };
        painting || finding || self.cutting.is_some()
    }

    /// Ticks part `label` in the list, or unticks it, and makes it the one the brush paints with.
    pub fn pick(&mut self, label: u32) {
        match self.checked.iter().position(|checked| *checked == label) {
            Some(at) => {
                self.checked.remove(at);
            }
            None => self.checked.push(label),
        }
        self.active = Some(label);
    }

    /// Paints round plate point `at` with the part picked, or under `erase` gives its faces to
    /// the parts beside; a stroke `starting` with none picked takes the part it starts on.
    /// Answers whether any face changed.
    pub fn brush(&mut self, at: Vec3, radius_mm: Scalar, erase: bool, starting: bool) -> bool {
        let Some((_, painting)) = self.painting.as_ref() else {
            return false;
        };
        if starting && self.active.is_none() {
            self.active = painting.part_at(at);
        }
        let Some(label) = self.active else {
            return false;
        };
        let changes = painting.reached(at, radius_mm, label, erase);
        if changes.is_empty() {
            return false;
        }
        self.before_edit();
        (self.painting_mut()).is_some_and(|painting| painting.daub(&changes))
    }

    /// Paints the ticked parts as one, the first ticked; answers whether any changed.
    pub fn merge_checked(&mut self) -> bool {
        self.before_edit();
        let mut labels = std::mem::take(&mut self.checked);
        labels.sort_unstable();
        let Some(painting) = self.painting_mut() else {
            return false;
        };
        let merged = painting.merge(&labels);
        self.active = labels.first().copied();
        merged
    }

    /// Takes cut `index` away; a cut found between two parts paints them as one.
    pub fn remove_cut(&mut self, index: usize) {
        self.before_edit();
        if let Some([kept, gone]) = self.cuts.remove(index)
            && let Some(painting) = self.painting_mut()
        {
            let (into, merged) = (kept.min(gone), kept.max(gone));
            painting.merge(&[into, merged]);
            self.checked.retain(|label| *label != merged);
            self.active = self.active.filter(|label| *label != merged);
        }
    }

    /// Moves point `point` of cut `cut` to plate point `at`.
    pub fn move_point(&mut self, (cut, point): (usize, usize), at: Vec3) {
        self.before_edit();
        self.cuts.move_point((cut, point), at);
    }

    /// Puts a point down at plate point `at`, on piece `piece` of cut `cut`.
    pub fn insert_point(&mut self, cut: usize, piece: usize, at: Vec3) {
        self.before_edit();
        self.cuts.insert_point(cut, piece, at);
    }

    /// Takes point `point` of cut `cut` away, unless it has no more than a loop needs.
    pub fn remove_point(&mut self, (cut, point): (usize, usize)) {
        self.before_edit();
        self.cuts.remove_point((cut, point));
    }

    /// Gives cut `index` joints of its own, or with none those of every cut.
    pub fn set_joints(&mut self, index: usize, joints: Option<Joints>) {
        if (self.cuts.get(index)).is_some_and(|cut| cut.joints != joints) {
            self.before_edit();
            self.cuts.set_joints(index, joints);
        }
    }

    /// Chooses cut `index` and brings the camera round to it.
    pub fn choose_cut(&mut self, index: usize) {
        self.cuts.chosen = Some(index);
        let points = (self.cuts.get(index)).map_or(&[][..], |cut| cut.points());
        self.flight = Spot::around(points.iter().copied(), Vec3::ZERO);
    }

    /// Where the camera is to go, once.
    pub fn take_flight(&mut self) -> Option<Spot> {
        self.flight.take()
    }

    /// Starts cutting `id` into parts along every cut, each joined by its own joints or
    /// `joints`; [`PartsTool::poll`] puts the parts on the plate.
    pub fn start(&mut self, scene: &Scene, id: ObjectId, joints: Joints) -> Result<()> {
        let object = self.cuttable(scene, id)?;
        self.cut_now(object, joints);
        Ok(())
    }

    /// Model `id`, where it is painted and has cuts to make.
    fn cuttable<'s>(&self, scene: &'s Scene, id: ObjectId) -> Result<&'s SceneObject> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        if self.painting(object).is_none() || self.cuts.is_empty() {
            return Err(anyhow!(tr!("cut-parts-no-cuts")));
        }
        Ok(object)
    }

    /// Starts cutting `object` along every cut, as [`PartsTool::start`] does.
    fn cut_now(&mut self, object: &SceneObject, joints: Joints) {
        let (cuts, mut own_joints) = self.cuts.asked();
        // The resin in hand opens every joint alike, a cut's own among them.
        for own in own_joints.iter_mut().flatten() {
            own.drift = joints.drift;
        }
        self.start_on(object, (cuts, joints, own_joints));
    }

    /// Starts the cut into parts an edit over the window link asks, whatever is painted.
    pub fn start_asked(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        (cuts, joints, own_joints): (PartCuts, Joints, Vec<Option<Joints>>),
    ) -> Result<()> {
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        self.start_on(object, (cuts, joints, own_joints));
        Ok(())
    }

    fn start_on(
        &mut self,
        object: &SceneObject,
        (cuts, joints, own_joints): (PartCuts, Joints, Vec<Option<Joints>>),
    ) {
        let job = spawn_parts(PartsRequest {
            id: object.id,
            model: cut_model(object),
            cuts,
            joints,
            own_joints,
        });
        self.cutting = Some((job, Taken::of(object)));
    }

    pub fn is_busy(&self) -> bool {
        self.cutting.is_some()
    }

    /// Whether clicks on the model draw a cut of its own.
    pub fn draws_cut(&self) -> bool {
        self.step == PartsStep::Cuts && self.cuts.drawing
    }

    /// How far the cut into parts has got, once it has cut a loop.
    pub fn counted(&self) -> Option<Counted> {
        self.cutting.as_ref()?.0.counted()
    }

    /// Gives up on the cut into parts going; answers whether one was.
    pub fn cancel(&mut self) -> bool {
        self.cutting.take().is_some()
    }
}

#[cfg(test)]
mod tests;
