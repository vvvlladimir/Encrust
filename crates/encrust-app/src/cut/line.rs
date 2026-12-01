//! The line the Cut tool's Line mode draws on a model, and what a cut along it would leave each
//! side, read off the drawing thread (`docs/design/cutting.md`, "Preview").

use std::sync::Arc;

use core_engine::project::LineSettings;
use core_geometry::{CutLine, CutLineError, Transform, Vec3};
use serde::{Deserialize, Serialize};

use crate::i18n::tr;
use crate::job::{LineRead, LineReadJob, LineShown, spawn_line_read};
use crate::scene::{ObjectId, Scene, SceneObject, Taken};

/// The fewest points a closed line cuts along; an open one takes two.
pub const CLOSED_POINTS: usize = 3;

/// What the Cut tool cuts by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CutMode {
    /// A plane across X, Y or Z.
    #[default]
    Plane,
    /// A line drawn on the model: a knife while open, a loop once closed.
    Line,
    /// The parts the model is made of, or the part marked on it.
    Parts,
}

/// What a cut along the line drawn would leave each side, or why the line cannot cut.
#[derive(Debug, Clone)]
pub enum Preview {
    Shown(LineShown),
    Refused(String),
}

/// What a preview was read for: the line as drawn, the tool's settings and where the model
/// stood.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Read {
    drawn: u64,
    settings: LineSettings,
    transform: Transform,
}

/// A line drawn on one model, its points in the model's own coordinates so they move with it.
#[derive(Debug, Default)]
pub struct DrawnLine {
    on: Option<Taken>,
    points: Vec<Vec3>,
    closed: bool,
    /// Unit, plate coordinates: the way the view looked when the first point was put down.
    toward: Vec3,
    /// Counts every change of the points, so a preview knows which line it read.
    drawn: u64,
    /// The point a drag holds, by index.
    pub held: Option<usize>,
    shown: Option<(Read, Preview)>,
    reading: Option<(Read, LineReadJob)>,
}

/// A line as it was drawn, for the history.
#[derive(Debug, Clone)]
pub struct LineKept {
    on: Option<Taken>,
    points: Vec<Vec3>,
    closed: bool,
    toward: Vec3,
}

impl PartialEq for LineKept {
    fn eq(&self, other: &Self) -> bool {
        (&self.points, self.closed) == (&other.points, other.closed)
    }
}

impl DrawnLine {
    /// The line as it is drawn, to put back.
    pub fn keep(&self) -> LineKept {
        LineKept {
            on: self.on.clone(),
            points: self.points.clone(),
            closed: self.closed,
            toward: self.toward,
        }
    }

    /// Draws the line `kept` again.
    pub fn put_back(&mut self, kept: LineKept) {
        *self = Self {
            on: kept.on,
            points: kept.points,
            closed: kept.closed,
            toward: kept.toward,
            drawn: self.drawn + 1,
            ..Self::default()
        };
    }

    /// Whether the line is drawn on `object` as it is now.
    pub fn is_on(&self, object: &SceneObject) -> bool {
        self.on.as_ref().is_some_and(|on| on.is_model(object))
    }

    pub fn is_empty(&self) -> bool {
        self.points.is_empty()
    }

    pub fn is_closed(&self) -> bool {
        self.closed
    }

    pub fn len(&self) -> usize {
        self.points.len()
    }

    /// The points on `object`, plate coordinates; none where the line is drawn elsewhere.
    pub fn points_on(&self, object: &SceneObject) -> Vec<Vec3> {
        if !self.is_on(object) {
            return Vec::new();
        }
        let matrix = object.transform.to_matrix();
        let placed = self
            .points
            .iter()
            .map(|point| matrix.transform_point3(*point));
        placed.collect()
    }

    /// Puts the next point down at plate point `point` on `object`, seen along `toward`. A
    /// point on another model, or after the line was closed, starts a new line.
    pub fn add(&mut self, object: &SceneObject, point: Vec3, toward: Vec3) {
        if !self.is_on(object) || self.closed {
            *self = Self {
                on: Some(Taken::of(object)),
                toward,
                drawn: self.drawn,
                ..Self::default()
            };
        }
        if let Some(local) = local(object, point) {
            self.points.push(local);
            self.drawn += 1;
        }
    }

    /// Moves point `index` to plate point `point` on `object`, the model it is drawn on.
    pub fn move_point(&mut self, index: usize, object: &SceneObject, point: Vec3) {
        let (true, Some(local)) = (self.is_on(object), local(object, point)) else {
            return;
        };
        if let Some(held) = self.points.get_mut(index) {
            *held = local;
            self.drawn += 1;
        }
    }

    /// Puts a point down at plate point `point` of `object`, on the line, as its `index`th.
    pub fn insert(&mut self, index: usize, object: &SceneObject, point: Vec3) {
        if let (true, Some(local)) = (self.is_on(object), local(object, point)) {
            self.points.insert(index.min(self.points.len()), local);
            self.drawn += 1;
        }
    }

    /// Takes point `index` away; a closed line left with too few points opens again.
    pub fn remove(&mut self, index: usize) {
        if index < self.points.len() {
            self.points.remove(index);
            self.closed &= self.points.len() >= CLOSED_POINTS;
            self.held = None;
            self.drawn += 1;
        }
    }

    /// The line on `object` as it is drawn, plate coordinates: as the cut runs once read, and
    /// straight between its points until then.
    pub fn run_on(&self, object: &SceneObject) -> Vec<Vec3> {
        match self.read_line(object) {
            Some(read) => read.to_vec(),
            None => self.points_on(object),
        }
    }

    /// Joins the last point back to the first; answers whether it did, which takes
    /// [`CLOSED_POINTS`] and a line not closed yet.
    pub fn close(&mut self) -> bool {
        let closes = !self.closed && self.points.len() >= CLOSED_POINTS;
        if closes {
            self.closed = true;
            self.drawn += 1;
        }
        closes
    }

    /// Opens a closed line again, or takes its last point away; answers whether it did either.
    pub fn take_back(&mut self) -> bool {
        let took = std::mem::take(&mut self.closed) || self.points.pop().is_some();
        if took {
            self.drawn += 1;
        }
        took
    }

    /// Forgets the line and what was read of it.
    pub fn clear(&mut self) {
        *self = Self {
            drawn: self.drawn + 1,
            ..Self::default()
        };
    }

    /// The line on `object` to cut along as `settings` say, once it has the points it needs.
    pub fn cut_line(&self, object: &SceneObject, settings: &LineSettings) -> Option<CutLine> {
        let needed = if self.closed { CLOSED_POINTS } else { 2 };
        let points = self.points_on(object);
        (points.len() >= needed).then(|| CutLine {
            points,
            shape: settings.shape(self.closed, self.toward),
        })
    }

    /// What the last preview read of the line on `object` shows; it may be a step behind the
    /// line while the next one is read.
    pub fn shown(&self, object: &SceneObject) -> Option<&Preview> {
        let (_, preview) = self.shown.as_ref().filter(|_| self.is_on(object))?;
        Some(preview)
    }

    /// The model the line is drawn on, by id.
    pub fn object(&self) -> Option<ObjectId> {
        self.on.as_ref().map(|on| on.id)
    }

    /// The line on `object` as the cut runs along it, once read for the points as they are.
    pub fn read_line(&self, object: &SceneObject) -> Option<&[Vec3]> {
        match self.shown.as_ref().filter(|_| self.is_on(object))? {
            (read, Preview::Shown(shown)) if read.drawn == self.drawn => Some(&shown.line),
            _ => None,
        }
    }

    /// Keeps the preview up with the line and `settings`, reading it again once a drag lets go.
    /// Answers whether one is being read.
    pub fn poll(&mut self, scene: &Scene, settings: &LineSettings) -> bool {
        let object = self.on.as_ref().and_then(|on| scene.get(on.id));
        let wanted = object.and_then(|object| Some((object, self.cut_line(object, settings)?)));
        let Some((object, line)) = wanted else {
            self.reading = None;
            self.shown = None;
            return false;
        };
        let read = Read {
            drawn: self.drawn,
            settings: *settings,
            transform: object.transform,
        };
        if self.shown.as_ref().is_some_and(|(shown, _)| *shown == read) {
            self.reading = None;
            return false;
        }
        if let Some((reading, job)) = &mut self.reading
            && *reading == read
        {
            let Some(outcome) = job.poll() else {
                return true;
            };
            self.shown = Some((read, preview_of(outcome)));
            self.reading = None;
            return false;
        }
        if self.held.is_some() {
            return false;
        }
        let job = spawn_line_read(Arc::clone(&object.mesh), object.transform, line);
        self.reading = Some((read, job));
        true
    }
}

/// `point` in `object`'s own coordinates; `None` for a model scaled flat.
fn local(object: &SceneObject, point: Vec3) -> Option<Vec3> {
    Some(object.transform.inverse_matrix()?.transform_point3(point))
}

fn preview_of(outcome: LineRead) -> Preview {
    match outcome {
        LineRead::Shown(shown) => Preview::Shown(shown),
        LineRead::BadLine(why) => Preview::Refused(refusal(why)),
        LineRead::Failed(why) => Preview::Refused(why),
    }
}

/// Why a line cannot cut, in the window's language.
pub fn refusal(why: CutLineError) -> String {
    match why {
        CutLineError::TooFewPoints { needed, .. } => tr!("cut-line-too-few", count = needed),
        CutLineError::SelfCrossing => tr!("cut-line-crosses"),
        CutLineError::FlatLoop => tr!("cut-line-flat"),
        CutLineError::NoDirection => tr!("cut-line-no-direction"),
    }
}

#[cfg(test)]
mod tests;
