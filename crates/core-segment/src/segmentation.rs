//! A model read once into what every precision shares, patches and their spectrum, then
//! painted at a precision: the spectrum's parts, their borders smoothed.

use core_geometry::Mesh;

use crate::error::SegmentError;
use crate::merge::{FIRST, FIRST_KEEPS, SECOND, SECOND_LEAST, Stop, merged};
use crate::patches::patches;
use crate::smooth::smoothed;
use crate::spectral::Spectrum;
use crate::surface::Surface;

/// What painting a model at any precision starts from.
pub struct Segmentation {
    surface: Surface,
    patch_of_face: Vec<u32>,
    patches: usize,
    spectrum: Spectrum,
}

/// The part of every face of a mesh, numbered from 0, biggest part first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Segments {
    pub part_of_face: Vec<u32>,
    pub count: usize,
}

impl std::fmt::Debug for Segmentation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Segmentation")
            .field("faces", &self.surface.len())
            .field("patches", &self.patches)
            .field("totals", &self.spectrum.totals)
            .finish()
    }
}

/// `mesh`, a welded mesh in any frame, read to be painted into parts;
/// [`SegmentError::NoFaces`] where it has none.
pub fn segment(mesh: &Mesh) -> Result<Segmentation, SegmentError> {
    if mesh.faces.is_empty() {
        return Err(SegmentError::NoFaces);
    }
    let surface = Surface::of(mesh);
    let fine = patches(&surface);
    let (joined, count) = merged(&surface, &fine.of_face, fine.count, FIRST, Stop::Share(FIRST_KEEPS));
    let (patch_of_face, patches) = merged(&surface, &joined, count, SECOND, Stop::Smallest(SECOND_LEAST));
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

    /// The parts at `step`, 0 the fewest to 2 the most; each step only splits the parts of
    /// the one before. Seconds on a figure of a million faces: the borders are smoothed here.
    pub fn parts(&self, step: usize) -> Segments {
        let (of_patch, _) = self.spectrum.parts(step, self.patches);
        let raw: Vec<u32> = (self.patch_of_face.iter())
            .map(|patch| of_patch[*patch as usize])
            .collect();
        biggest_first(&smoothed(&self.surface, &raw))
    }
}

/// `label` renumbered from 0 by how many faces each part has, most first.
fn biggest_first(label: &[u32]) -> Segments {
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
