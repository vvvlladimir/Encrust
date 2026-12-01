//! The cuts of the Parts mode: those found between the parts painted, kept for the painting
//! they were found on, then those drawn by hand.

use std::sync::Arc;

use core_edit::PartCuts;
use core_geometry::{CutLine, LineShape, Scalar, Vec3};
use core_joint::Joints;

mod kept;
mod repaint;

pub use kept::CutsKept;
use repaint::Repaint;

use super::Painting;
use crate::cut::{CLOSED_POINTS, DrawnLine, steps};
use crate::job::{LoopsJob, Walk, WalkJob, spawn_loops, spawn_walk};
use crate::scene::SceneObject;

/// How many times a found loop's longest step the gap between its ends is, at least, for it
/// to be an arc: one an earlier cut's seam closes.
const ARC_GAP: Scalar = 2.0;

/// One cut into parts: a loop and the rings to try after it.
#[derive(Debug, Clone, PartialEq)]
pub struct PartCut {
    rings: Vec<CutLine>,
    /// The parts it parts by label, the one it takes off first; none for one drawn by hand.
    pub parts: Option<[u32; 2]>,
    /// Its own joints, where they are not those of every cut.
    pub joints: Option<Joints>,
    closed: bool,
    /// The loop as walked over the model; none until it is read for the points as they are.
    walked: Option<Vec<Vec3>>,
    /// The points the painting is painted along.
    painted: Vec<Vec3>,
    /// Whether its points were changed by hand.
    moved: bool,
}

impl PartCut {
    fn new(rings: Vec<CutLine>, parts: Option<[u32; 2]>) -> Self {
        let points = rings.first().map_or(&[][..], |ring| &ring.points);
        Self {
            closed: parts.is_none() || closes(points),
            painted: points.to_vec(),
            moved: false,
            rings,
            parts,
            joints: None,
            walked: None,
        }
    }

    /// The pieces it is drawn as, plate mm: as it runs over the model once that is read, and
    /// straight between its points until then; an arc stays open.
    pub fn pieces(&self) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        steps::pieces(self.run(), self.closed)
    }

    fn run(&self) -> &[Vec3] {
        self.walked.as_deref().unwrap_or(self.points())
    }

    fn to_walk(&self) -> Walk {
        Walk {
            points: self.points().to_vec(),
            closed: self.closed,
        }
    }

    /// The loop's points, plate mm.
    pub fn points(&self) -> &[Vec3] {
        self.rings.first().map_or(&[], |ring| &ring.points)
    }
}

/// Whether a found loop's ends meet, rather than lie on an earlier cut's seam.
fn closes(points: &[Vec3]) -> bool {
    let steps = points.windows(2).map(|pair| pair[0].distance(pair[1]));
    let longest_mm = steps.fold(0.0, Scalar::max);
    let gap = points.last().zip(points.first());
    gap.is_some_and(|(last, first)| last.distance(*first) < ARC_GAP * longest_mm)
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
                    .map(|found| PartCut::new(found.rings, Some(found.parts.map(label))))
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
                let run = walked.next().flatten();
                for cut in self.found.iter_mut().chain(&mut self.drawn) {
                    if cut.walked.is_none() && cut.to_walk() == line {
                        cut.walked = Some(run.clone().unwrap_or_else(|| line.points.clone()));
                    }
                }
            }
            self.walking = None;
        }
        if self.held.is_some() {
            return false;
        }
        let unwalked = self.iter().filter(|cut| cut.walked.is_none());
        let lines: Vec<Walk> = unwalked.map(PartCut::to_walk).collect();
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
        (drawn < self.drawn.len()).then(|| self.drawn.remove(drawn));
        None
    }

    /// Moves point `point` of cut `cut` to plate point `at`; the rings found further in no
    /// longer follow it.
    pub(super) fn move_point(&mut self, (cut, point): (usize, usize), at: Vec3) {
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        cut.rings.truncate(1);
        if let Some(moved) = (cut.rings.first_mut()).and_then(|ring| ring.points.get_mut(point)) {
            *moved = at;
            cut.walked = None;
            cut.moved = true;
        }
    }

    /// Puts a point down at plate point `at`, on piece `piece` of cut `cut`, which runs as it
    /// did.
    pub(super) fn insert_point(&mut self, cut: usize, piece: usize, at: Vec3) {
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        let index = steps::place_on(cut.points(), cut.run(), piece);
        let Some(ring) = cut.rings.first_mut() else {
            return;
        };
        let was_painted = cut.painted == ring.points;
        ring.points.insert(index.min(ring.points.len()), at);
        if was_painted {
            cut.painted.clone_from(&ring.points);
        }
        cut.moved = true;
    }

    /// Takes point `point` of cut `cut` away, unless it has no more than a loop needs.
    pub(super) fn remove_point(&mut self, (cut, point): (usize, usize)) {
        self.held = None;
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        let Some(ring) = cut.rings.first_mut() else {
            return;
        };
        if ring.points.len() > CLOSED_POINTS && point < ring.points.len() {
            ring.points.remove(point);
            cut.rings.truncate(1);
            cut.walked = None;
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
        let ring = CutLine {
            points,
            shape: LineShape::Loop,
        };
        Some(PartCut::new(vec![ring], None))
    }

    pub(super) fn set_joints(&mut self, index: usize, joints: Option<Joints>) {
        if let Some(cut) = self.get_mut(index) {
            cut.joints = joints;
        }
    }

    pub(super) fn add_drawn(&mut self, cut: PartCut) {
        self.drawn.push(cut);
        self.chosen = Some(self.len() - 1);
    }

    /// Each cut's loop and the rings to try after it.
    pub(super) fn loops(&self) -> Vec<Vec<CutLine>> {
        self.iter().map(|cut| cut.rings.clone()).collect()
    }

    /// Whether a cut is being dragged, or painted along, or the loops found again.
    pub(super) fn is_settling(&self) -> bool {
        self.held.is_some() || self.is_finding() || self.repainting.is_some()
    }

    /// What the cuts ask of a cut into parts: their loops, and each one's own joints.
    pub(super) fn asked(&self) -> (PartCuts, Vec<Option<Joints>>) {
        let loops = self.loops();
        let own = self.iter().map(|cut| cut.joints.clone()).collect();
        (PartCuts::Drawn { loops }, own)
    }
}
