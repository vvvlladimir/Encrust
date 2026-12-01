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

mod cuts;
#[cfg(test)]
pub(crate) mod fixtures;
mod landing;
mod painting;
mod reading;

pub use cuts::{Cuts, PartCut};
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
    /// The painting at another precision, on its way.
    levelling: Option<LevelJob>,
    refused: Option<(Taken, String)>,
    /// The parts ticked in the list, by label.
    pub checked: Vec<u32>,
    /// The part the brush paints with, the one clicked last.
    pub active: Option<u32>,
    /// The part under the pointer in the list, drawn above the others.
    pub hovered: Option<u32>,
    /// Whether a drag over the model paints rather than turns the view.
    pub brushing: bool,
    /// The stroke going and where it last went down, in panel points.
    pub stroke: (bool, Option<Vec2>),
    pub cuts: Cuts,
    /// The line being drawn for a cut of its own, apart from the Line mode's.
    pub line: DrawnLine,
    cutting: Option<(PartsJob, Taken)>,
    flight: Option<Spot>,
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
        (selected, precision): (Option<ObjectId>, PartsPrecision),
        status: &mut Status,
    ) -> bool {
        if let Some(outcome) = self.cutting.as_mut().and_then(|(job, _)| job.poll())
            && let Some((_, taken)) = self.cutting.take()
        {
            *status = landing::land(scene, &taken, outcome);
            self.forget();
        }
        let object = selected.and_then(|id| scene.get(id));
        let painting = self.poll_painting(scene, object, precision);
        if let Some(object) = object.filter(|object| self.painting(object).is_some())
            && let Some(cut) = self.cuts.take_drawn(object, &mut self.line)
        {
            self.cuts.add_drawn(cut);
        }
        let held = self.stroke.0;
        let finding = match self.painting.as_mut() {
            Some((_, painting)) => {
                let finding = self.cuts.poll(painting, held);
                finding | self.cuts.poll_walks(painting) | self.cuts.poll_repaint(painting)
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
        let Some((_, painting)) = self.painting.as_mut() else {
            return false;
        };
        if starting && self.active.is_none() {
            self.active = painting.part_at(at);
        }
        let Some(label) = self.active else {
            return false;
        };
        painting.brush(at, radius_mm, label, erase)
    }

    /// Paints the ticked parts as one, the first ticked; answers whether any changed.
    pub fn merge_checked(&mut self) -> bool {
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
        if let Some([kept, gone]) = self.cuts.remove(index)
            && let Some(painting) = self.painting_mut()
        {
            let (into, merged) = (kept.min(gone), kept.max(gone));
            painting.merge(&[into, merged]);
            self.checked.retain(|label| *label != merged);
            self.active = self.active.filter(|label| *label != merged);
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
        let object = scene
            .get(id)
            .ok_or_else(|| anyhow!(tr!("cut-nothing-selected")))?;
        if self.painting(object).is_none() || self.cuts.is_empty() {
            return Err(anyhow!(tr!("cut-parts-no-cuts")));
        }
        let (cuts, mut own_joints) = self.cuts.asked();
        // The resin in hand opens every joint alike, a cut's own among them.
        for own in own_joints.iter_mut().flatten() {
            own.drift = joints.drift;
        }
        self.start_asked(scene, id, (cuts, joints, own_joints))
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
        let job = spawn_parts(PartsRequest {
            id,
            model: cut_model(object),
            cuts,
            joints,
            own_joints,
        });
        self.cutting = Some((job, Taken::of(object)));
        Ok(())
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
