//! Painting a model into parts off the drawing thread, once it is asked for: reading it, then
//! painting what was read at another precision.

use core_edit::PartsPrecision;

use super::{Cuts, Painting, PartsTool};
use crate::cut::cut_model;
use crate::job::{Counted, LevelJob, PaintRead, spawn_level, spawn_paint};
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

    /// Gives up on the painting going. Answers the precision painted until now, where it was
    /// another precision of a painting, which stands.
    pub fn cancel_painting(&mut self) -> Option<PartsPrecision> {
        self.reading = None;
        self.levelling.take()?;
        (self.painting.as_ref()).map(|(_, painting)| painting.precision())
    }

    /// Takes what was read or painted, and lets a painting of a model no longer there or no
    /// longer standing so go; starts painting `selected` at `precision` where it is painted at
    /// another. Answers whether any is going.
    pub(super) fn poll_painting(
        &mut self,
        scene: &Scene,
        selected: Option<&SceneObject>,
        precision: PartsPrecision,
    ) -> bool {
        let gone = |on: &Taken| !scene.get(on.id).is_some_and(|object| on.stands_as(object));
        let on = [
            self.painting.as_ref().map(|(on, _)| on),
            self.reading.as_ref().map(|(on, _)| on),
            self.refused.as_ref().map(|(on, _)| on),
        ];
        if on.into_iter().flatten().any(gone) {
            self.forget();
        }
        self.take_read();
        self.take_level(precision);
        if selected.is_some_and(|object| self.painting(object).is_some()) {
            self.level(precision);
        }
        if let Some((_, painting)) = self.painting.as_mut() {
            painting.refresh();
        }
        self.reading.is_some() || self.levelling.is_some()
    }

    fn take_read(&mut self) {
        if let Some(read) = self.reading.as_mut().and_then(|(_, job)| job.poll())
            && let Some((taken, _)) = self.reading.take()
        {
            match read {
                PaintRead::Read(paintable, level) => {
                    self.painting = Some((taken, Painting::new(paintable, level)));
                }
                PaintRead::Failed(why) => self.refused = Some((taken, why)),
            }
        }
    }

    fn take_level(&mut self, precision: PartsPrecision) {
        let Some(level) = self.levelling.as_mut().and_then(LevelJob::poll) else {
            return;
        };
        self.levelling = None;
        if let Some((_, painting)) = self.painting.as_mut()
            && let Some(level) = level.filter(|level| level.precision == precision)
        {
            painting.repaint(level);
            (self.checked, self.active) = (Vec::new(), None);
        }
    }

    /// Paints the model again at `precision`: at once where it was painted so before, else
    /// off the drawing thread, the painting as it was until then.
    fn level(&mut self, precision: PartsPrecision) {
        let Some((_, painting)) = self.painting.as_mut() else {
            return;
        };
        if painting.precision() == precision || self.levelling.is_some() {
            return;
        }
        match painting.level(precision) {
            Some(level) => {
                painting.repaint(level);
                (self.checked, self.active) = (Vec::new(), None);
            }
            None => {
                self.levelling = Some(spawn_level(&painting.paintable, precision));
            }
        }
    }

    /// Lets go of the painting, its cuts and what was picked in it.
    pub(super) fn forget(&mut self) {
        (self.painting, self.reading, self.refused) = (None, None, None);
        self.levelling = None;
        self.cuts = Cuts::default();
        self.line.clear();
        (self.checked, self.active, self.hovered) = (Vec::new(), None, None);
    }
}
