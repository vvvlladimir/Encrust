//! What a run holds at its peak, told before it draws a layer. The figures are fitted to
//! `examples/slice_memory.rs`; see `docs/design/slice-memory.md`.

use std::collections::HashSet;
use std::ops::{Range, RangeInclusive};
use std::sync::Arc;

use core_geometry::{Mesh, Scalar, Vec3};
use core_pipeline::MEASURE_LEAST_HELD;
use core_raster::{PixelPitch, RasterSettings};
use core_slicer::{Solid, Windows};
use rayon::prelude::*;

use crate::plate::Plate;

/// A plate that needs more memory than there is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("needs {needs_bytes} bytes of memory, {free_bytes} are free")]
pub struct Shortage {
    pub needs_bytes: u64,
    pub free_bytes: u64,
}

impl Shortage {
    fn check(needs_bytes: u64, free_bytes: u64) -> Result<(), Self> {
        if needs_bytes > free_bytes {
            return Err(Self {
                needs_bytes,
                free_bytes,
            });
        }
        Ok(())
    }

    /// What is needed and what is free in whole megabytes, neither told as better than it is.
    pub fn megabytes(&self) -> (u64, u64) {
        const MB: u64 = 1 << 20;
        (self.needs_bytes.div_ceil(MB), self.free_bytes / MB)
    }
}

/// What writing a baked plate holds over the plate itself: the more of the two steps every
/// window of the stack goes through, in bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Demand {
    /// Cutting a window.
    pub cutting: u64,
    /// The contours a window cut leaves, held while it is drawn.
    pub contours: u64,
    /// Each layer drawn at once.
    pub layer: u64,
}

/// Bytes the smallest run holds: the writer, its buffers and the planned stack.
const RUN_BYTES: f64 = 6e6;
/// Bytes a plane takes for each face it crosses, while it is cut and then as contours.
const CUT_FACE_BYTES: f64 = 44.0;
const CONTOUR_FACE_BYTES: f64 = 12.0;
/// Bytes for each pixel an edge passes in a layer drawn: its runs, its spans, their coding.
const EDGE_PIXEL_BYTES: f64 = 45.0;
/// How much more of them each pixel of blur makes, and dimming the steps between layers.
const BLUR_SHARE: f64 = 0.75;
const STEPS_SHARE: f64 = 0.6;

/// Bytes baking the smallest plate takes, nearly all of it the picture in the file's header.
const BAKE_BYTES: u64 = 25_000_000;
/// Bytes for each face baked, a mesh standing in several places counted once.
const BAKED_FACE_BYTES: u64 = 105;
/// Bytes for each face drawn in that picture, every copy counted.
const PICTURED_FACE_BYTES: u64 = 55;

/// Faces handled in one go when a mesh is read.
const FACES_A_CHUNK: usize = 1 << 16;

impl Demand {
    pub fn of(solid: &Solid, windows: &Windows, panel: &RasterSettings) -> Self {
        let mut profile = Profile::over(windows);
        profile.add(&solid.mesh, 1.0, 1.0, panel);
        // A layer keeps its supports twice, as material and as supports.
        profile.add(&solid.supports, 1.0, 2.0, panel);
        for repeated in &solid.repeated {
            let copies = repeated.offsets_mm.len() as f64 + 1.0;
            profile.add(&repeated.mesh, copies, copies, panel);
        }
        let most = profile.most(windows);
        let planes = f64::from(windows.settings().samples.get());
        let steps = if panel.smooths_layer_steps() {
            1.0 + STEPS_SHARE
        } else {
            1.0
        };
        let edge_bytes = EDGE_PIXEL_BYTES * steps * (1.0 + BLUR_SHARE * f64::from(panel.blur_px));
        Self {
            cutting: (RUN_BYTES + most.cut * planes * CUT_FACE_BYTES) as u64,
            contours: (RUN_BYTES + most.kept * planes * CONTOUR_FACE_BYTES) as u64,
            layer: (most.edge_px * edge_bytes) as u64,
        }
    }

    pub fn peak_bytes(&self, layers_at_once: usize) -> u64 {
        let drawn = self.layer.saturating_mul(layers_at_once as u64);
        self.cutting.max(self.contours.saturating_add(drawn))
    }

    /// The most layers in `wanted` drawn at once within `free_bytes`; short of its start, a
    /// shortage.
    pub fn layers_within(
        &self,
        free_bytes: u64,
        wanted: RangeInclusive<usize>,
    ) -> Result<usize, Shortage> {
        let (least, most) = wanted.into_inner();
        Shortage::check(self.peak_bytes(least), free_bytes)?;
        let fit = (free_bytes - self.contours) / self.layer.max(1);
        Ok(usize::try_from(fit).map_or(most, |fit| fit.min(most).max(least)))
    }
}

/// The most layers of `windows` of `solid` a measurement may hold at once on `panel` within
/// `free_bytes`, for a stack drawn without a [`crate::Run`].
pub fn layers_within(
    solid: &Solid,
    windows: &Windows,
    panel: &RasterSettings,
    free_bytes: u64,
) -> Result<usize, Shortage> {
    Demand::of(solid, windows, panel).layers_within(free_bytes, MEASURE_LEAST_HELD..=usize::MAX)
}

impl Plate {
    /// Whether baking the plate fits in `free_bytes`, told from its face counts alone.
    pub fn fits_to_bake(&self, free_bytes: u64) -> Result<(), Shortage> {
        let mut seen = HashSet::new();
        let mut needs_bytes = BAKE_BYTES;
        for model in &self.models {
            let body = model.drilled.as_ref().unwrap_or(&model.mesh);
            for mesh in std::iter::once(body).chain(model.support_meshes()) {
                let faces = mesh.faces.len() as u64;
                needs_bytes += faces * PICTURED_FACE_BYTES;
                if seen.insert(Arc::as_ptr(mesh)) {
                    needs_bytes += faces * BAKED_FACE_BYTES;
                }
            }
        }
        Shortage::check(needs_bytes, free_bytes)
    }
}

/// What a layer meets of the plate, or the most any does.
#[derive(Debug, Clone, Copy, Default)]
struct Met {
    /// Faces its plane crosses, a body standing in several places counted once.
    cut: f64,
    /// The same as they are kept in contours: every copy, and supports twice.
    kept: f64,
    /// Pixels the edges pass.
    edge_px: f64,
}

impl Met {
    fn plus(self, other: Self, times: f64) -> Self {
        Self {
            cut: self.cut + other.cut * times,
            kept: self.kept + other.kept * times,
            edge_px: self.edge_px + other.edge_px * times,
        }
    }
}

/// How much of the plate each layer meets, as steps from the layer before: a face adds itself
/// where it starts and takes itself away where it ends.
struct Profile {
    heights: Vec<Scalar>,
    steps: Vec<Met>,
}

impl Profile {
    fn over(windows: &Windows) -> Self {
        let heights: Vec<Scalar> = (0..windows.layer_count())
            .filter_map(|layer| windows.height_of(layer))
            .collect();
        Self {
            steps: vec![Met::default(); heights.len() + 1],
            heights,
        }
    }

    /// Adds `mesh` drawn `drawn` times and kept as contours `kept` times.
    fn add(&mut self, mesh: &Mesh, drawn: f64, kept: f64, panel: &RasterSettings) {
        let heights = &self.heights;
        let none = || vec![Met::default(); heights.len() + 1];
        let steps = mesh
            .faces
            .par_chunks(FACES_A_CHUNK)
            .fold(none, |mut steps, faces| {
                for face in faces {
                    let corners = face.map(|corner| mesh.vertices[corner as usize]);
                    if let Some((layers, edge_px)) = crossing(corners, heights, panel.pitch) {
                        let met = Met {
                            cut: 1.0,
                            kept,
                            edge_px: edge_px * drawn,
                        };
                        steps[layers.start] = steps[layers.start].plus(met, 1.0);
                        steps[layers.end] = steps[layers.end].plus(met, -1.0);
                    }
                }
                steps
            })
            .reduce(none, added);
        self.steps = added(std::mem::take(&mut self.steps), steps);
    }

    /// The most faces the planes of one window meet, and the most edge pixels one layer does.
    fn most(&self, windows: &Windows) -> Met {
        let mut layer_met = Met::default();
        let mut window_met = Met::default();
        let mut most = Met::default();
        for (layer, step) in self.steps.iter().take(self.heights.len()).enumerate() {
            if windows.window_of(layer).start == layer {
                window_met = Met::default();
            }
            layer_met = layer_met.plus(*step, 1.0);
            window_met = window_met.plus(layer_met, 1.0);
            most = Met {
                cut: most.cut.max(window_met.cut),
                kept: most.kept.max(window_met.kept),
                edge_px: most.edge_px.max(layer_met.edge_px),
            };
        }
        most
    }
}

/// The layers of `heights` that cross a face, and the pixels its cut passes in each.
fn crossing(
    corners: [Vec3; 3],
    heights: &[Scalar],
    pitch: PixelPitch,
) -> Option<(Range<usize>, f64)> {
    let low = corners
        .iter()
        .map(|c| c.z)
        .fold(Scalar::INFINITY, Scalar::min);
    let high = corners
        .iter()
        .map(|c| c.z)
        .fold(Scalar::NEG_INFINITY, Scalar::max);
    let layers = heights.partition_point(|z| *z < low)..heights.partition_point(|z| *z < high);
    if layers.is_empty() {
        return None;
    }
    // Averaged over its height, a cut runs the face's area seen along x in y, and along y in x.
    let area = (corners[1] - corners[0]).cross(corners[2] - corners[0]) / 2.0;
    let passed = (area.x.abs() / pitch.y + area.y.abs() / pitch.x) / (high - low);
    Some((layers, f64::from(passed)))
}

fn added(mut all: Vec<Met>, part: Vec<Met>) -> Vec<Met> {
    for (all, part) in all.iter_mut().zip(part) {
        *all = all.plus(part, 1.0);
    }
    all
}

#[cfg(test)]
mod tests;
