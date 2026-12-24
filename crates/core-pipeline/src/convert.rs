use std::path::Path;

use core_format::{
    ExposurePlan, ExposureRange, LayerSink, OpenFile, PrintJob, ReadWriteSeek, SlicedFile,
};
use core_raster::{LayerRuns, Run, Shading};
use core_slicer::LayerPlan;
use printer_profiles::{Display, MaterialProfile, PrinterProfile};
use rayon::prelude::*;

use crate::error::PipelineError;
use crate::format::SlicedFormat;
use crate::panel::{PanelOverrides, file_layout, raster_settings};
use crate::write::{Destination, Feed, Observer, keep, new_file};

/// A sliced file read back and written again in another container (ADR 0180).
pub struct Converting<'a> {
    pub format: SlicedFormat,
    /// What the new file is called, without its directory or extension.
    pub name: &'a str,
    /// The machine the new file is for. Its panel must be the one the masks were drawn
    /// for: a mask is never resampled.
    pub printer: &'a PrinterProfile,
    /// The machine the masks were cut for, which decides how they lie in the file; `None` for
    /// one nobody knows, taken as `printer` (ADR 0518).
    pub cut_for: Option<&'a PrinterProfile>,
    /// Where the lifts, waits and price come from. The layer height and every exposure are
    /// the file's own.
    pub material: &'a MaterialProfile,
    /// When the new file is made, seconds since the Unix epoch.
    pub created_unix_s: u64,
}

impl Converting<'_> {
    /// The job the new file of `source` is written from, which a front end checks against
    /// the machine's limits before it starts.
    pub fn job_of(&self, source: &SlicedFile) -> Result<PrintJob, PipelineError> {
        job_of(source, self)
    }
}

/// What a conversion wrote.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Converted {
    pub layers: usize,
    /// What the masks cure, cubic millimetres.
    pub volume_mm3: f32,
}

/// Rewrites every layer of `source` into `sink` as `converting` asks. `None` means the
/// observer cancelled it, and what reached `sink` is a file stopped half way.
pub fn convert_to(
    source: &mut impl OpenFile,
    converting: &Converting<'_>,
    sink: &mut dyn ReadWriteSeek,
    observer: &mut dyn Observer,
) -> Result<Option<Converted>, PipelineError> {
    let job = job_of(source.facts(), converting)?;
    let destination = Destination {
        format: converting.format,
        name: converting.name,
        job: &job,
    };
    let pixel_mm2 = job.raster.pitch.x * job.raster.pitch.y;
    let layout = |extension: &str, machine: &PrinterProfile| {
        file_layout(extension, machine.mirror, machine.machine_name())
    };
    let cut_for = converting.cut_for.unwrap_or(converting.printer);
    let from = layout(source.facts().format, cut_for);
    let to = layout(converting.format.extension(), converting.printer);
    destination.write(
        sink,
        &mut Layers {
            source,
            plan: &job.plan,
            pixel_mm2,
            columns_reversed: from.mirror_x != to.mirror_x,
            rows_reversed: from.mirror_y != to.mirror_y,
        },
        observer,
    )
}

/// The same into a file at `path`, which may be `source`'s own. A run that fails or is
/// cancelled leaves whatever stood there.
pub fn convert(
    source: &mut impl OpenFile,
    converting: &Converting<'_>,
    path: &Path,
    observer: &mut dyn Observer,
) -> Result<Option<Converted>, PipelineError> {
    let mut file = new_file(path)?;
    let converted = convert_to(source, converting, file.sink(), observer)?;
    if converted.is_some() {
        keep(file, path)?;
    }
    Ok(converted)
}

/// The header the new file carries: the file's stack, exposures and preview on the new
/// machine, with the resin's motion around them.
fn job_of(facts: &SlicedFile, converting: &Converting<'_>) -> Result<PrintJob, PipelineError> {
    let printer = converting.printer;
    let display = &printer.display;
    if (display.width_px, display.height_px) != (facts.width_px, facts.height_px) {
        return Err(PipelineError::PanelMismatch {
            file_px: (facts.width_px, facts.height_px),
            printer_px: (display.width_px, display.height_px),
        });
    }
    check_panel_size(facts, display)?;
    let plan = plan_of(facts);
    if !plan.is_uniform() {
        // TODO(step-B6): carry a stack of varying heights, which needs an exposure per
        // layer rather than bands the header rescales by thickness.
        return Err(PipelineError::VaryingHeights);
    }

    let mut material = converting.material.clone();
    material.layer_height_mm = plan.nominal_thickness();
    material.exposure_s = facts.exposure_s;
    material.bottom_exposure_s = facts.bottom_exposure_s;
    material.bottom_layers = facts.bottom_layers;
    let ramp = transition_of(facts, printer);
    material.transition_layers = ramp;
    let material = material.on(printer);
    // A machine that reads the header alone runs its own transition, so the ramp is no band.
    let transition = if printer.firmware.per_layer_settings {
        material.transition_layers
    } else {
        ramp
    };

    let shading = if facts.grey_steps <= 2 {
        Shading::Binary
    } else {
        Shading::Coverage
    };
    Ok(PrintJob {
        printer: printer.clone(),
        raster: raster_settings(
            printer,
            PanelOverrides {
                shading,
                ..PanelOverrides::default()
            },
        ),
        exposure: bands_of(facts, &plan, transition),
        plan,
        material,
        volume_mm3: facts.volume_mm3.unwrap_or(0.0),
        thumbnail: facts.preview.clone(),
        created_unix_s: converting.created_unix_s,
    })
}

/// Refuses a printer whose panel differs in size from the one the file records, since the
/// same pixels would then print at another scale. A file recording no size passes.
fn check_panel_size(facts: &SlicedFile, display: &Display) -> Result<(), PipelineError> {
    let Some(file_mm) = facts.display_mm.filter(|(w, h)| *w > 0.0 && *h > 0.0) else {
        return Ok(());
    };
    let printer_mm = (display.width_mm, display.height_mm);
    // 1 % absorbs headers and profiles rounding one panel differently; two panels sharing a
    // resolution differ by far more.
    let close = |file: f32, printer: f32| (file - printer).abs() <= printer * 0.01;
    if close(file_mm.0, printer_mm.0) && close(file_mm.1, printer_mm.1) {
        return Ok(());
    }
    Err(PipelineError::PanelSizeMismatch {
        file_mm,
        printer_mm,
    })
}

/// The layers as the file places them, or as many of the header's height where the
/// container records no height per layer.
fn plan_of(facts: &SlicedFile) -> LayerPlan {
    let mut bounds = vec![0.0];
    for entry in &facts.layers {
        let below = bounds.last().copied().unwrap_or(0.0);
        if entry.z_mm <= below {
            return LayerPlan::of_count(facts.layer_height_mm, facts.layers.len());
        }
        bounds.push(entry.z_mm);
    }
    let ceiling = bounds.last().copied().unwrap_or(0.0);
    LayerPlan::from_bounds(bounds, ceiling)
}

/// Layers right above the bottom block carrying the resin's own ramp down to the normal exposure.
/// Read back as bands they would make a file a header-only machine must refuse (ADR 0090).
fn transition_of(facts: &SlicedFile, printer: &PrinterProfile) -> u16 {
    let above = facts
        .layers
        .get(facts.bottom_layers as usize..)
        .unwrap_or_default();
    let ramp = above
        .iter()
        .take_while(|entry| differs_from(facts, entry.exposure_s))
        .count();
    let Ok(count) = u16::try_from(ramp) else {
        return 0;
    };
    let bottom_s = facts.bottom_exposure_s;
    let ramps_to = |end_s: f32| {
        above[..ramp].iter().enumerate().all(|(step, entry)| {
            let fraction = (step + 1) as f32 / (ramp + 1) as f32;
            (entry.exposure_s - bottom_s - (end_s - bottom_s) * fraction).abs() <= 1e-3
        })
    };
    // Files of Encrust 0.11 ramp to the resin's exposure and not the header's; a machine that
    // reads the header alone never saw the difference.
    let own_end_s = above.first().map_or(bottom_s, |first| {
        bottom_s + (first.exposure_s - bottom_s) * (ramp + 1) as f32
    });
    let unread = !printer.firmware.per_layer_settings && ramp > 1;
    if ramps_to(facts.exposure_s) || (unread && ramps_to(own_end_s)) {
        count
    } else {
        0
    }
}

/// Whether a layer's own exposure is not the one the header states for the stack.
fn differs_from(facts: &SlicedFile, exposure_s: f32) -> bool {
    exposure_s > 0.0 && (exposure_s - facts.exposure_s).abs() > 1e-3
}

/// One band per run of layers above the bottom block and its transition exposed
/// differently from the header, each reaching half a layer either side of the tops it
/// covers.
fn bands_of(facts: &SlicedFile, plan: &LayerPlan, transition: u16) -> ExposurePlan {
    let mut bands: Vec<ExposureRange> = Vec::new();
    let half = plan.nominal_thickness() / 2.0;
    let differs = |exposure_s: f32| differs_from(facts, exposure_s);
    for (index, entry) in facts
        .layers
        .iter()
        .enumerate()
        .skip(facts.bottom_layers as usize + usize::from(transition))
    {
        let Some(top) = plan.top_of(index) else { break };
        if !differs(entry.exposure_s) {
            continue;
        }
        match bands.last_mut() {
            Some(band)
                if (band.exposure_s - entry.exposure_s).abs() <= 1e-3
                    && (band.to_mm - (top - half)).abs() < half / 2.0 =>
            {
                band.to_mm = top + half;
            }
            _ => bands.push(ExposureRange::new(top - half, top + half, entry.exposure_s)),
        }
    }
    ExposurePlan::new(bands)
}

/// Layers read back one group at a time, encoded in parallel and pushed in order.
struct Layers<'a, O> {
    source: &'a mut O,
    plan: &'a LayerPlan,
    pixel_mm2: f32,
    /// Whether the new container mirrors the plate along X, or lays it from the other edge,
    /// where the file did not.
    columns_reversed: bool,
    rows_reversed: bool,
}

impl<O: OpenFile> Feed for Layers<'_, O> {
    type Done = Converted;

    fn feed<S: LayerSink>(
        &mut self,
        sink: &mut S,
        observer: &mut dyn Observer,
    ) -> Result<Option<Converted>, PipelineError> {
        let facts = self.source.facts();
        let (width_px, height_px) = (facts.width_px, facts.height_px);
        let total = facts.layers.len();
        let group = rayon::current_num_threads().max(1);
        let mut converted = Converted {
            layers: 0,
            volume_mm3: 0.0,
        };

        for start in (0..total).step_by(group) {
            if observer.cancelled() {
                return Ok(None);
            }
            let read = (start..total.min(start + group))
                .map(|index| {
                    let runs = self.source.layer(index as u32).map_err(|source| {
                        PipelineError::Decode {
                            layer: index,
                            source,
                        }
                    })?;
                    Ok((index, runs))
                })
                .collect::<Result<Vec<_>, PipelineError>>()?;
            let encoded: Vec<_> = read
                .par_iter()
                .map(|(index, runs)| {
                    let thickness = self.plan.thickness_of(*index).unwrap_or(0.0);
                    let layer = layer_of(width_px, height_px, runs);
                    let layer = layer.mirrored(self.columns_reversed, self.rows_reversed);
                    (
                        S::encode(&layer),
                        cured_mm3(runs, self.pixel_mm2 * thickness),
                    )
                })
                .collect();
            for (layer, volume_mm3) in encoded {
                sink.push(layer).map_err(PipelineError::from)?;
                converted.layers += 1;
                converted.volume_mm3 += volume_mm3;
            }
            observer.layers(converted.layers, total);
        }
        Ok(Some(converted))
    }

    fn volume_mm3(done: &Converted) -> f32 {
        done.volume_mm3
    }
}

fn layer_of(width_px: u32, height_px: u32, runs: &[Run]) -> LayerRuns {
    let mut layer = LayerRuns::builder(width_px, height_px);
    for run in runs {
        layer.push(run.length, run.value);
    }
    layer.finish()
}

/// What a layer cures: each pixel's grey as a share of a full voxel of `voxel_mm3`.
fn cured_mm3(runs: &[Run], voxel_mm3: f32) -> f32 {
    let lit: f32 = runs
        .iter()
        .map(|run| run.length as f32 * f32::from(run.value) / 255.0)
        .sum();
    lit * voxel_mm3
}
