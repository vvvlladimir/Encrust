use std::num::NonZeroU8;
use std::path::Path;

use core_analysis::Measured;
use core_format::{PrintJob, ReadWriteSeek};
use core_geometry::Vec2;
use core_pipeline::{
    NewFile, Observer, SlicedFormat, Tolerance, Writing, Written, raster_settings,
};
use core_raster::RasterSettings;
use core_slicer::{LayerPlan, Solid, Windows};

use crate::bake::bake;
use crate::cut::cut;
use crate::error::EngineError;
use crate::memory::{Demand, Shortage};
use crate::plate::Plate;
use crate::preview::thumbnail;

/// The squares of pixels a quick check reads the panel in, two by two: a quarter of the
/// pixels, blind only to islands near the smallest named; see `docs/decisions/0419`.
pub const QUICK_CHECK_BIN: NonZeroU8 = NonZeroU8::MIN.saturating_add(1);

/// A plate ready to be written: baked, with the layers it will be cut in and the header its file
/// carries. Built once, written or measured often; no stack is ever held whole (ADR 0010, 0068).
pub struct Run {
    solid: Solid,
    windows: Windows,
    job: PrintJob,
    panel: RasterSettings,
    format: SlicedFormat,
    fold: Measured,
    raster_window: usize,
}

impl Run {
    /// Bakes `plate`, works out its layers and builds the header its file will carry.
    pub fn of(plate: &Plate) -> Result<Self, EngineError> {
        let display = &plate.printer.display;
        let panel_mm = Vec2::new(display.width_mm, display.height_mm);
        Self::built(plate, thumbnail(&plate.models, panel_mm))
    }

    /// The same for a plate that is only measured, never written: its header carries no
    /// picture, which costs as much to draw as a coarse stack does to cure.
    pub fn measuring(plate: &Plate) -> Result<Self, EngineError> {
        Self::built(plate, None)
    }

    fn built(
        plate: &Plate,
        thumbnail: Option<core_thumbnail::Thumbnail>,
    ) -> Result<Self, EngineError> {
        let baked =
            bake(&plate.models, &plate.cutting.compensation).ok_or(EngineError::EmptyPlate)?;
        let panel = raster_settings(&plate.printer, plate.panel);
        panel.validate().map_err(EngineError::Panel)?;
        let windows = cut(&baked, &plate.cutting.sampled_for(Some(&panel)))?;

        let material = plate.material.on(&plate.printer);
        let mut fold = Measured::new(material.bottom_layers as usize);
        if plate.remove_islands {
            fold = fold.removing_hanging(plate.hanging_passes);
        }

        let job = PrintJob {
            printer: plate.printer.clone(),
            material,
            raster: panel,
            plan: windows.plan().clone(),
            // Only known once the stack has been cut; `finish` lays it down again
            // (ADR 0067).
            volume_mm3: 0.0,
            exposure: plate.exposure.clone(),
            thumbnail,
            created_unix_s: plate.created_unix_s,
        };

        Ok(Self {
            solid: baked.solid,
            windows,
            job,
            panel,
            format: plate.format,
            fold,
            raster_window: plate.raster_window,
        })
    }

    /// The whole plate in plate coordinates, which is what gets cut.
    pub fn solid(&self) -> &Solid {
        &self.solid
    }

    /// The stack as it is cut, a window of layers at a time.
    pub fn windows(&self) -> &Windows {
        &self.windows
    }

    /// Where every layer of this run starts and stops.
    pub fn plan(&self) -> &LayerPlan {
        self.windows.plan()
    }

    /// How many layers the plate is cut into.
    pub fn layer_count(&self) -> usize {
        self.windows.layer_count()
    }

    /// The panel the masks are drawn for.
    pub fn panel(&self) -> &RasterSettings {
        &self.panel
    }

    /// Everything the file carries but the masks.
    pub fn job(&self) -> &PrintJob {
        &self.job
    }

    /// What writing the plate holds at its peak over the plate itself, bytes, with
    /// `layers_at_once` drawn together.
    pub fn peak_bytes(&self, layers_at_once: usize) -> u64 {
        self.demand().peak_bytes(layers_at_once)
    }

    /// Draws no more layers at once than `free_bytes` holds. Where not even one fits, says what
    /// one takes, and draws one at a time if written all the same.
    pub fn fit(&mut self, free_bytes: u64) -> Result<(), Shortage> {
        let fit = self
            .demand()
            .layers_within(free_bytes, 1..=self.raster_window.max(1));
        self.raster_window = fit.unwrap_or(1);
        fit.map(drop)
    }

    fn demand(&self) -> Demand {
        Demand::of(&self.solid, &self.windows, &self.panel)
    }

    /// Cuts, rasterises and writes the whole stack into `sink`, a window at a time. `name` is the
    /// file name without directory or extension; `None` means cancelled.
    pub fn write(
        &self,
        name: &str,
        sink: &mut dyn ReadWriteSeek,
        observer: &mut dyn Observer,
    ) -> Result<Option<Written>, EngineError> {
        Ok(core_pipeline::write_to(
            &self.writing(name),
            sink,
            observer,
        )?)
    }

    /// The same into a file at `path`, where a run that fails or is cancelled leaves
    /// whatever stood there.
    pub fn write_file(
        &self,
        path: &Path,
        observer: &mut dyn Observer,
    ) -> Result<Option<Written>, EngineError> {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Ok(core_pipeline::write(&self.writing(&name), path, observer)?)
    }

    /// The same with the file left aside, for a caller that judges what was written before it
    /// takes the place of what stands at `path`.
    pub fn write_aside(
        &self,
        path: &Path,
        observer: &mut dyn Observer,
    ) -> Result<Option<(Written, NewFile)>, EngineError> {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        Ok(core_pipeline::write_aside(
            &self.writing(&name),
            path,
            observer,
        )?)
    }

    /// Measures what the stack cures without writing it anywhere, so a caller can say
    /// what the print takes before committing to a file.
    pub fn measure(&self, observer: &mut dyn Observer) -> Result<Option<Measured>, EngineError> {
        self.measure_on(&self.panel, observer)
    }

    /// The same on the panel read in squares of `bin` pixels: quicker, blind to what is
    /// smaller than a square; its risks are placed by `panel().binned(bin)`.
    pub fn measure_binned(
        &self,
        bin: NonZeroU8,
        observer: &mut dyn Observer,
    ) -> Result<Option<Measured>, EngineError> {
        self.measure_on(&self.panel.binned(bin), observer)
    }

    fn measure_on(
        &self,
        panel: &RasterSettings,
        observer: &mut dyn Observer,
    ) -> Result<Option<Measured>, EngineError> {
        Ok(core_pipeline::measure(
            &self.solid,
            &self.windows,
            panel,
            &Tolerance::of(&self.job.material),
            self.fold.clone(),
            usize::MAX,
            observer,
        )?)
    }

    fn writing<'a>(&'a self, name: &'a str) -> Writing<'a> {
        Writing {
            format: self.format,
            name,
            job: &self.job,
            source: &self.solid,
            windows: &self.windows,
            settings: &self.panel,
            window: self.raster_window,
            fold: self.fold.clone(),
        }
    }
}
