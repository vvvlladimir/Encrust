//! The stages one model goes through onto the plate, and the cut of a staged plate into a file.
//! The single run, the batch and a multi-model plate share it; `stage` assembles a plate.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result};
use core_analysis::Measured;
use core_engine::{Cutting, bake, cut};
use core_geometry::{DEFAULT_WELD_TOLERANCE, Mesh, Scalar, settle, weld};
use core_mesh_io::{Loaded, loader_for_extension};
use core_pipeline::{
    NewFile, PanelOverrides, PipelineError, Tolerance, raster_settings, refuse_blank,
};
use core_slicer::{AdaptiveSettings, Solid, Windows};
use printer_profiles::{EdgeSmoothing, MaterialProfile, PrinterProfile};

use crate::args::{ImportArgs, JobArgs, RasterArgs};
use crate::exit::Stop;
use crate::outputs::Held;
use crate::png_stack::{NewStack, write_stack};
use crate::profiles::Chosen;
use crate::raster_report::RasterReport;
use crate::report::{ImportReport, describe_fit};
use crate::slice_report::SliceReport;
use crate::sliced_file::{asked_revision, format_of, write_plate};
use crate::stage::{self, Part, Staged};
use crate::steps::Steps;

mod checked;
mod inspect;
mod oriented;
mod relief;

use checked::checked;
pub(crate) use checked::{read_again, repair_refused, saved_model_report, with_bar};
use inspect::talk_mapping;
pub use inspect::{Inspect, inspect};
pub use oriented::{OrientChoice, OrientSummary, orient_settings};
use relief::press_relief;

/// How a run talks while it works, and what can stop it.
pub struct Watch<'a> {
    /// Print each stage as it finishes, which a single run wants and a batch does not: a
    /// folder of two hundred models would bury its own summary.
    pub talk: bool,
    /// Draw a bar over the layers as they are written.
    pub progress: bool,
    pub stop: &'a Stop,
    /// Whether a recipe's save steps write their file, which `estimate` turns off.
    pub writes: bool,
    /// What a server keeps between runs, for this run to reuse and add to; none for one run.
    pub steps: Option<Arc<Steps>>,
    /// What the run writes beside its main output, for its command to settle at the end.
    pub held: Held,
}

impl<'a> Watch<'a> {
    /// A run that prints nothing and stops on `stop`.
    pub fn quiet(stop: &'a Stop) -> Self {
        Self {
            talk: false,
            progress: false,
            stop,
            writes: true,
            steps: None,
            held: Held::default(),
        }
    }
}

/// What one run found and wrote: a part per model on the plate, and the stack they made.
pub struct Outcome {
    pub parts: Vec<Part>,
    pub output: PathBuf,
    pub slice: SliceReport,
    pub raster: Option<RasterReport>,
}

impl Outcome {
    /// Nothing found would stop this plate printing correctly.
    pub fn is_clean(&self) -> bool {
        self.parts.iter().all(Part::is_clean)
            && self.slice.is_clean()
            && self.raster.as_ref().is_none_or(RasterReport::is_clean)
    }
}

/// Loads, repairs, places, hollows, supports and slices one model into `output`, asking
/// `watch.stop` between stages and between windows of layers.
pub fn slice_one(
    input: &Path,
    output: &Path,
    job: &JobArgs,
    chosen: &Chosen,
    watch: &Watch,
) -> Result<Outcome> {
    let mut staged = stage::models(&[input.to_path_buf()], false, job, chosen, watch)?;
    let (slice, raster) = slice_staged(&mut staged, output, job, watch)?;
    Ok(Outcome {
        parts: staged.parts,
        output: output.to_path_buf(),
        slice,
        raster,
    })
}

/// Loads, welds and checks the model and says what import found; all a run asks after that,
/// from a repair to a turn, is an edit of the plate (ADR 0458).
pub fn import(
    input: &Path,
    args: &ImportArgs,
    chosen: &Chosen,
    watch: &Watch,
) -> Result<(Mesh, ImportReport)> {
    let talk = watch.talk;
    let profile = chosen.printer.as_ref();
    let loaded = crate::spent::timed("import:read", || match &watch.steps {
        Some(steps) => steps.loaded(input, || load(input)),
        None => load(input).map(Arc::new),
    })?;
    if talk {
        talk_mapping(&loaded);
    }
    let welded = crate::spent::timed("import:weld", || weld(&loaded.mesh, args.weld_tolerance));
    // Before the orientation fix, which rewinds the faces the file's texture map is indexed by.
    let mut mesh = press_relief(welded.mesh.clone(), &welded, &loaded, args, talk)?;
    let import = crate::spent::timed("import:check", || {
        checked(
            &mut mesh,
            (input, welded, loaded.is_mapped()),
            args,
            profile,
        )
    })?;
    Ok((mesh, import))
}

/// How the stack is cut, and what the resin's shrinkage does to it on the way in.
pub fn cutting_of(job: &JobArgs, material: &MaterialProfile, talk: bool) -> Cutting {
    let (layer_height, compensation) = (material.layer_height_mm, &material.compensation);
    if talk && !compensation.scales_nothing() {
        println!(
            "Shrinkage: sliced at {:.3} % of X, {:.3} % of Y, {:.3} % of Z\n",
            compensation.shrink_x_pct, compensation.shrink_y_pct, compensation.shrink_z_pct
        );
    }
    Cutting {
        layer_height_mm: layer_height,
        adaptive: job
            .slicing
            .adaptive
            .then(|| adaptive_settings(job, layer_height, talk)),
        samples: job.slicing.samples_per_layer,
        compensation: *compensation,
        slice_window: job.slicing.slice_window,
    }
}

/// Cuts the staged plate and writes it, or only measures it when there is no panel to draw on.
/// A printable file is the engine's run; a PNG stack or no printer is cut here, no container.
pub fn slice_staged(
    staged: &mut Staged,
    output: &Path,
    job: &JobArgs,
    watch: &Watch,
) -> Result<(SliceReport, Option<RasterReport>)> {
    let format = format_of(output);
    let window = raster_window(&job.raster);
    if format.is_some() && staged.printer.is_none() {
        anyhow::bail!(
            "writing {} needs the machine it is for: name it with --printer or --profile",
            output.display()
        );
    }
    let plate = format
        .and_then(|format| staged.take_plate(Some(format), window))
        .map(|mut plate| {
            plate.format = asked_revision(plate.format, job.raster.ctb_version);
            plate
        });
    let (mut slice, raster, aside) = match plate {
        Some(plate) => write_plate(plate, output, staged.drainage, watch)
            .map(|(slice, raster, file)| (slice, Some(raster), Some(Aside::File(file))))?,
        None => cut_without_a_container(staged, output, window, watch.stop)?,
    };

    slice.finish_drainage();
    let refused = job.strict
        && !(staged.parts.iter().all(Part::is_clean)
            && slice.is_clean()
            && raster.as_ref().is_none_or(RasterReport::is_clean));
    let written = aside.is_some();
    if let Some(aside) = aside.filter(|_| !refused) {
        if let Some(raster) = &raster {
            refuse_blank(&raster.measured).map_err(|error| blank_said(error, &staged.parts))?;
        }
        aside
            .keep()
            .with_context(|| format!("cannot write {}", output.display()))?;
    }
    watch.held.settle(refused)?;
    if watch.talk {
        print!("{slice}");
        if let Some(raster) = &raster {
            print!("{raster}");
        }
        if refused && written {
            println!("\n--strict: {} was not kept", output.display());
        }
    }
    Ok((slice, raster))
}

/// Why nothing would print, with how far each of `parts` stands off or outgrows the plate.
fn blank_said(blank: PipelineError, parts: &[Part]) -> anyhow::Error {
    let off: Vec<String> = parts
        .iter()
        .filter_map(|part| Some((&part.name, part.fit()?)))
        .filter(|(_, check)| !check.fit.fits())
        .map(|(name, check)| format!("{name} on {}", describe_fit(check)))
        .collect();
    match off.is_empty() {
        true => blank.into(),
        false => anyhow::anyhow!("{blank}: {}", off.join("; ")),
    }
}

/// What a run wrote beside its output, where it goes only if the run keeps it: a `--strict` run
/// that found something leaves the output as it was.
enum Aside {
    File(NewFile),
    Stack(NewStack),
}

impl Aside {
    fn keep(self) -> Result<()> {
        match self {
            Self::File(file) => Ok(file.keep()?),
            Self::Stack(stack) => stack.keep(),
        }
    }
}

/// The stack cut for a PNG directory, or only counted when no profile leaves nothing to
/// draw on.
fn cut_without_a_container(
    staged: &Staged,
    output: &Path,
    raster_window: usize,
    stop: &Stop,
) -> Result<(SliceReport, Option<RasterReport>, Option<Aside>)> {
    let material = &staged.material;
    let panel = staged
        .printer
        .as_ref()
        .map(|profile| raster_settings(profile, staged.panel));
    let cutting = staged.cutting.sampled_for(panel.as_ref());
    let baked = bake(&staged.models, &cutting.compensation).context("nothing to slice")?;
    let windows = cut(&baked, &cutting)?;
    let solid = &baked.solid;
    let mut slice = report_of(solid, &windows, staged.drainage, material);

    let Some(settings) = panel else {
        tracing::warn!("rasterisation needs --profile to know the panel; nothing was written");
        measure(solid, &windows, &mut slice, stop)?;
        return Ok((slice, None, None));
    };

    settings
        .validate()
        .context("the panel cannot produce a usable mask")?;
    let mut stack = NewStack::beside(output)?;
    let report = write_stack(
        solid,
        &windows,
        &mut slice,
        &settings,
        &mut stack,
        &Tolerance::of(material),
        raster_window,
        fold_of(staged.remove_islands, staged.hanging_passes, material),
        stop,
    )
    .with_context(|| format!("cannot write the mask stack to {}", output.display()))?;
    Ok((slice, Some(report), Some(Aside::Stack(stack))))
}

/// An empty report over `windows`, watching the stack for trapped resin when `drainage`
/// asks for it; `material` is the resin the run prints with, whose fit drift it reports.
pub fn report_of(
    solid: &Solid,
    windows: &Windows,
    drainage: bool,
    material: &MaterialProfile,
) -> SliceReport {
    let mut slice = SliceReport::new(windows.settings(), windows.plan().clone());
    slice.fit_drift_mm = material.compensation.fit_drift_mm();
    slice.hole_drift_mm = material.compensation.hole_drift_mm();
    if drainage && let Some(bounds) = solid.aabb() {
        slice.watch_drainage(bounds.mins.truncate(), bounds.maxs.truncate());
    }
    slice
}

/// How the stack folds as it is written: how many bottom layers the plate holds, whether
/// islands come out, and how many layers more of what hung on them.
pub fn fold_of(remove_islands: bool, hanging_passes: u32, material: &MaterialProfile) -> Measured {
    let fold = Measured::new(material.bottom_layers as usize);
    if remove_islands {
        fold.removing_hanging(hanging_passes)
    } else {
        fold
    }
}

/// Layers rasterised at once, which defaults to one per thread.
pub fn raster_window(args: &RasterArgs) -> usize {
    args.raster_window
        .unwrap_or_else(rayon::current_num_threads)
}

/// What an adaptive run is allowed to do: the layer height becomes its ceiling.
fn adaptive_settings(job: &JobArgs, layer_height: Scalar, talk: bool) -> AdaptiveSettings {
    let settings = AdaptiveSettings {
        cusp_mm: job.slicing.cusp,
        // Half the layer height is a whole divisor of it whatever it is, so the thickest
        // layer the run can reach is the one that was asked for.
        min_height_mm: job.slicing.min_layer_height.unwrap_or(layer_height / 2.0),
        max_height_mm: layer_height,
    };
    let reachable = settings.reachable_max_mm();
    if talk && (reachable - layer_height).abs() > 1e-5 {
        tracing::warn!(
            "{layer_height} mm is not a whole number of {} mm layers, so the thickest \
             layer will be {reachable} mm and the exposure is scaled against that",
            settings.min_height_mm
        );
    }
    settings
}

/// Warns when the command line asks for grey a binary-only `printer` does not take.
pub fn warn_if_grey_ignored(args: &RasterArgs, printer: Option<&PrinterProfile>) {
    let asks_grey = args.anti_alias
        || args.grey_levels.is_some()
        || args.grey_range.is_some()
        || args.blur.is_some_and(|blur| blur != 0)
        || args.smooth_layer_steps;
    if let Some(printer) = printer.filter(|printer| asks_grey && printer.display.binary_only) {
        tracing::warn!(
            "{} takes masks without grey, so --anti-alias, --grey-levels, --grey-range, \
             --blur and --smooth-layer-steps change nothing",
            printer.name
        );
    }
}

/// What the command line sets over the resin's edge smoothing and the panel the printer
/// profile describes.
pub fn overrides_of(args: &RasterArgs, resin: &MaterialProfile) -> PanelOverrides {
    let stated = resin.edges;
    let edges = EdgeSmoothing {
        anti_alias: (stated.anti_alias || args.anti_alias) && !args.no_anti_alias,
        grey_levels: args.grey_levels.or(stated.grey_levels),
        blur_px: args.blur.unwrap_or(stated.blur_px),
        smooth_layer_steps: (stated.smooth_layer_steps || args.smooth_layer_steps)
            && !args.no_smooth_layer_steps,
    };
    PanelOverrides {
        grey_range: args.grey_range,
        ..PanelOverrides::of(edges, resin)
    }
}

/// Cuts the stack to count it, for a run that writes nothing.
fn measure(solid: &Solid, windows: &Windows, report: &mut SliceReport, stop: &Stop) -> Result<()> {
    windows
        .stream(solid, |sliced| {
            stop.check()?;
            report.absorb(sliced);
            Ok::<(), anyhow::Error>(())
        })
        .context("cannot slice the model")
}

pub fn load(path: &Path) -> Result<Loaded> {
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .with_context(|| format!("{} has no file extension", path.display()))?;

    let loader = loader_for_extension(extension)
        .with_context(|| format!("cannot load {}", path.display()))?;
    loader
        .load(path)
        .with_context(|| format!("cannot load {}", path.display()))
}

/// The mesh of the file at `path` as import leaves it, where no option of it was asked for.
pub fn load_settled(path: &Path) -> Result<Mesh> {
    let loaded = load(path)?;
    let mut mesh = weld(&loaded.mesh, DEFAULT_WELD_TOLERANCE).mesh;
    settle(&mut mesh, loaded.is_mapped());
    Ok(mesh)
}

#[cfg(test)]
mod tests;
