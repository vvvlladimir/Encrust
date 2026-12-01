//! A model painted into parts in the window: its painting at the precision picked, then the
//! parts merged and the faces brushed by hand. Never written to a project.

use std::collections::VecDeque;
use std::sync::Arc;

use core_edit::PartsPrecision;
use core_geometry::{FastMap, Region, Scalar, Transform, Vec3};
use core_segment::Segments;

use crate::job::{Level, Paintable};

mod drawn;
mod faces;

pub use drawn::Drawn;
pub use faces::{Faces, PaintingKept};

/// What one part of a painting covers.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PartFacts {
    pub faces: usize,
    /// The corners of its box, plate mm.
    pub min: Vec3,
    pub max: Vec3,
}

impl PartFacts {
    const NONE: Self = Self {
        faces: 0,
        min: Vec3::splat(Scalar::INFINITY),
        max: Vec3::splat(Scalar::NEG_INFINITY),
    };

    /// Its box's sides, mm.
    pub fn size_mm(&self) -> Vec3 {
        (self.max - self.min).max(Vec3::ZERO)
    }

    fn took(mut self, point: Vec3) -> Self {
        (self.min, self.max) = (self.min.min(point), self.max.max(point));
        self
    }

    fn joined(self, other: Self) -> Self {
        Self {
            faces: self.faces + other.faces,
            min: self.min.min(other.min),
            max: self.max.max(other.max),
        }
    }
}

/// A model's faces painted by part. A part is named by a label that holds through merges and
/// brushing, so its colour stays; a label whose faces are all gone is no part.
#[derive(Debug)]
pub struct Painting {
    pub paintable: Paintable,
    /// Tells this painting of a model from any other, for the history.
    pub(super) session: u64,
    precision: PartsPrecision,
    /// Each precision painted so far, so going back to one is at once.
    levels: [Option<Segments>; 3],
    part_of_face: Arc<Vec<u32>>,
    /// The faces each label has.
    counts: Vec<usize>,
    /// The faces as they were last kept, to share what has not changed since.
    last_kept: Faces,
    drawn: Drawn,
    /// The state of the faces, so loops know which painting they were found for; a state put
    /// back keeps its number.
    painted: u64,
    /// Counts every change of the faces, one put back among them.
    changes: u64,
}

impl Painting {
    /// `paintable` painted as `level` says.
    pub fn new(paintable: Paintable, level: Level) -> Self {
        let mut painting = Self {
            paintable,
            session: 0,
            precision: level.precision,
            levels: [None, None, None],
            part_of_face: Arc::default(),
            counts: Vec::new(),
            last_kept: Faces::default(),
            drawn: Drawn::default(),
            painted: 0,
            changes: 0,
        };
        painting.repaint(level);
        painting
    }

    pub fn precision(&self) -> PartsPrecision {
        self.precision
    }

    /// The painting at `precision`, where it was painted before.
    pub fn level(&self, precision: PartsPrecision) -> Option<Level> {
        let segments = self.levels[precision.step()].clone()?;
        Some(Level {
            precision,
            segments,
        })
    }

    pub fn painted(&self) -> u64 {
        self.painted
    }

    /// Paints it again as `level` says, which forgets what was merged or brushed.
    pub fn repaint(&mut self, level: Level) {
        let Level {
            precision,
            segments,
        } = level;
        self.levels[precision.step()] = Some(segments.clone());
        self.precision = precision;
        self.set_faces(segments.part_of_face);
    }

    /// Takes `faces` for the part of every face; every part is read again.
    fn set_faces(&mut self, faces: Vec<u32>) {
        let mut counts = vec![0; self.counts.len()];
        for part in &faces {
            let part = *part as usize;
            if part >= counts.len() {
                counts.resize(part + 1, 0);
            }
            counts[part] += 1;
        }
        self.drawn.stale_all(counts.len());
        (self.part_of_face, self.counts) = (Arc::new(faces), counts);
        self.changed();
    }

    fn changed(&mut self) {
        self.changes += 1;
        self.painted = self.changes;
    }

    /// The parts, by label, with what each covers, as last read.
    pub fn parts(&self) -> impl Iterator<Item = (u32, &PartFacts)> {
        (self.counts.iter().enumerate())
            .filter(|(_, count)| **count > 0)
            .map(|(label, _)| (label as u32, self.drawn.facts(label)))
    }

    /// How many parts there are.
    pub fn count(&self) -> usize {
        self.counts.iter().filter(|count| **count > 0).count()
    }

    /// The part whose surface lies nearest `point`, plate mm.
    pub fn part_at(&self, point: Vec3) -> Option<u32> {
        let closest = self.paintable.bvh.closest(point)?;
        self.part_of_face.get(closest.face).copied()
    }

    /// What it is drawn as.
    pub fn drawn(&self) -> &Drawn {
        &self.drawn
    }

    /// Paints every part of `labels` with the first; answers whether any changed.
    pub fn merge(&mut self, labels: &[u32]) -> bool {
        let Some((&into, rest)) = labels.split_first() else {
            return false;
        };
        let changes: Vec<(usize, u32)> = (self.part_of_face.iter().enumerate())
            .filter(|(_, part)| **part != into && rest.contains(part))
            .map(|(face, _)| (face, into))
            .collect();
        self.relabel(&changes)
    }

    /// The faces within `radius_mm` of plate point `at` that painting with part `label` would
    /// change, each with its new part; with `erase` those of `label` go to the parts beside.
    pub fn reached(
        &self,
        at: Vec3,
        radius_mm: Scalar,
        label: u32,
        erase: bool,
    ) -> Vec<(usize, u32)> {
        let Paintable { mesh, bvh, .. } = &self.paintable;
        let mut under = Region::default();
        under.brush((mesh, bvh, Transform::default()), at, radius_mm, true);
        if erase {
            return self.given_away(&under, label);
        }
        (under.faces())
            .filter(|face| self.part_of_face[*face] != label)
            .map(|face| (face, label))
            .collect()
    }

    /// The faces of `label` in `under`, each with the part that reaches it first from beside.
    fn given_away(&self, under: &Region, label: u32) -> Vec<(usize, u32)> {
        let neighbours = |face: usize| self.paintable.adjacency.neighbours(face).iter();
        let mine = |face: usize| under.contains(face) && self.part_of_face[face] == label;
        let mut given: FastMap<usize, u32> = FastMap::default();
        let mut queue = VecDeque::new();
        for face in under.faces().filter(|face| mine(*face)) {
            let beside = neighbours(face).map(|other| self.part_of_face[*other as usize]);
            if let Some(to) = { beside }.find(|part| *part != label) {
                given.insert(face, to);
                queue.push_back((face, to));
            }
        }
        while let Some((face, to)) = queue.pop_front() {
            for other in neighbours(face).map(|other| *other as usize) {
                if mine(other) && !given.contains_key(&other) {
                    given.insert(other, to);
                    queue.push_back((other, to));
                }
            }
        }
        given.into_iter().collect()
    }

    /// Paints the faces of `changes` as [`Painting::relabel`] does, a daub of the brush: drawn
    /// over the parts at once, which are read again once the stroke is over.
    pub fn daub(&mut self, changes: &[(usize, u32)]) -> bool {
        self.drawn.daubed(changes);
        self.relabel(changes)
    }

    /// Draws what was daubed since the last time.
    pub fn draw_daubs(&mut self) {
        self.drawn.draw_daubs(&self.paintable.mesh, self.changes);
    }

    /// Keeps what it is drawn as up with the faces, off the drawing thread and never while a
    /// stroke is `held`; answers whether it is being read.
    pub(super) fn poll_drawn(&mut self, held: bool) -> bool {
        let read = (&self.paintable, &self.part_of_face);
        self.drawn.poll(read, self.changes, held)
    }

    /// Reads what it is drawn as here and now.
    #[cfg(test)]
    pub fn refresh(&mut self) {
        while self.poll_drawn(false) {
            std::thread::yield_now();
        }
    }

    /// The part of every face, by label.
    pub fn part_of_face(&self) -> &[u32] {
        &self.part_of_face
    }

    /// Paints each face of `changes` with its part; answers whether there was any.
    pub fn relabel(&mut self, changes: &[(usize, u32)]) -> bool {
        if changes.is_empty() {
            return false;
        }
        let part_of_face = Arc::make_mut(&mut self.part_of_face);
        for (face, to) in changes {
            let now = std::mem::replace(&mut part_of_face[*face], *to);
            self.counts[now as usize] -= 1;
            self.counts[*to as usize] += 1;
            self.drawn.stale(now);
            self.drawn.stale(*to);
        }
        self.changed();
        true
    }

    /// The faces and the precision as they stand, to put back.
    pub(super) fn keep(&mut self) -> PaintingKept {
        self.last_kept = self.last_kept.with(&self.part_of_face);
        PaintingKept {
            faces: self.last_kept.clone(),
            painted: self.painted,
            precision: self.precision,
        }
    }

    pub(super) fn put_back(&mut self, kept: &PaintingKept) {
        if self.painted != kept.painted {
            self.set_faces(kept.faces.to_vec());
            (self.painted, self.precision) = (kept.painted, kept.precision);
        }
    }

    /// The painting as parts numbered from 0 for finding the loops between them, with the
    /// label of each number.
    pub fn segments(&self) -> (Segments, Vec<u32>) {
        let labels: Vec<u32> = self.parts().map(|(label, _)| label).collect();
        let mut number = vec![0u32; self.counts.len()];
        for (at, label) in labels.iter().enumerate() {
            number[*label as usize] = at as u32;
        }
        let segments = Segments {
            part_of_face: (self.part_of_face.iter())
                .map(|part| number[*part as usize])
                .collect(),
            count: labels.len(),
        };
        (segments, labels)
    }
}

#[cfg(test)]
mod tests;
