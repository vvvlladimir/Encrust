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
pub(super) enum Check {
    /// The read of model `id`'s joints, `joints` those of every cut without its own.
    Reading { id: ObjectId, joints: Joints },
    /// The user, for the cuts, by index, that would be left without their joint as `asked`.
    Plain {
        joints: Joints,
        asked: Box<Asked>,
        cuts: Vec<usize>,
    },
}

impl Check {
    /// Whether it still stands for `wanted`: the read for the same model, or the cuts named
    /// while nothing has changed.
    pub(super) fn holds(&self, wanted: &Asked) -> bool {
        match self {
            Self::Reading { id, .. } => *id == wanted.id,
            Self::Plain { asked, .. } => asked.is_same(wanted),
        }
    }

    /// Once `reads` of `wanted` are in, the joints to cut with where no cut is left plain;
    /// else the check, naming those that are.
    pub(super) fn settled(self, reads: Option<&[(Joints, FitRead)]>, wanted: Asked) -> Settled {
        let (Self::Reading { joints, .. }, Some(reads)) = (&self, reads) else {
            return Settled::Waits(self);
        };
        let cuts: Vec<usize> = (reads.iter().enumerate())
            .filter(|(_, (_, read))| read.is_plain())
            .map(|(at, _)| at)
            .collect();
        if cuts.is_empty() {
            return Settled::Cut(joints.clone());
        }
        Settled::Waits(Self::Plain {
            joints: joints.clone(),
            asked: Box::new(wanted),
            cuts,
        })
    }
}

/// What a check comes to once looked at: the cut to make, with the joints of every cut
/// without its own, or still a wait.
pub(super) enum Settled {
    Cut(Joints),
    Waits(Check),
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
        self.check = Some(Check::Reading { id, joints });
        Ok(())
    }

    /// The cuts, by index, a cut asked for would leave without their joint, while it waits.
    pub fn plain_cuts(&self) -> Option<&[usize]> {
        match &self.check {
            Some(Check::Plain { cuts, .. }) => Some(cuts),
            _ => None,
        }
    }

    /// Makes the cut waiting on the cuts left plain.
    pub fn cut_anyway(&mut self, scene: &Scene) -> Result<()> {
        let Some(Check::Plain { joints, asked, .. }) = self.check.take() else {
            return Ok(());
        };
        self.start(scene, asked.id, joints)
    }

    /// Drops the cut waiting on its joints.
    pub fn keep_whole(&mut self) {
        self.check = None;
    }
}
