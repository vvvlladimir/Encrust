//! The cuts of the Parts mode: those found between the parts painted, kept for the painting
//! they were found on, then those drawn by hand.

use std::sync::Arc;

use core_document::PartsLoop;
use core_edit::PartCuts;
use core_geometry::{CutLine, LineShape, Vec3};
use core_joint::Joints;

mod course;
mod kept;
mod repaint;

use course::Course;
pub use kept::CutsKept;
use repaint::Repaint;

use super::Painting;
use crate::cut::{CLOSED_POINTS, DrawnLine};
use crate::job::{LoopsJob, Walk, WalkJob, spawn_loops, spawn_walk};
use crate::scene::SceneObject;

/// One cut into parts: a loop.
#[derive(Debug, Clone, PartialEq)]
pub struct PartCut {
    course: Course,
    /// The parts it parts by label, the one it takes off first; none for one drawn by hand.
    pub parts: Option<[u32; 2]>,
    /// Its own joints, where they are not those of every cut.
    pub joints: Option<Joints>,
    /// The points the painting is painted along.
    painted: Vec<Vec3>,
    /// Whether its points were changed by hand.
    moved: bool,
    /// Whether its own joint's fixings are put down by hand.
    by_hand: bool,
}

impl PartCut {
    /// Along the border `found` runs on, parting `parts` by label.
    fn found(found: PartsLoop, parts: [u32; 2]) -> Self {
        Self::of(
            Course::along(&found.line.points, &found.handles, found.closed),
            Some(parts),
        )
    }

    fn of(course: Course, parts: Option<[u32; 2]>) -> Self {
        Self {
            painted: course.points().to_vec(),
            course,
            parts,
            joints: None,
            moved: false,
            by_hand: false,
        }
    }

    /// The pieces it is drawn as, plate mm: over the model, straight where a moved point's runs
    /// are not walked yet; an arc stays open.
    pub fn pieces(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        self.course.pieces()
    }

    /// Whether its own joint's fixings are put down by hand.
    pub fn by_hand(&self) -> bool {
        self.by_hand
    }

    /// The points it is moved by, plate mm.
    pub fn points(&self) -> &[Vec3] {
        self.course.points()
    }

    /// The loop, as the one ring a drawn loop is kept as: the points its line is walked
    /// through, which the cut walks again.
    pub(super) fn rings(&self) -> Vec<CutLine> {
        vec![CutLine {
            points: self.course.cut_through(),
            shape: LineShape::Loop,
        }]
    }
}

/// The cuts a model is to be cut into parts along.
#[derive(Debug, Default)]
pub struct Cuts {
    found: Vec<PartCut>,
    /// The painting `found` was found for.
    found_for: Option<u64>,
    /// The painting being read for its loops, and the label of each part numbered from 0.
    finding: Option<(u64, LoopsJob, Vec<u32>)>,
    drawn: Vec<PartCut>,
    /// The lines being walked over the model.
    walking: Option<(Vec<Walk>, WalkJob)>,
    repainting: Option<Repaint>,
    /// The painting a moved cut left, whose loops leave the moved cuts as they are.
    keep_for: Option<u64>,
    /// The cut picked in the list, by index.
    pub chosen: Option<usize>,
    /// The point of the chosen cut a drag holds, by index.
    pub held: Option<usize>,
    /// Whether clicks on the model draw a cut of its own.
    pub drawing: bool,
}

impl Cuts {
    pub fn len(&self) -> usize {
        self.found.len() + self.drawn.len()
    }

    /// The cuts drawn by hand, each taking off one part more than the painting has.
    pub fn drawn_count(&self) -> usize {
        self.drawn.len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn get(&self, index: usize) -> Option<&PartCut> {
        self.iter().nth(index)
    }

    fn get_mut(&mut self, index: usize) -> Option<&mut PartCut> {
        self.found.iter_mut().chain(&mut self.drawn).nth(index)
    }

    /// Every cut in the order it is made: those found, then those drawn.
    pub fn iter(&self) -> impl Iterator<Item = &PartCut> {
        self.found.iter().chain(&self.drawn)
    }

    /// Whether the loops of the painting as it is are still being found.
    pub fn is_finding(&self) -> bool {
        self.finding.is_some()
    }

    /// Finds the loops of `painting` again once it has changed and no stroke is `held`; answers
    /// whether they are being found.
    pub(super) fn poll(&mut self, painting: &Painting, held: bool) -> bool {
        let now = painting.painted();
        if let Some((found_for, job, labels)) = &mut self.finding {
            if *found_for != now {
                self.finding = None;
            } else if let Some(found) = job.poll() {
                let label = |number: u32| labels.get(number as usize).copied().unwrap_or(number);
                let found = (found.into_iter())
                    .map(|found| {
                        let parts = found.parts.map(label);
                        PartCut::found(found, parts)
                    })
                    .collect();
                // A drawn cut chosen stays chosen; a found one is gone with its painting.
                (self.found_for, self.finding) = (Some(now), None);
                if self.keep_for == Some(now) {
                    self.take_beside(found);
                    return false;
                }
                let drawn = (self.chosen).and_then(|at| at.checked_sub(self.found.len()));
                self.found = found;
                self.chosen = drawn.map(|at| at + self.found.len());
                return false;
            } else {
                return true;
            }
        }
        if self.found_for == Some(now) || held {
            return false;
        }
        let (segments, labels) = painting.segments();
        let job = spawn_loops(Arc::clone(&painting.paintable.mesh), segments);
        self.finding = Some((now, job, labels));
        true
    }

    /// Walks over `painting`'s model every cut not walked as it is, once no point is held;
    /// answers whether any is being walked.
    pub(super) fn poll_walks(&mut self, painting: &Painting) -> bool {
        if let Some((lines, job)) = &mut self.walking {
            let Some(walked) = job.poll() else {
                return true;
            };
            let mut walked = walked.into_iter();
            for line in std::mem::take(lines) {
                // One that cannot be walked stays straight, not asked for again.
                let run = walked
                    .next()
                    .flatten()
                    .unwrap_or_else(|| line.points.clone());
                for cut in self.found.iter_mut().chain(&mut self.drawn) {
                    cut.course.take_walk(&line.points, &run);
                }
            }
            self.walking = None;
        }
        if self.held.is_some() {
            return false;
        }
        let unwalked = self.iter().flat_map(|cut| cut.course.unwalked());
        let lines: Vec<Walk> = unwalked
            .map(|points| Walk {
                points,
                closed: false,
            })
            .collect();
        if lines.is_empty() {
            return false;
        }
        let job = spawn_walk(&painting.paintable, lines.clone());
        self.walking = Some((lines, job));
        true
    }

    /// Takes cut `index` away; answers the parts it parted, for a cut found between two.
    pub(super) fn remove(&mut self, index: usize) -> Option<[u32; 2]> {
        self.chosen = None;
        if index < self.found.len() {
            return self.found.remove(index).parts;
        }
        let drawn = index - self.found.len();
        if drawn < self.drawn.len() {
            self.drawn.remove(drawn);
        }
        None
    }

    /// Moves point `point` of cut `cut` to plate point `at`.
    pub(super) fn move_point(&mut self, (cut, point): (usize, usize), at: Vec3) {
        let Some(cut) = self.get_mut(cut).filter(|cut| point < cut.points().len()) else {
            return;
        };
        cut.course.move_point(point, at);
        cut.moved = true;
    }

    /// Puts a point down at plate point `at`, on piece `piece` of cut `cut`, which runs as it
    /// did.
    pub(super) fn insert_point(&mut self, cut: usize, piece: usize, at: Vec3) {
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        let was_painted = cut.painted == cut.points();
        cut.course.insert_point(piece, at);
        if was_painted {
            cut.painted = cut.points().to_vec();
        }
        cut.moved = true;
    }

    /// Takes point `point` of cut `cut` away, unless it has no more than a loop needs.
    pub(super) fn remove_point(&mut self, (cut, point): (usize, usize)) {
        self.held = None;
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        let count = cut.points().len();
        if count > CLOSED_POINTS && point < count {
            cut.course.remove_point(point);
            cut.moved = true;
        }
    }

    /// The loop drawn on `object` once it is closed while a cut is being drawn, which clears it.
    pub(super) fn take_drawn(
        &mut self,
        object: &SceneObject,
        line: &mut DrawnLine,
    ) -> Option<PartCut> {
        if !self.drawing || !line.is_closed() || !line.is_on(object) {
            return None;
        }
        let points = line.points_on(object);
        line.clear();
        self.drawing = false;
        Some(PartCut::of(Course::new(points, true), None))
    }

    pub(super) fn set_joints(&mut self, index: usize, joints: Option<Joints>) {
        if let Some(cut) = self.get_mut(index) {
            cut.joints = joints;
        }
    }

    pub(super) fn set_by_hand(&mut self, index: usize, on: bool) {
        if let Some(cut) = self.get_mut(index) {
            cut.by_hand = on;
        }
    }

    pub(super) fn add_drawn(&mut self, cut: PartCut) {
        self.drawn.push(cut);
        self.chosen = Some(self.len() - 1);
    }

    /// Each cut's loop.
    pub(super) fn loops(&self) -> Vec<Vec<CutLine>> {
        self.iter().map(PartCut::rings).collect()
    }

    /// Whether a cut is still changing or waiting for its surface path.
    pub fn is_settling(&self, painted: u64) -> bool {
        self.found_for != Some(painted)
            || self.held.is_some()
            || self.is_finding()
            || self.repainting.is_some()
            || self.walking.is_some()
            || self.iter().any(|cut| !cut.course.is_walked())
    }

    /// What the cuts ask of a cut into parts: their loops, and each one's own joints.
    pub(super) fn asked(&self) -> (PartCuts, Vec<Option<Joints>>) {
        let loops = self.loops();
        let own = self.iter().map(|cut| cut.joints.clone()).collect();
        (PartCuts::Drawn { loops }, own)
    }
}
