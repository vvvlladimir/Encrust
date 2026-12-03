//! What every cut of the Parts mode would take of its joint, read off the drawing thread: its
//! seam from the Cuts step on, so the Joints step only asks the seams.

use core_document::CutModel;
use core_geometry::CutLine;
use core_joint::{Drift, Joints};

use super::{PartsStep, PartsTool};
use crate::cut::cut_model;
use crate::cut::fitting::is_same_model;
use crate::job::{FitRead, PartsFitJob, PartsFitRead, PartsFitRequest, spawn_parts_fit};
use crate::scene::{ObjectId, SceneObject};

/// The cuts asked, and the joints of each.
#[derive(Debug, Clone)]
struct Asked {
    id: ObjectId,
    model: CutModel,
    loops: Vec<Vec<CutLine>>,
    joints: Vec<Joints>,
}

impl Asked {
    fn same_cuts(&self, other: &Self) -> bool {
        self.id == other.id && self.loops == other.loops && is_same_model(&self.model, &other.model)
    }

    fn is_same(&self, other: &Self) -> bool {
        self.same_cuts(other) && self.joints == other.joints
    }
}

/// The last read, the one under way, and the one given up, not read again until asked otherwise.
#[derive(Debug, Default)]
pub(super) struct Fits {
    read: Option<(Asked, PartsFitRead)>,
    reading: Option<(Asked, PartsFitJob)>,
    given_up: Option<Asked>,
}

impl Fits {
    /// Keeps the read up with `wanted`, one job at a time; answers whether one is being read.
    fn poll(&mut self, wanted: Asked) -> bool {
        if let Some((asked, job)) = &mut self.reading {
            let is_wanted = asked.same_cuts(&wanted);
            if !is_wanted {
                job.give_up();
            }
            let Some(read) = job.poll() else {
                return true;
            };
            if let Some((asked, _)) = self.reading.take().filter(|_| is_wanted) {
                self.read = Some((asked, read));
            }
        }
        self.read = (self.read.take()).filter(|(asked, _)| asked.same_cuts(&wanted));
        let read = self.read.as_ref();
        if read.is_some_and(|(asked, _)| asked.joints == wanted.joints) {
            return false;
        }
        self.given_up = self.given_up.take().filter(|given| given.is_same(&wanted));
        if self.given_up.is_some() {
            return false;
        }
        let job = spawn_parts_fit(PartsFitRequest {
            id: wanted.id,
            model: wanted.model.clone(),
            loops: wanted.loops.clone(),
            joints: wanted.joints.clone(),
            held: read.map(|(_, read)| read.clone()),
        });
        self.reading = Some((wanted, job));
        true
    }
}

impl PartsTool {
    /// Reads what the cuts of `object` take of their joints, `joints` where they have none of
    /// their own: the seams alone at the Cuts step, the joints at the Joints step. Answers
    /// whether any is being read.
    pub(in crate::cut) fn poll_fits(
        &mut self,
        object: Option<&SceneObject>,
        joints: &Joints,
    ) -> bool {
        let painted = object.filter(|object| self.painting(object).is_some());
        let shown = painted.filter(|_| self.step != PartsStep::Parts && !self.is_busy());
        let Some(object) = shown.filter(|_| !self.cuts.is_empty()) else {
            self.fits = Fits::default();
            return false;
        };
        // A cut being dragged, or the loops found again, would be read only to be thrown away.
        if self.cuts.is_settling() {
            return false;
        }
        let joining = self.step == PartsStep::Joints;
        let of = |cut: &super::PartCut| match joining {
            true => with_drift(cut.joints.as_ref().unwrap_or(joints), joints.drift),
            false => Joints {
                kind: None,
                ..joints.clone()
            },
        };
        let joints: Vec<Joints> = self.cuts.iter().map(of).collect();
        self.fits.poll(Asked {
            id: object.id,
            model: cut_model(object),
            loops: self.cuts.loops(),
            joints,
        })
    }

    /// Whether what the cuts take of their joints is being read while the Joints step shows.
    pub fn reads_fits(&self) -> bool {
        self.step == PartsStep::Joints && self.fits.reading.is_some()
    }

    /// Stops the read under way; the same cuts and joints are not read again.
    pub fn give_up_fits(&mut self) {
        self.fits.given_up = self.fits.reading.take().map(|(asked, _)| asked);
    }

    /// What each cut takes of its joint, in their order, as last read; none but at the Joints
    /// step.
    pub fn fits(&self) -> impl Iterator<Item = &FitRead> {
        let joining = self.step == PartsStep::Joints;
        let read =
            (self.fits.read.iter().filter(move |_| joining)).flat_map(|(_, read)| &read.reads);
        read.map(|(_, read)| read)
    }

    /// What cut `index` takes of the kind `joints` is set to; it may be a step behind its sizes.
    pub fn fit_of(&self, index: usize, joints: &Joints) -> Option<&FitRead> {
        let (read_for, read) = self.fits.read.as_ref()?.1.reads.get(index)?;
        (read_for.kind == joints.kind).then_some(read)
    }
}

fn with_drift(joints: &Joints, drift: Drift) -> Joints {
    Joints {
        drift,
        ..joints.clone()
    }
}

#[cfg(test)]
mod tests;
