//! What a plate would take to print — layers, time, resin, weight, price and the layers
//! likely to fail — worked out without writing anything.

use std::fmt;
use std::num::NonZeroU8;

use anyhow::{Context, Result};
use core_analysis::Measured;
use core_engine::{Plate, QUICK_CHECK_BIN, Run, bake, cut};
use core_format::PrintJob;
use core_raster::RasterSettings;

use crate::exit::Cancelled;
use crate::pipeline::{Watch, raster_window, report_of};
use crate::progress::{Watching, bar};
use crate::raster_report::write_risks;
use crate::slice_report::SliceReport;
use crate::sliced_file::{cautions_of, warn_of};
use crate::stage::Staged;

/// The stack as cut, and with a printer to draw it for, the print it makes.
pub struct Estimate {
    pub slice: SliceReport,
    pub print: Option<Print>,
}

/// What the masks cure and what that costs in time, resin and money.
#[derive(Clone)]
pub struct Print {
    /// The header the file would carry, its resin volume taken from the masks.
    pub job: PrintJob,
    pub measured: Measured,
    /// The panel the masks were drawn for, which places what they show on the plate.
    pub panel: RasterSettings,
}

impl Print {
    pub fn print_time_s(&self) -> u32 {
        self.job.print_time_s()
    }

    pub fn weight_g(&self) -> f32 {
        self.job.weight_g()
    }

    pub fn cost(&self) -> Option<f32> {
        self.job.cost()
    }
}

/// Cuts `staged`, and with a printer rasterises it too, writing nothing; `quick` reads the
/// panel in the squares of `QUICK_CHECK_BIN`.
pub fn estimate(
    staged: &mut Staged,
    raster: &crate::args::RasterArgs,
    quick: bool,
    watch: &Watch,
) -> Result<Estimate> {
    let mut estimate = kept_or_measured(staged, raster, quick, watch)?;
    // After the kept check, which another plate on the same machine may answer from.
    estimate.slice.cautions.append(&mut staged.cautions);
    Ok(estimate)
}

/// The check a server kept of `staged` as it stands, else one measured now.
fn kept_or_measured(
    staged: &mut Staged,
    raster: &crate::args::RasterArgs,
    quick: bool,
    watch: &Watch,
) -> Result<Estimate> {
    let bin = quick.then_some(QUICK_CHECK_BIN);
    let kept = watch.steps.as_ref().zip(staged.fingerprint.clone());
    if let Some((steps, fingerprint)) = kept {
        let key = fingerprint
            .key
            .then(machine_of(staged, raster, bin).as_bytes());
        let steps = std::sync::Arc::clone(steps);
        let held = &fingerprint.held;
        return steps.check((key, held), || measured(staged, raster, bin, watch));
    }
    measured(staged, raster, bin, watch)
}

/// Everything but the models that decides what a check of `staged` finds.
fn machine_of(staged: &Staged, raster: &crate::args::RasterArgs, bin: Option<NonZeroU8>) -> String {
    format!(
        "{:?} {:?} {:?} {:?} {:?} {} {} {} {bin:?} {}",
        staged.printer,
        staged.material,
        staged.cutting,
        staged.panel,
        staged.exposure,
        staged.remove_islands,
        staged.hanging_passes,
        staged.drainage,
        raster_window(raster),
    )
}

/// Cuts and measures `staged` as [`estimate`] does, with nothing kept.
fn measured(
    staged: &mut Staged,
    raster: &crate::args::RasterArgs,
    bin: Option<NonZeroU8>,
    watch: &Watch,
) -> Result<Estimate> {
    let mut estimate = match staged.take_plate(None, raster_window(raster)) {
        Some(plate) => {
            let (slice, print) = crate::spent::timed("check", || {
                measure_plate(plate, staged.drainage, bin, watch)
            })?;
            warn_of(&slice.cautions);
            Estimate {
                slice,
                print: Some(print),
            }
        }
        None => {
            tracing::warn!("without a printer only the stack is counted: no time, weight or risks");
            let baked =
                bake(&staged.models, &staged.cutting.compensation).context("nothing to slice")?;
            let windows = cut(&baked, &staged.cutting)?;
            let solid = &baked.solid;
            let mut slice = report_of(solid, &windows, staged.drainage, &staged.material);
            windows
                .stream(solid, |sliced| {
                    watch.stop.check()?;
                    slice.absorb(sliced);
                    Ok::<(), anyhow::Error>(())
                })
                .context("cannot slice the model")?;
            Estimate { slice, print: None }
        }
    };
    estimate.slice.finish_drainage();
    Ok(estimate)
}

/// The stack `plate` cuts and the print its masks make, read in squares of `bin` pixels where
/// given, watched for trapped resin where `drainage` asks; the plate is dropped once cut.
pub(crate) fn measure_plate(
    plate: Plate,
    drainage: bool,
    bin: Option<NonZeroU8>,
    watch: &Watch,
) -> Result<(SliceReport, Print)> {
    let run = crate::spent::timed("check:build", || Run::measuring(&plate))?;
    let (material, format) = (plate.material.clone(), plate.format);
    format.check_by_layer(run.job())?;
    drop(plate);
    let mut slice = report_of(run.solid(), run.windows(), drainage, &material);
    slice.cautions = cautions_of(run.job(), format);
    let mut watching = Watching {
        report: &mut slice,
        bar: watch.progress.then(|| bar("layers")),
        stop: watch.stop,
    };
    let measured = crate::spent::timed("check:measure", || match bin {
        Some(bin) => run.measure_binned(bin, &mut watching),
        None => run.measure(&mut watching),
    })?;
    let measured = measured.ok_or(Cancelled)?;
    drop(watching);
    let mut job = run.job().clone();
    job.volume_mm3 = measured.volume_mm3();
    let panel = bin.map_or(*run.panel(), |bin| run.panel().binned(bin));
    let print = Print {
        job,
        measured,
        panel,
    };
    Ok((slice, print))
}

impl Estimate {
    /// The estimate again, once its drainage scan has finished; `None` while it reads layers.
    pub(crate) fn finished_copy(&self) -> Option<Self> {
        Some(Self {
            slice: self.slice.finished_copy()?,
            print: self.print.clone(),
        })
    }

    /// Nothing found would stop the stack printing correctly.
    pub fn is_clean(&self) -> bool {
        self.slice.is_clean()
    }
}

impl fmt::Display for Estimate {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.slice)?;
        let Some(print) = &self.print else {
            return Ok(());
        };
        let job = &print.job;
        writeln!(f, "Estimate")?;
        writeln!(f, "  height        {:.3} mm", job.height_mm())?;
        writeln!(f, "  print time    {}", hours_minutes(print.print_time_s()))?;
        writeln!(
            f,
            "  resin         {:.1} ml, {:.1} g",
            job.volume_mm3 / 1000.0,
            print.weight_g()
        )?;
        if let Some(cost) = print.cost() {
            writeln!(
                f,
                "  cost          {cost:.2} {}",
                job.material.details.currency
            )?;
        }
        write_risks(f, &print.measured)?;
        writeln!(f)
    }
}

pub(crate) fn hours_minutes(seconds: u32) -> String {
    let minutes = seconds.div_ceil(60);
    match (minutes / 60, minutes % 60) {
        (0, minutes) => format!("{minutes} min"),
        (hours, minutes) => format!("{hours} h {minutes:02} min"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_print_time_reads_in_hours_and_whole_minutes() {
        assert_eq!(hours_minutes(59), "1 min", "a started minute counts");
        assert_eq!(hours_minutes(3600), "1 h 00 min");
        assert_eq!(hours_minutes(5 * 3600 + 7 * 60), "5 h 07 min");
    }
}
