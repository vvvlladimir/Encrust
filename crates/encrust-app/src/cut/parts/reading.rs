//! Painting a model into parts off the drawing thread, once it is asked for: reading it, then
//! painting what was read at another precision.

use core_edit::PartsPrecision;

use super::{Painting, PartsTool, Stroke};
use crate::cut::cut_model;
use crate::job::{Counted, Level, LevelJob, PaintRead, spawn_level, spawn_paint};
use crate::scene::{Scene, SceneObject, Taken};

impl PartsTool {
    /// Starts painting `object` into parts at `precision`, in place of any other painting.
    pub fn start_painting(&mut self, object: &SceneObject, precision: PartsPrecision) {
        self.forget();
        let job = spawn_paint(object.id, cut_model(object), precision);
        self.reading = Some((Taken::of(object), job));
    }

    /// Whether `object` is being read or painted.
    pub fn is_painting(&self, object: &SceneObject) -> bool {
        let reading = (self.reading.as_ref()).is_some_and(|(on, _)| on.stands_as(object));
        reading || (self.levelling.is_some() && self.painting(object).is_some())
    }

    /// How far the painting going has got, none where none is and `Some(None)` before it counts.
    pub fn painting_counted(&self) -> Option<Option<Counted>> {
        match (&self.reading, &self.levelling) {
            (Some((_, job)), _) => Some(job.counted()),
            (None, Some(job)) => Some(job.counted().map(Counted::of_its_step)),
            (None, None) => None,
        }
    }

    /// Gives up on the painting going; a painting that stands stays as it is.
    pub fn cancel_painting(&mut self) {
        (self.reading, self.wanted, self.levelling) = (None, None, None);
    }

    /// The precision `object` is painted at or is to be painted at again, where it is painted.
    pub fn precision(&self, object: &SceneObject) -> Option<PartsPrecision> {
        let painting = self.painting(object)?;
        Some(self.wanted.unwrap_or(painting.precision()))
    }

    /// Asks for the painting to be painted again at `precision`.
    pub fn want(&mut self, precision: PartsPrecision) {
        let painted = self.painting.as_ref().map(|(_, painting)| painting);
        self.wanted = painted
            .filter(|painting| painting.precision() != precision)
            .map(|_| precision);
        self.levelling = None;
    }

    /// Takes what was read or painted, and puts a painting of a model no longer there or no
    /// longer standing so by; paints `selected` again where another precision is wanted.
    /// Answers whether any is going.
    pub(super) fn poll_painting(&mut self, scene: &Scene, selected: Option<&SceneObject>) -> bool {
        self.settle_on(scene);
        self.take_read();
        self.take_level();
        if selected.is_some_and(|object| self.painting(object).is_some()) {
            self.level();
        }
        self.reading.is_some() || self.levelling.is_some()
    }

    /// Puts the painting by once its model no longer stands, and takes the one put by up again
    /// once its model does.
    fn settle_on(&mut self, scene: &Scene) {
        let on = [
            self.painting.as_ref().map(|(on, _)| on),
            self.reading.as_ref().map(|(on, _)| on),
            self.refused.as_ref().map(|(on, _)| on),
        ];
        let is_gone = (on.iter().flatten()).any(|on| !on.is_current(scene));
        let is_free = is_gone || on.iter().all(Option::is_none);
        let returns = self
            .resting
            .as_ref()
            .is_some_and(|(on, ..)| on.is_current(scene));
        let back = (is_free && returns).then(|| self.resting.take()).flatten();
        if is_gone {
            self.forget();
        }
        if let Some((on, painting, cuts)) = back {
            (self.painting, self.cuts) = (Some((on, painting)), cuts);
        }
    }

    fn take_read(&mut self) {
        if let Some(read) = self.reading.as_mut().and_then(|(_, job)| job.poll())
            && let Some((taken, _)) = self.reading.take()
        {
            match read {
                PaintRead::Read(paintable, level) => {
                    self.sessions += 1;
                    let mut painting = Painting::new(paintable, level);
                    painting.session = self.sessions;
                    self.painting = Some((taken, painting));
                }
                PaintRead::Failed(why) => self.refused = Some((taken, why)),
            }
        }
    }

    fn take_level(&mut self) {
        let Some(level) = self.levelling.as_mut().and_then(LevelJob::poll) else {
            return;
        };
        self.levelling = None;
        match level {
            Some(level) => self.repaint(level),
            None => self.wanted = None,
        }
    }

    /// Paints the model again at the precision wanted: at once where it was painted so before,
    /// else off the drawing thread, the painting as it was until then.
    fn level(&mut self) {
        let Some(((_, painting), precision)) = self.painting.as_ref().zip(self.wanted) else {
            return;
        };
        if self.levelling.is_some() {
            return;
        }
        match painting.level(precision) {
            Some(level) => self.repaint(level),
            None => self.levelling = Some(spawn_level(&painting.paintable, precision)),
        }
    }

    fn repaint(&mut self, level: Level) {
        self.before_edit();
        self.wanted = None;
        (self.checked, self.active) = (Vec::new(), None);
        self.repainted = Some(level.precision);
        if let Some(painting) = self.painting_mut() {
            painting.repaint(level);
        }
    }

    /// The precision the painting was painted at again since it was last asked.
    pub(in crate::cut) fn take_repainted(&mut self) -> Option<PartsPrecision> {
        self.repainted.take()
    }

    /// Puts the painting and its cuts by, and lets go of what was picked in it.
    pub(super) fn forget(&mut self) {
        let cuts = std::mem::take(&mut self.cuts);
        if let Some((on, painting)) = self.painting.take() {
            self.resting = Some((on, painting, cuts));
        }
        (self.reading, self.refused) = (None, None);
        (self.wanted, self.levelling) = (None, None);
        (self.unrecorded, self.stroke) = (None, Stroke::default());
        self.line.clear();
        (self.checked, self.active, self.hovered) = (Vec::new(), None, None);
    }
}
