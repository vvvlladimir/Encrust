//! A model read once into what every precision shares, patches and their spectrum, then
//! painted at a precision: the spectrum's parts, their borders smoothed.

use core_geometry::Mesh;

use crate::error::SegmentError;
use crate::loops::cuttable;
use crate::merge::{FIRST, FIRST_KEEPS, SECOND, SECOND_LEAST, Stop, merged};
use crate::patches::patches;
use crate::smooth::smoothed;
use crate::spectral::Spectrum;
use crate::surface::Surface;
use crate::watch::{Watch, reached};

/// Shares of a reading done once the surface, the patches and the first joining are, timed on
/// a figure of 1.5 million faces.
const SURFACE_READ: f32 = 0.03;
const PATCHED: f32 = 0.95;
const JOINED: f32 = 0.98;

/// What painting a model at any precision starts from.
pub struct Segmentation {
    surface: Surface,
    patch_of_face: Vec<u32>,
    patches: usize,
    spectrum: Spectrum,
}

/// How many parts a painting comes to: the fewest, the middle or the most it offers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartCount {
    /// The lowest of the three counts the spectrum offers.
    Fewest,
    /// The count between the lowest and the highest.
    Middle,
    /// The highest of the three counts.
    Most,
}

impl PartCount {
    /// Every count, the fewest first.
    pub const ALL: [Self; 3] = [Self::Fewest, Self::Middle, Self::Most];

    /// Its place in [`Self::ALL`].
    pub fn index(self) -> usize {
        self as usize
    }
}

/// The part of every face of a mesh, numbered from 0, biggest part first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segments {
    pub(crate) part_of_face: Vec<u32>,
    pub(crate) count: usize,
}

impl Segments {
    /// The part of every face, as many parts as the highest number and one.
    pub fn new(part_of_face: Vec<u32>) -> Self {
        let count = part_of_face
            .iter()
            .max()
            .map_or(0, |most| *most as usize + 1);
        Self {
            part_of_face,
            count,
        }
    }

    /// The part of every face, by face.
    pub fn part_of_face(&self) -> &[u32] {
        &self.part_of_face
    }

    /// The part of every face, taken out.
    pub fn into_part_of_face(self) -> Vec<u32> {
        self.part_of_face
    }

    /// How many parts, numbered from 0.
    pub fn count(&self) -> usize {
        self.count
    }
}

impl std::fmt::Debug for Segmentation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Segmentation")
            .field("faces", &self.surface.len())
            .field("patches", &self.patches)
            .field("totals", &self.spectrum.totals)
            .finish_non_exhaustive()
    }
}

/// `mesh`, a welded mesh in any frame, read to be painted into parts;
/// [`SegmentError::NoFaces`] where it has none, [`SegmentError::GivenUp`] where `watch` says so.
// TODO(step-2): hold a figure's parts under 0.02 mm of noise, a quarter of its area moving now
// (docs/design/segmentation.md, "Limits"); judged by eye on figures, not by stability alone.
pub fn segment(mesh: &Mesh, watch: Watch<'_>) -> Result<Segmentation, SegmentError> {
    if mesh.faces.is_empty() {
        return Err(SegmentError::NoFaces);
    }
    let surface = Surface::of(mesh);
    reached(watch, SURFACE_READ)?;
    let fine = patches(&surface, &|share| {
        watch(SURFACE_READ + (PATCHED - SURFACE_READ) * share)
    })?;
    reached(watch, PATCHED)?;
    let keep = Stop::Share(FIRST_KEEPS);
    let (joined, count) = merged(&surface, &fine.of_face, fine.count, FIRST, keep);
    reached(watch, JOINED)?;
    let least = Stop::Smallest(SECOND_LEAST);
    let (patch_of_face, patches) = merged(&surface, &joined, count, SECOND, least);
    let spectrum = Spectrum::of(&surface, &patch_of_face, patches);
    Ok(Segmentation {
        surface,
        patch_of_face,
        patches,
        spectrum,
    })
}

impl Segmentation {
    /// How many parts each step gives before smoothing, 0 low, 1 middle and 2 high.
    pub fn totals(&self) -> [usize; 3] {
        self.spectrum.totals
    }

    /// The parts at `count`, each coming off along one loop wide enough for a joint; seconds on
    /// a million faces. [`SegmentError::GivenUp`] where `watch` says so.
    pub fn parts(&self, count: PartCount, watch: Watch<'_>) -> Result<Segments, SegmentError> {
        let (of_patch, _) = self.spectrum.parts(count, self.patches);
        let raw: Vec<u32> = (self.patch_of_face.iter())
            .map(|patch| of_patch[*patch as usize])
            .collect();
        let painted = biggest_first(&smoothed(&self.surface, &raw, watch)?);
        let vertices = self
            .surface
            .vertices
            .iter()
            .map(|at| at.as_vec3())
            .collect();
        Ok(cuttable(
            &Mesh::new(vertices, self.surface.faces.clone()),
            &painted,
        ))
    }
}

/// `label` renumbered from 0 by how many faces each part has, most first.
pub(crate) fn biggest_first(label: &[u32]) -> Segments {
    let (label, count) = crate::merge::compact(label);
    let mut faces = vec![0usize; count];
    for part in &label {
        faces[*part as usize] += 1;
    }
    let mut order: Vec<u32> = (0..count as u32).collect();
    order.sort_by(|a, b| faces[*b as usize].cmp(&faces[*a as usize]).then(a.cmp(b)));
    let mut renamed = vec![0u32; count];
    for (name, part) in order.into_iter().enumerate() {
        renamed[part as usize] = name as u32;
    }
    Segments {
        part_of_face: label.iter().map(|part| renamed[*part as usize]).collect(),
        count,
    }
}

#[cfg(test)]
mod tests;
