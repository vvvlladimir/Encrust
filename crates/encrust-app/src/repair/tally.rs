use core_supports::Resurfaced;

use super::and_regrew;
use crate::i18n::tr;
use crate::scene::{ObjectId, Scene};
use crate::status::Status;

/// What the repairs started together came to, for the last to end to tell of them all.
#[derive(Debug, Default)]
pub struct Tally {
    pub started: usize,
    /// How many of those that ended left their model sound.
    mended: usize,
    /// What they did to the supports of their models.
    pub supports: Resurfaced,
}

impl Tally {
    /// Of `started` repairs, none ended yet.
    pub fn of(started: usize) -> Self {
        Self {
            started,
            ..Self::default()
        }
    }

    /// Counts the repair of `id` that ended with `status`; answers whether its model is sound,
    /// `None` where it is gone.
    pub fn count(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        (status, supports): (&Status, Resurfaced),
    ) -> Option<bool> {
        self.supports += supports;
        let sound = scene.get(id).map(|object| object.summary.is_sound());
        self.mended += usize::from(sound == Some(true) && !status.is_error());
        sound
    }

    /// What is said once all have ended, the `last` of them with that: of them all where there
    /// were several and supports went or grew again, an error unless every model was mended.
    pub fn told(&self, last: Status) -> Status {
        if self.started <= 1 || self.supports == Resurfaced::default() {
            return last;
        }
        let (mended, total) = (self.mended, self.started);
        let said = match self.supports.removed {
            0 => tr!("repair-several", mended = mended, total = total),
            count => tr!(
                "repair-several-removed-supports",
                mended = mended,
                total = total,
                count = count
            ),
        };
        let said = and_regrew(said, self.supports.regrown);
        if mended < total {
            Status::Error(said)
        } else {
            Status::Info(said)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tally(started: usize, mended: usize, (removed, regrown): (usize, usize)) -> Tally {
        Tally {
            started,
            mended,
            supports: Resurfaced { removed, regrown },
        }
    }

    fn told(tally: &Tally) -> Status {
        tally.told(Status::Info("the last".to_owned()))
    }

    #[test]
    fn several_repairs_tell_of_the_supports_of_them_all() {
        let grown_again = told(&tally(2, 2, (0, 1)));
        assert_eq!(
            grown_again.text(),
            "Repaired 2 of 2 models; 1 support edited by hand was regrown"
        );
        let one_open = told(&tally(3, 2, (5, 0)));
        assert_eq!(
            one_open.text(),
            "Repaired 2 of 3 models, removed 5 supports"
        );
        assert!(one_open.is_error(), "a model was left broken");
    }

    #[test]
    fn one_repair_or_several_that_touched_no_support_leave_the_last_said() {
        assert_eq!(told(&tally(1, 1, (4, 0))).text(), "the last");
        assert_eq!(told(&tally(2, 2, (0, 0))).text(), "the last");
    }
}
