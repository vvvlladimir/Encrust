//! A cut into parts held back until its joints are read, and, where any cut would be left
//! without its joint, until the user cuts anyway (`docs/features/shape.md`).

use anyhow::Result;
use core_joint::Joints;

use super::PartsTool;
use super::fits::Asked;
use crate::job::FitRead;
use crate::scene::{ObjectId, Scene};

/// What a cut asked for waits on.
#[derive(Debug)]
pub(super) struct Check {
    pub(super) joints: Joints,
    asked: Asked,
    plain: Option<Vec<usize>>,
}

impl Check {
    /// Whether the model, cuts and joint settings still match the requested cut.
    pub(super) fn holds(&self, wanted: &Asked) -> bool {
        self.asked.is_same(wanted)
    }

    /// Waits for the matching reads, then for confirmation if any cut loses its joint.
    pub(super) fn ready(&mut self, reads: Option<&[(Joints, FitRead)]>) -> bool {
        let Some(reads) = reads.filter(|_| self.plain.is_none()) else {
            return false;
        };
        let cuts: Vec<usize> = (reads.iter().enumerate())
            .filter(|(_, (_, read))| read.is_plain())
            .map(|(at, _)| at)
            .collect();
        if cuts.is_empty() {
            return true;
        }
        self.plain = Some(cuts);
        false
    }
}

impl PartsTool {
    /// Cuts model `id` into parts once its joints are read, if every cut takes the joint it
    /// asks; where one would not, the stage notice names it and waits.
    pub fn ask_start(&mut self, scene: &Scene, id: ObjectId, joints: Joints) -> Result<()> {
        let object = self.cuttable(scene, id)?;
        let joined = joints.kind.is_some()
            || (self.cuts.iter())
                .any(|cut| cut.joints.as_ref().is_some_and(|own| own.kind.is_some()));
        if !joined {
            self.cut_now(object, joints);
            return Ok(());
        }
        self.fits.forget_given_up();
        let asked = self.asked(object, &joints);
        self.check = Some(Box::new(Check {
            asked,
            joints,
            plain: None,
        }));
        Ok(())
    }

    /// The cuts, by index, a cut asked for would leave without their joint, while it waits.
    pub fn plain_cuts(&self) -> Option<&[usize]> {
        self.check.as_ref()?.plain.as_deref()
    }

    /// Makes the cut waiting on the cuts left plain.
    pub fn cut_anyway(&mut self, scene: &Scene, joints: &Joints) -> Result<()> {
        let Some(check) = self.check.take_if(|check| check.plain.is_some()) else {
            return Ok(());
        };
        if scene.selected() == Some(check.asked.id)
            && let Ok(object) = self.cuttable(scene, check.asked.id)
            && check.holds(&self.asked(object, joints))
        {
            return self.start(scene, object.id, check.joints);
        }
        Ok(())
    }

    /// Drops the cut waiting on its joints.
    pub fn keep_whole(&mut self) {
        self.check = None;
    }
}
