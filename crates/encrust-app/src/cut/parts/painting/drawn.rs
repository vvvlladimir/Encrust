//! What a painting is drawn as: each part's surface and border read off the drawing thread, and
//! over them, while a stroke goes, the faces it has painted.

use std::sync::Arc;

use core_geometry::{Mesh, Vec3};
use core_segment::outlines;
use rayon::prelude::*;

use super::PartFacts;
use crate::highlight::{LIFT_MM, patch};
use crate::job::{Paintable, Worker, pooled};

/// What is read of one part at once.
#[derive(Debug, Clone)]
struct PartRead {
    facts: PartFacts,
    patch: Option<Arc<Mesh>>,
    border: Vec<[Vec3; 2]>,
}

impl PartRead {
    const NONE: Self = Self {
        facts: PartFacts::NONE,
        patch: None,
        border: Vec::new(),
    };
}

/// Faces a stroke painted between two frames.
#[derive(Debug)]
struct Daub {
    label: u32,
    patch: Arc<Mesh>,
    /// The change of the painting it was drawn at.
    change: u64,
}

/// Parts being read, and the change of the painting they are read at.
#[derive(Debug)]
struct Reading {
    change: u64,
    job: Worker<Vec<(usize, PartRead)>>,
}

/// The parts of a painting as last read, by label.
#[derive(Debug, Default)]
pub struct Drawn {
    parts: Vec<PartRead>,
    /// The labels whose faces changed since a read of them was started.
    stale: Vec<bool>,
    reading: Option<Reading>,
    daubs: Vec<Daub>,
    /// What was daubed since the last frame.
    fresh: Vec<(usize, u32)>,
}

impl Drawn {
    pub(super) fn facts(&self, label: usize) -> &PartFacts {
        (self.parts.get(label)).map_or(&PartFacts::NONE, |part| &part.facts)
    }

    /// Every surface to draw, with the label it is coloured by: the parts, then the stroke.
    pub fn patches(&self) -> impl Iterator<Item = (u32, &Arc<Mesh>)> {
        let parts = self.parts.iter().enumerate();
        let parts = parts.filter_map(|(label, part)| Some((label as u32, part.patch.as_ref()?)));
        parts.chain(self.daubs.iter().map(|daub| (daub.label, &daub.patch)))
    }

    /// The surface of part `label`, plate mm.
    #[cfg(test)]
    pub fn patch(&self, label: u32) -> Option<&Arc<Mesh>> {
        self.parts.get(label as usize)?.patch.as_ref()
    }

    /// Where part `label` meets the parts beside it, as pieces of line, plate mm.
    pub fn border(&self, label: u32) -> &[[Vec3; 2]] {
        (self.parts.get(label as usize)).map_or(&[], |part| &part.border)
    }

    pub(super) fn stale(&mut self, label: u32) {
        self.stale[label as usize] = true;
    }

    pub(super) fn stale_all(&mut self, count: usize) {
        self.stale = vec![true; count];
        self.fresh.clear();
    }

    pub(super) fn daubed(&mut self, changes: &[(usize, u32)]) {
        self.fresh.extend(changes);
    }

    /// Draws what was daubed since the last time over `mesh`, at `change` of the painting.
    pub(super) fn draw_daubs(&mut self, mesh: &Mesh, change: u64) {
        let mut fresh = std::mem::take(&mut self.fresh);
        fresh.sort_unstable_by_key(|(_, label)| *label);
        for daubed in fresh.chunk_by(|a, b| a.1 == b.1) {
            let label = daubed[0].1;
            if let Some(patch) = patch(mesh, daubed.iter().map(|(face, _)| *face), LIFT_MM) {
                self.daubs.push(Daub {
                    label,
                    patch,
                    change,
                });
            }
        }
    }

    /// Takes what was read and, with no stroke `held`, reads what changed since at `change`;
    /// answers whether any is being read.
    pub(super) fn poll(
        &mut self,
        (paintable, part_of_face): (&Paintable, &Arc<Vec<u32>>),
        change: u64,
        held: bool,
    ) -> bool {
        if let Some(reading) = &mut self.reading {
            let Some(read) = reading.job.poll() else {
                return true;
            };
            let read_at = reading.change;
            self.reading = None;
            self.daubs.retain(|daub| daub.change > read_at);
            for (label, part) in read {
                if label >= self.parts.len() {
                    self.parts.resize(label + 1, PartRead::NONE);
                }
                self.parts[label] = part;
            }
        }
        if held || !self.stale.contains(&true) {
            return false;
        }
        let none = vec![false; self.stale.len()];
        let stale = std::mem::replace(&mut self.stale, none);
        let (paintable, part_of_face) = (paintable.clone(), Arc::clone(part_of_face));
        let job = Worker::spawn(
            move |_, _| {
                let read = || read(&paintable, &part_of_face, stale);
                pooled(read, |_| Vec::new())
            },
            Vec::new,
        );
        self.reading = Some(Reading { change, job });
        true
    }
}

/// The `stale` parts and those beside them, whose borders the same faces draw, read by label.
fn read(paintable: &Paintable, part_of_face: &[u32], stale: Vec<bool>) -> Vec<(usize, PartRead)> {
    let wanted = with_beside(paintable, part_of_face, stale);
    let read = (&*paintable.mesh, &*paintable.adjacency);
    let drawn = outlines(read, part_of_face, &wanted);
    let facts = facts(&paintable.mesh, part_of_face, &wanted);
    (drawn.into_iter().zip(facts).enumerate())
        .filter(|(label, _)| wanted[*label])
        .map(|(label, (outline, facts))| {
            let part = PartRead {
                facts,
                patch: (!outline.surface.is_empty()).then(|| Arc::new(outline.surface)),
                border: outline.border,
            };
            (label, part)
        })
        .collect()
}

fn with_beside(paintable: &Paintable, part_of_face: &[u32], mut stale: Vec<bool>) -> Vec<bool> {
    let beside = |face: usize| {
        (paintable.adjacency.neighbours(face).iter()).map(|other| part_of_face[*other as usize])
    };
    let mut touched: Vec<u32> = (part_of_face.par_iter().enumerate())
        .filter(|(_, part)| stale[**part as usize])
        .flat_map_iter(|(face, part)| beside(face).filter(move |other| other != part))
        .collect();
    touched.sort_unstable();
    touched.dedup();
    for part in touched {
        stale[part as usize] = true;
    }
    stale
}

/// What each part `wanted` covers, by label.
fn facts(mesh: &Mesh, part_of_face: &[u32], wanted: &[bool]) -> Vec<PartFacts> {
    let empty = || vec![PartFacts::NONE; wanted.len()];
    (part_of_face.par_iter().enumerate())
        .filter(|(_, part)| wanted[**part as usize])
        .fold(empty, |mut facts, (face, part)| {
            let corners = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
            let into = &mut facts[*part as usize];
            *into = corners.into_iter().fold(*into, PartFacts::took);
            into.faces += 1;
            facts
        })
        .reduce(empty, |into, from| {
            (into.into_iter().zip(from))
                .map(|(a, b)| a.joined(b))
                .collect()
        })
}
