//! A model painted into parts in the window: its painting at the precision picked, then the
//! parts merged and the faces brushed by hand. Never written to a project.

use std::sync::Arc;

use core_edit::PartsPrecision;
use core_geometry::{Mesh, Region, Scalar, Transform, Vec3};
use core_segment::Segments;
use rayon::prelude::*;

use crate::highlight::patch;
use crate::job::{Level, Paintable};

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

/// What is read of one part's faces at once.
#[derive(Debug, Clone)]
struct PartRead {
    facts: PartFacts,
    faces: Vec<usize>,
    border: Vec<[Vec3; 2]>,
}

impl PartRead {
    const NONE: Self = Self {
        facts: PartFacts::NONE,
        faces: Vec::new(),
        border: Vec::new(),
    };

    fn join(&mut self, mut other: Self) {
        self.facts = self.facts.joined(other.facts);
        self.faces.append(&mut other.faces);
        self.border.append(&mut other.border);
    }
}

/// A model's faces painted by part. A part is named by a label that holds through merges and
/// brushing, so its colour stays; a label whose faces are all gone is no part.
#[derive(Debug, Clone)]
pub struct Painting {
    pub paintable: Paintable,
    precision: PartsPrecision,
    /// Each precision painted so far, so going back to one is at once.
    levels: [Option<Segments>; 3],
    part_of_face: Vec<u32>,
    facts: Vec<PartFacts>,
    patches: Vec<Option<Arc<Mesh>>>,
    borders: Vec<Vec<[Vec3; 2]>>,
    /// The labels whose faces changed since their facts, patch and border were read.
    stale: Vec<bool>,
    /// Counts every change of the faces, so loops know which painting they were found for.
    painted: u64,
}

impl Painting {
    /// `paintable` painted as `level` says.
    pub fn new(paintable: Paintable, level: Level) -> Self {
        let mut painting = Self {
            paintable,
            precision: level.precision,
            levels: [None, None, None],
            part_of_face: Vec::new(),
            facts: Vec::new(),
            patches: Vec::new(),
            borders: Vec::new(),
            stale: Vec::new(),
            painted: 0,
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
        self.part_of_face = segments.part_of_face;
        self.facts = vec![PartFacts::NONE; segments.count];
        self.patches = vec![None; segments.count];
        self.borders = vec![Vec::new(); segments.count];
        self.stale = vec![true; segments.count];
        self.painted += 1;
        self.refresh();
    }

    /// The parts, by label, with what each covers.
    pub fn parts(&self) -> impl Iterator<Item = (u32, &PartFacts)> {
        (self.facts.iter().enumerate())
            .filter(|(_, facts)| facts.faces > 0)
            .map(|(label, facts)| (label as u32, facts))
    }

    pub fn count(&self) -> usize {
        self.parts().count()
    }

    /// The part whose surface lies nearest `point`, plate mm.
    pub fn part_at(&self, point: Vec3) -> Option<u32> {
        let closest = self.paintable.bvh.closest(point)?;
        self.part_of_face.get(closest.face).copied()
    }

    /// The faces of part `label` as a mesh of their own, plate mm.
    pub fn patch(&self, label: u32) -> Option<&Arc<Mesh>> {
        self.patches.get(label as usize)?.as_ref()
    }

    /// The edges part `label` shares with the parts beside it, as their two ends, plate mm.
    pub fn border(&self, label: u32) -> &[[Vec3; 2]] {
        self.borders.get(label as usize).map_or(&[], Vec::as_slice)
    }

    /// Paints every part of `labels` with the first; answers whether any changed.
    pub fn merge(&mut self, labels: &[u32]) -> bool {
        let Some((&into, rest)) = labels.split_first() else {
            return false;
        };
        let mut merged = vec![false; self.facts.len()];
        for label in rest.iter().filter(|label| **label != into) {
            merged[*label as usize] = true;
        }
        if !merged.contains(&true) {
            return false;
        }
        for part in &mut self.part_of_face {
            if merged[*part as usize] {
                *part = into;
            }
        }
        for (stale, merged) in self.stale.iter_mut().zip(&merged) {
            *stale |= *merged;
        }
        self.stale[into as usize] = true;
        self.painted += 1;
        true
    }

    /// Paints the faces within `radius_mm` of plate point `at` with part `label`, or with
    /// `erase` gives those of `label` to the part beside each; answers whether any changed.
    pub fn brush(&mut self, at: Vec3, radius_mm: Scalar, label: u32, erase: bool) -> bool {
        let Paintable { mesh, bvh, .. } = &self.paintable;
        let mut under = Region::default();
        under.brush((mesh, bvh, Transform::default()), at, radius_mm, true);
        let mut changed = false;
        for face in under.faces() {
            let now = self.part_of_face[face];
            let to = match erase {
                false => label,
                true if now == label => self.beside(face, label).unwrap_or(label),
                true => now,
            };
            if to != now {
                self.part_of_face[face] = to;
                self.stale[now as usize] = true;
                self.stale[to as usize] = true;
                changed = true;
            }
        }
        self.painted += u64::from(changed);
        changed
    }

    /// The part of every face, by label.
    pub fn part_of_face(&self) -> &[u32] {
        &self.part_of_face
    }

    /// Paints each face of `changes` with the part beside it; answers whether there was any.
    pub fn relabel(&mut self, changes: &[(usize, u32)]) -> bool {
        for (face, to) in changes {
            let now = std::mem::replace(&mut self.part_of_face[*face], *to);
            self.stale[now as usize] = true;
            self.stale[*to as usize] = true;
            // A part beside may hold an edge of the face's as its border.
            for other in self.paintable.adjacency.neighbours(*face) {
                self.stale[self.part_of_face[*other as usize] as usize] = true;
            }
        }
        self.painted += u64::from(!changes.is_empty());
        !changes.is_empty()
    }

    /// The part of a face sharing an edge with `face` that is not `label`.
    fn beside(&self, face: usize, label: u32) -> Option<u32> {
        (self.paintable.adjacency.neighbours(face).iter())
            .map(|other| self.part_of_face[*other as usize])
            .find(|part| *part != label)
    }

    /// Reads again the facts, patches and borders of the parts whose faces changed: once a frame at
    /// most, not once a daub.
    pub fn refresh(&mut self) {
        if !self.stale.contains(&true) {
            return;
        }
        for (label, read) in self.read_stale().into_iter().enumerate() {
            if std::mem::take(&mut self.stale[label]) {
                self.facts[label] = read.facts;
                self.patches[label] = patch(&self.paintable.mesh, read.faces, 0.0);
                self.borders[label] = read.border;
            }
        }
    }

    /// What each part covers by label, read for the stale ones alone.
    fn read_stale(&self) -> Vec<PartRead> {
        let empty = || vec![PartRead::NONE; self.stale.len()];
        (self.part_of_face.par_iter().enumerate())
            .filter(|(_, part)| self.stale[**part as usize])
            .fold(empty, |mut read, (face, part)| {
                let mesh = &self.paintable.mesh;
                let into = &mut read[*part as usize];
                let corners = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
                into.facts = corners.into_iter().fold(into.facts, PartFacts::took);
                into.facts.faces += 1;
                into.faces.push(face);
                into.border.extend(self.border_edges(face));
                read
            })
            .reduce(empty, |mut into, from| {
                for (into, from) in into.iter_mut().zip(from) {
                    into.join(from);
                }
                into
            })
    }

    /// The edges of `face` that another part lies across.
    fn border_edges(&self, face: usize) -> impl Iterator<Item = [Vec3; 2]> + '_ {
        let Paintable {
            mesh, adjacency, ..
        } = &self.paintable;
        let part = self.part_of_face[face];
        (adjacency.neighbours(face).iter())
            .filter(move |other| self.part_of_face[**other as usize] != part)
            .filter_map(move |other| mesh.shared_edge(face, *other as usize))
            .map(|edge| edge.map(|corner| mesh.vertices[corner as usize]))
    }

    /// The painting as parts numbered from 0 for finding the loops between them, with the
    /// label of each number.
    pub fn segments(&self) -> (Segments, Vec<u32>) {
        let labels: Vec<u32> = self.parts().map(|(label, _)| label).collect();
        let mut number = vec![0u32; self.facts.len()];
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
