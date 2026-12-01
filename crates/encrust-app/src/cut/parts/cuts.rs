//! The cuts of the Parts mode: those found between the parts painted, kept for the painting
//! they were found on, then those drawn by hand.

use std::sync::Arc;

use core_edit::PartCuts;
use core_geometry::{CutLine, LineShape, Vec3};
use core_joint::Joints;

use super::Painting;
use crate::cut::DrawnLine;
use crate::job::{LoopsJob, spawn_loops};
use crate::scene::SceneObject;

/// One cut into parts: a loop and the rings to try after it.
#[derive(Debug, Clone, PartialEq)]
pub struct PartCut {
    rings: Vec<CutLine>,
    /// The parts it parts by label, the one it takes off first; none for one drawn by hand.
    pub parts: Option<[u32; 2]>,
    /// Its own joints, where they are not those of every cut.
    pub joints: Option<Joints>,
}

impl PartCut {
    /// The loop's points, plate mm.
    pub fn points(&self) -> &[Vec3] {
        self.rings.first().map_or(&[], |ring| &ring.points)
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

    pub fn get_mut(&mut self, index: usize) -> Option<&mut PartCut> {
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
                    .map(|found| PartCut {
                        rings: found.rings,
                        parts: Some(found.parts.map(label)),
                        joints: None,
                    })
                    .collect();
                // A drawn cut chosen stays chosen; a found one is gone with its painting.
                let drawn = (self.chosen).and_then(|at| at.checked_sub(self.found.len()));
                self.found = found;
                self.chosen = drawn.map(|at| at + self.found.len());
                (self.found_for, self.finding) = (Some(now), None);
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
    pub fn move_point(&mut self, (cut, point): (usize, usize), at: Vec3) {
        let Some(cut) = self.get_mut(cut) else {
            return;
        };
        cut.rings.truncate(1);
        if let Some(moved) = (cut.rings.first_mut()).and_then(|ring| ring.points.get_mut(point)) {
            *moved = at;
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
        Some(PartCut {
            rings: vec![CutLine {
                points,
                shape: LineShape::Loop,
            }],
            parts: None,
            joints: None,
        })
    }

    pub(super) fn add_drawn(&mut self, cut: PartCut) {
        self.drawn.push(cut);
        self.chosen = Some(self.len() - 1);
    }

    /// What the cuts ask of a cut into parts: their loops, and each one's own joints.
    pub(super) fn asked(&self) -> (PartCuts, Vec<Option<Joints>>) {
        let loops = self.iter().map(|cut| cut.rings.clone()).collect();
        let own = self.iter().map(|cut| cut.joints.clone()).collect();
        (PartCuts::Drawn { loops }, own)
    }
}
