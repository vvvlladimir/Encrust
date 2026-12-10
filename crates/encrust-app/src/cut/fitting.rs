//! What the cut the tool is set to would take of the joint set, read off the drawing thread
//! before it is made (`docs/design/joints.md`, "What fits").

use std::sync::Arc;

use core_document::CutModel;
use core_geometry::Mesh;
use core_joint::{Joinable, Joints};

use crate::job::{CutBy, FitJob, FitRead, FitRequest, spawn_fit};
use crate::scene::ObjectId;

/// A cut with a joint to be asked what it takes.
pub struct Wanted {
    pub id: ObjectId,
    pub model: CutModel,
    pub by: CutBy,
    pub joints: Joints,
}

/// What a read was started for.
#[derive(Debug)]
struct Asked {
    id: ObjectId,
    model: CutModel,
    by: CutBy,
    joints: Joints,
}

impl Asked {
    /// Whether it is the cut `wanted` asks of, whatever the joint.
    fn same_cut(&self, wanted: &Wanted) -> bool {
        let (held, now) = (&self.model, &wanted.model);
        self.id == wanted.id && self.by == wanted.by && is_same_model(held, now)
    }

    fn is(&self, wanted: &Wanted) -> bool {
        self.joints == wanted.joints && self.same_cut(wanted)
    }
}

/// Whether two cuts start from the same bodies, standing alike.
pub(super) fn is_same_model(held: &CutModel, now: &CutModel) -> bool {
    let same = |a: &Option<Arc<Mesh>>, b: &Option<Arc<Mesh>>| match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    held.transform == now.transform
        && Arc::ptr_eq(&held.printed, &now.printed)
        && same(&held.cuts, &now.cuts)
        && same(&held.solid, &now.solid)
}

/// The last read, and the one under way.
#[derive(Debug, Default)]
pub struct Fitting {
    read: Option<(Asked, FitRead)>,
    reading: Option<(Asked, FitJob)>,
}

impl Fitting {
    /// Keeps the read up with `wanted`, one job at a time however fast it changes. Answers
    /// whether one is being read.
    pub fn poll(&mut self, wanted: Option<Wanted>) -> bool {
        let Some(wanted) = wanted else {
            *self = Self::default();
            return false;
        };
        if let Some((asked, job)) = &mut self.reading {
            // A joint on the same cut is waited for; another cut gives the read up.
            if asked.same_cut(&wanted) {
                let Some(read) = job.poll() else {
                    return true;
                };
                if let Some((asked, _)) = self.reading.take() {
                    self.read = Some((asked, read));
                }
            } else if job.poll().is_some() {
                self.reading = None;
            } else {
                job.give_up();
                return true;
            }
        }
        if self
            .read
            .as_ref()
            .is_some_and(|(asked, _)| asked.is(&wanted))
        {
            return false;
        }
        let held = self.held_for(&wanted);
        if held.is_none() {
            // What was read of another cut says nothing of this one.
            self.read = None;
        }
        let asked = Asked {
            id: wanted.id,
            model: wanted.model.clone(),
            by: wanted.by.clone(),
            joints: wanted.joints.clone(),
        };
        let job = spawn_fit(FitRequest {
            id: wanted.id,
            model: wanted.model,
            by: wanted.by,
            joints: wanted.joints,
            face: held.as_ref().map(|(_, face)| Arc::clone(face)),
            held: held.map(|(held, _)| held),
        });
        self.reading = Some((asked, job));
        true
    }

    /// The cut the last read made and its seam, where it is the one `wanted` asks of.
    fn held_for(&self, wanted: &Wanted) -> Option<(Arc<Joinable>, Arc<Mesh>)> {
        match self.read.as_ref()? {
            (asked, FitRead::Fits(shown)) if asked.same_cut(wanted) => {
                Some((Arc::clone(&shown.held), Arc::clone(&shown.face)))
            }
            _ => None,
        }
    }

    /// What the last read found of the kind `joints` is set to; it may be a step behind its
    /// sizes while they are read again.
    pub fn read_for(&self, joints: &Joints) -> Option<&FitRead> {
        let (asked, read) = self.read.as_ref()?;
        (asked.joints.kind == joints.kind).then_some(read)
    }
}
