//! What every cut of the Parts mode would take of its joint, read off the drawing thread from
//! the Cuts step on and kept while the model is away (`kept.rs`).

mod kept;

pub(super) use kept::Fits;

use core_document::CutModel;
use core_geometry::CutLine;
use core_joint::{Drift, Joints};

use super::{PartsStep, PartsTool};
use crate::cut::cut_model;
use crate::cut::fitting::is_same_model;
use crate::job::FitRead;
use crate::scene::{ObjectId, SceneObject};

/// The cuts asked, and the joints of each.
#[derive(Debug, Clone)]
pub(super) struct Asked {
    pub id: ObjectId,
    model: CutModel,
    loops: Vec<Vec<CutLine>>,
    joints: Vec<Joints>,
}

impl Asked {
    pub(super) fn same_cuts(&self, other: &Self) -> bool {
        self.id == other.id && self.loops == other.loops && is_same_model(&self.model, &other.model)
    }

    pub(super) fn is_same(&self, other: &Self) -> bool {
        self.same_cuts(other) && self.joints == other.joints
    }
}

impl PartsTool {
    /// The geometry and effective joints a read or a cut asks for.
    pub(super) fn asked(&self, object: &SceneObject, joints: &Joints) -> Asked {
        let of =
            |cut: &super::PartCut| with_drift(cut.joints.as_ref().unwrap_or(joints), joints.drift);
        let joints: Vec<Joints> = self.cuts.iter().map(of).collect();
        Asked {
            id: object.id,
            model: cut_model(object),
            loops: self.cuts.loops(),
            joints,
        }
    }

    /// Reads what the cuts of `object` take of their joints, `joints` where they have none of
    /// their own, from the Cuts step on; what was read stays while another model is selected,
    /// another step shown or nothing. Answers whether any is being read.
    pub(in crate::cut) fn poll_fits(
        &mut self,
        object: Option<&SceneObject>,
        joints: &Joints,
    ) -> bool {
        let painted =
            object.and_then(|object| self.painting(object).map(|painting| (object, painting)));
        let needed = self.step != PartsStep::Parts || self.check.is_some();
        let shown = painted.filter(|_| needed && !self.is_busy());
        let Some((object, painting)) = shown.filter(|_| !self.cuts.is_empty()) else {
            self.check = None;
            self.fits.collect(None);
            return self.fits.is_busy();
        };
        if self.is_painting(object) || self.cuts.is_settling(painting.painted()) {
            self.check = None;
            self.fits.collect(None);
            return self.fits.is_busy();
        }
        let wanted = self.asked(object, joints);
        let check = self.check.take().filter(|check| check.holds(&wanted));
        let reading = self.fits.poll(&wanted);
        if let Some(mut check) = check {
            if !reading && check.ready(self.fits.current(&wanted)) {
                self.cut_now(object, check.joints);
            } else {
                self.check = Some(check);
            }
        }
        reading
    }

    /// Whether what the cuts take of their joints is being read while the Joints step shows,
    /// or before a cut asked for.
    pub fn reads_fits(&self) -> bool {
        let shown = self.step == PartsStep::Joints || self.check.is_some();
        shown && self.fits.is_busy()
    }

    /// Stops the read under way, and the cut waiting on it; the same cuts and joints are not
    /// read again.
    pub fn give_up_fits(&mut self) {
        self.fits.give_up();
        self.check = None;
    }

    /// What each cut takes of its joint, in their order, as last read, while a newer read is
    /// made; none but at the Joints step.
    pub fn fits(&self) -> impl Iterator<Item = &FitRead> {
        let joining = self.step == PartsStep::Joints;
        self.last_reads().filter(move |_| joining)
    }

    /// Chooses the next cut after the chosen one that its joint leaves plain, with its own
    /// joint shown, and brings the camera round to it; the first again after the last.
    pub fn go_to_plain(&mut self) {
        let plain: Vec<usize> = (self.fits().enumerate())
            .filter_map(|(index, read)| read.is_plain().then_some(index))
            .collect();
        let chosen = self.cuts.chosen;
        let next = plain
            .iter()
            .find(|at| Some(**at) > chosen)
            .or(plain.first());
        if let Some(&index) = next {
            self.choose_cut(index);
            self.joints_for = super::JointsFor::Chosen;
        }
    }

    /// The last read, while it is of as many cuts as stand.
    fn last_reads(&self) -> impl Iterator<Item = &FitRead> {
        let read = self.fits.read.iter();
        let read = read.filter(|(asked, _)| asked.loops.len() == self.cuts.len());
        read.flat_map(|(_, reads)| reads).map(|(_, read)| read)
    }

    /// What cut `index` takes of the kind `joints` is set to; it may be a step behind its sizes.
    pub fn fit_of(&self, index: usize, joints: &Joints) -> Option<&FitRead> {
        let (asked, reads) = self.fits.read.as_ref()?;
        let line = self.cuts.get(index)?.rings();
        let (read_for, read) =
            (asked.loops.get(index) == Some(&line)).then(|| reads.get(index))??;
        (read_for.kind == joints.kind).then_some(read)
    }
}

/// `joints` on the resin in hand, which opens every joint alike, a cut's own among them.
pub(super) fn with_drift(joints: &Joints, drift: Drift) -> Joints {
    Joints {
        drift,
        ..joints.clone()
    }
}

#[cfg(test)]
mod tests;
