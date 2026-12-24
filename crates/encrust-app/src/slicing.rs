use core_engine::project::SlicingState;
use std::num::NonZeroU8;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use core_engine::{Cutting, Plate};
use core_format::{ExposurePlan, ExposureRange};
use core_geometry::Scalar;
use core_raster::RasterSettings;
use core_slicer::{AdaptiveSettings, ONE_SAMPLE, WINDOW_LAYERS};
use printer_profiles::{Catalogue, EdgeSmoothing, MaterialProfile, PrinterProfile, Renamed};

use crate::i18n::tr;
use crate::job::{
    Outcome, SliceJob, SliceRequest, SlicedFormat, free_bytes, models_of, worker_threads,
};
use crate::network::Destination;
use crate::preview::Fold;
use crate::scene::Scene;
use crate::status::Status;
use core_pipeline::{PanelOverrides, Tolerance, raster_settings};

mod kept;
mod plates;
mod print_settings;
mod short;

use kept::KeptSlice;
pub use kept::{SliceInputs, ToSend};
pub use plates::{NotHere, PlateHands, Queued};
pub use print_settings::PrintSettings;
use short::{Asked, HeldBack};

/// The exposures a change of layer height carried along, as they stood before it, so
/// that the panel can say so and put them back; see `docs/decisions/0128`.
#[derive(Debug, Clone, PartialEq)]
pub struct Rescaled {
    /// The layer height they were for, millimetres.
    pub from_mm: Scalar,
    pub exposure_s: f32,
    pub bands: Vec<ExposureRange>,
}

/// What the window will slice with, and the job it has running.
pub struct Slicing {
    /// The printer the masks are drawn for. Without it there is no panel to draw on.
    pub printer: Option<PrinterProfile>,
    /// The catalogue id of that printer, when it came from the catalogue. It is what a
    /// resin is retuned against.
    pub printer_id: Option<String>,
    /// The resin as the current printer needs it, which is what the file is written with.
    pub material: MaterialProfile,
    /// The resin as it was loaded, tuning tables and all, so a new printer can retune it.
    base_material: MaterialProfile,
    pub resin_id: Option<String>,
    /// Whether a resin was ever chosen. Nothing ships an exposure, so without one the
    /// window refuses to slice rather than printing at invented numbers (ADR 0196).
    chosen_resin: bool,
    /// Every printer and resin the picker offers.
    pub catalogue: Catalogue,
    /// The rules an adaptive stack follows, or `None` for one thickness throughout.
    pub adaptive: Option<AdaptiveSettings>,
    /// Exposure bands over the resin's own, edited in the Slicing panel.
    pub exposure: Vec<ExposureRange>,
    /// How many planes are sampled inside each layer's band.
    pub samples: NonZeroU8,
    /// How a mask's edge is shaded, taken from the resin when one is chosen.
    pub edges: EdgeSmoothing,
    /// Whether every island is taken out of the written file.
    pub remove_islands: bool,
    /// How many layers more of what stood on an island taken out go too, one a pass,
    /// when islands are taken out at all (ADR 0228).
    pub hanging_passes: u32,
    /// What the save dialog offers and what a `.ctb` name is written at.
    pub format: SlicedFormat,
    /// The exposures the last change of layer height carried along, as they were.
    rescaled: Option<Rescaled>,
    pub job: Option<SliceJob>,
    /// The file the last job wrote, until someone takes it. What happens to it next is
    /// not this module's business; see `network`.
    written: Option<Written>,
    /// What the running job writes from and where it goes, when it writes a file to be sent.
    to_send: Option<ToSend>,
    /// The plate and file of the running job.
    asked: Option<Asked>,
    /// A slice the memory left would not hold, until the user answers it.
    held_back: Option<HeldBack>,
    /// Whether the job being started goes on where the memory left would not hold it.
    despite_memory: bool,
    /// The last file written to be sent of each plate, for the next printer; see `kept`.
    kept: std::collections::HashMap<crate::scene::PlateKey, KeptSlice>,
    /// How many times a printer or resin has been taken into hand this run; see
    /// `History::observe`.
    chosen: u64,
    /// Plates still to cut, most recent last, for a run over the whole project. One job
    /// runs at a time: the machine's cores go into the layers of one plate, not into two
    /// plates at once.
    queued: Vec<Queued>,
    /// Which plate's printer and resin are in hand, and the panel of each plate left.
    plates: PlateHands,
}

/// A file a job wrote, and what it was written for.
pub struct Written {
    pub path: PathBuf,
    /// What it was written from and where it goes, when it is to be sent on rather than kept
    /// where it is.
    pub to_send: Option<ToSend>,
}

impl Default for Slicing {
    fn default() -> Self {
        let material = MaterialProfile::default();
        let state = SlicingState::default();
        Self {
            printer: None,
            printer_id: None,
            base_material: material.clone(),
            material,
            resin_id: None,
            chosen_resin: false,
            // The shipped catalogue is pinned by a test in printer-profiles; a build that
            // broke one of its files opens with an empty picker rather than not at all.
            catalogue: Catalogue::bundled().unwrap_or_default(),
            adaptive: None,
            exposure: Vec::new(),
            samples: ONE_SAMPLE,
            edges: EdgeSmoothing::default(),
            remove_islands: state.remove_islands,
            hanging_passes: state.hanging_passes,
            format: state.format.into(),
            rescaled: None,
            job: None,
            written: None,
            to_send: None,
            asked: None,
            held_back: None,
            despite_memory: false,
            kept: std::collections::HashMap::new(),
            chosen: 0,
            queued: Vec::new(),
            plates: PlateHands::default(),
        }
    }
}

impl Slicing {
    /// Lays the user's own profile directory over the shipped catalogue. A directory
    /// that is not there is normal; one that cannot be read is worth saying out loud.
    /// Answers the profiles moved to ids of their own on the way (ADR 0261).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn load_user_profiles(&mut self, status: &mut Status) -> Vec<Renamed> {
        let Some(dir) = printer_profiles::user_dir() else {
            return Vec::new();
        };
        let loaded = self
            .catalogue
            .overlay(&dir)
            .and_then(|()| self.catalogue.give_own_ids());
        loaded.unwrap_or_else(|error| {
            *status = Status::failed(&anyhow::Error::new(error).context(tr!(
                "slicing-cannot-read-profiles",
                dir = dir.display().to_string()
            )));
            Vec::new()
        })
    }

    /// Lays the profiles the page keeps over the shipped catalogue; a browser has no
    /// directory to give.
    #[cfg(target_arch = "wasm32")]
    pub fn load_user_profiles(&mut self, status: &mut Status) -> Vec<Renamed> {
        let store = std::sync::Arc::new(crate::web::profiles::PageProfiles);
        let loaded = self
            .catalogue
            .overlay_store(store)
            .and_then(|()| self.catalogue.give_own_ids());
        loaded.unwrap_or_else(|error| {
            *status = Status::failed(
                &anyhow::Error::new(error).context(tr!("slicing-cannot-read-profiles-browser")),
            );
            Vec::new()
        })
    }

    /// The resin as it was loaded, which is what a project file records: the retuned copy
    /// follows from it and the printer.
    pub fn base_material(&self) -> &MaterialProfile {
        &self.base_material
    }

    /// A new resin, as loaded. It is retuned for the printer in hand and brings the layer
    /// height it was measured at with it.
    pub fn set_material(&mut self, material: MaterialProfile) {
        self.base_material = material;
        self.chosen_resin = true;
        self.retune();
    }

    /// A new printer. The resin in hand stays only where it is set up on it, and gives way
    /// to the first that is, or to none: another light engine's exposure is no calibration.
    pub fn set_printer(&mut self, printer: PrinterProfile, id: Option<String>) {
        let format = SlicedFormat::stated_by(&printer);
        self.printer = Some(printer);
        self.printer_id = id;
        self.format = format;
        self.adopt_default_resin();
        self.retune();
    }

    /// The container to slice into. One the machine in hand cannot be written — a
    /// `.cxdlp` for a name carrying no model code — gives way to the default, so a
    /// profile or a restored session never arms a button that can only fail.
    pub fn set_format(&mut self, format: SlicedFormat) {
        self.format = match self.printer.as_ref() {
            Some(printer) => format.or_default_for(printer),
            None => format,
        };
    }

    /// No machine in hand, which is what removing the last one leaves. The resin stays:
    /// it is the user's, until the next machine finds it not set up there.
    pub fn clear_printer(&mut self) {
        self.printer = None;
        self.printer_id = None;
        self.format = SlicedFormat::default();
        self.retune();
    }

    /// Whether a resin was chosen. Without one there is no measured exposure to print at.
    pub fn has_resin(&self) -> bool {
        self.chosen_resin
    }

    /// What the resin picker shows: not having one is a state, not a resin called "no
    /// resin".
    pub fn resin_name(&self) -> String {
        match self.chosen_resin {
            true => self.material.name.clone(),
            false => tr!("slicing-select-resin"),
        }
    }

    /// Reads the resin in hand back out of the catalogue after it was edited there, and
    /// trades it for one of the printer's own if it is no longer set up on this printer.
    pub fn reload_resin(&mut self) {
        if let Some(id) = self.resin_id.clone() {
            match self.catalogue.resin(&id) {
                Ok(entry) => self.base_material = entry.profile.clone(),
                // A resin deleted in Settings is no longer the resin in hand, and there
                // is no measured exposure to fall back on (ADR 0196).
                Err(_) => self.drop_resin(),
            }
        }
        self.adopt_default_resin();
        self.retune();
    }

    /// A printer brings its own resin when the one in hand is not set up on it: the first
    /// the user has on it, or none, because numbers measured elsewhere are not a
    /// calibration and a resin nobody added is not theirs to print with (ADR 0158).
    fn adopt_default_resin(&mut self) {
        let set_up = self
            .printer_id
            .as_deref()
            .is_none_or(|printer| self.base_material.is_tuned_for(printer));
        if self.resin_id.is_some() && set_up {
            return;
        }
        let first = (self.printer_id.as_deref())
            .and_then(|printer| self.catalogue.resin_on(printer, None))
            .and_then(|id| self.catalogue.resin(id).ok());
        let Some(entry) = first else {
            if self.resin_id.is_some() {
                self.drop_resin();
            }
            return;
        };
        self.resin_id = Some(entry.id.clone());
        self.base_material = entry.profile.clone();
        self.chosen_resin = true;
    }

    /// No resin in hand, and no exposure to slice at until one is chosen.
    fn drop_resin(&mut self) {
        self.resin_id = None;
        self.chosen_resin = false;
        self.base_material = MaterialProfile::default();
    }

    /// How many printers and resins have been taken into hand. The undo stack watches it
    /// so that the layer height and exposures a profile brings with it are not taken for
    /// an edit the user made; see `docs/decisions/0192`.
    pub fn chosen(&self) -> u64 {
        self.chosen
    }

    /// The resin this printer needs, out of the resin as it was loaded.
    fn retune(&mut self) {
        self.chosen += 1;
        self.material = self.starting_material();
        self.edges = self.base_material.edges;
        self.rescaled = None;
    }

    /// The resin as the printer in hand starts from it.
    fn starting_material(&self) -> MaterialProfile {
        match self.tuning_id() {
            Some(id) => self.base_material.starting_point(id),
            None => self.base_material.clone(),
        }
    }

    /// The printer whose table the resin takes: the one in hand, or the one an edited printer
    /// file still names.
    fn tuning_id(&self) -> Option<&str> {
        let named = || self.catalogue.id_of_printer(self.printer.as_ref()?);
        self.printer_id.as_deref().or_else(named)
    }

    /// The layer height the stack is cut at, millimetres: the thickest layer, when the
    /// stack is adaptive.
    pub fn layer_height_mm(&self) -> Scalar {
        self.material.layer_height_mm
    }

    /// Cuts at `layer_height_mm` from now on, carrying the exposures along the resin's
    /// working curve so that a layer cures as deep as it did. What they were is kept for
    /// [`Slicing::revert_exposure`].
    pub fn set_layer_height(&mut self, layer_height_mm: Scalar) {
        let from_mm = self.material.layer_height_mm;
        if (layer_height_mm - from_mm).abs() < f32::EPSILON {
            return;
        }
        let before = self.rescaled.take().unwrap_or_else(|| Rescaled {
            from_mm,
            exposure_s: self.material.exposure_s,
            bands: self.exposure.clone(),
        });
        // Back at the height they were set for, they are put back as they were rather
        // than carried there and back.
        if (layer_height_mm - before.from_mm).abs() < f32::EPSILON {
            self.material.layer_height_mm = layer_height_mm;
            self.material.exposure_s = before.exposure_s;
            self.exposure = before.bands;
            return;
        }
        for band in &mut self.exposure {
            band.exposure_s = self.material.exposure_at(band.exposure_s, layer_height_mm);
        }
        self.material = self.material.rescaled_to(layer_height_mm);
        self.rescaled = Some(before);
    }

    /// What the last change of layer height carried along, while nobody has touched it.
    pub fn rescaled(&self) -> Option<&Rescaled> {
        self.rescaled.as_ref()
    }

    /// Puts back the exposures the last change of layer height carried along, at the
    /// height it changed to.
    pub fn revert_exposure(&mut self) {
        if let Some(before) = self.rescaled.take() {
            self.material.exposure_s = before.exposure_s;
            self.exposure = before.bands;
        }
    }

    /// An exposure was set by hand, so there is nothing carried along left to point at.
    pub fn exposure_edited(&mut self) {
        self.rescaled = None;
    }

    /// How the stack will be cut: the height, the adaptive rules over it, and as many planes a
    /// layer as the panel reads.
    pub fn cutting(&self) -> Cutting {
        Cutting {
            samples: self.samples,
            layer_height_mm: self.layer_height_mm(),
            adaptive: self.adaptive,
            compensation: self.material.compensation,
            slice_window: WINDOW_LAYERS,
        }
        .sampled_for(self.raster_settings().as_ref())
    }

    /// Whether the printer in hand moves the plate to each layer's own Z.
    pub fn printer_reads_variable_height(&self) -> bool {
        self.printer
            .as_ref()
            .is_some_and(|printer| printer.firmware.variable_layer_height)
    }

    /// Whether the printer in hand reads the per-layer tables rather than the header
    /// alone, which is what an exposure band needs.
    pub fn printer_reads_per_layer(&self) -> bool {
        self.printer
            .as_ref()
            .is_some_and(|printer| printer.firmware.per_layer_settings)
    }

    /// Height above which an exposure band takes effect. Everything below is the bottom
    /// block and its transition, which keep the resin's own ramp; see ADR 0090.
    pub fn band_floor_mm(&self) -> Scalar {
        let material = &self.material;
        let held = material.bottom_layers + u32::from(material.transition_layers);
        held as Scalar * self.layer_height_mm()
    }

    /// Whether the resin in hand carries numbers measured for the printer in hand.
    pub fn resin_is_tuned(&self) -> bool {
        self.printer_id
            .as_deref()
            .is_some_and(|id| self.base_material.is_tuned_for(id))
    }

    /// Why the Slice button is greyed out, or `None` when it is not.
    pub fn blocker(&self, scene: &Scene) -> Option<String> {
        if self.printer.is_none() {
            return Some(tr!("slicing-pick-machine"));
        }
        if !self.chosen_resin {
            return Some(tr!("slicing-add-resin"));
        }
        if !scene.has_printable(scene.active_plate()) {
            return Some(tr!("slicing-nothing-visible"));
        }
        if scene.supports_pending(scene.active_plate()) {
            return Some(tr!("slicing-supports-growing"));
        }
        self.panel_blocker()
    }

    /// Why the printer and resin in hand, with the panel over them, cannot cut any plate.
    fn machine_blocker(&self) -> Option<String> {
        if self.printer.is_none() {
            return Some(tr!("slicing-pick-machine"));
        }
        if !self.chosen_resin {
            return Some(tr!("slicing-add-resin"));
        }
        self.panel_blocker()
    }

    /// Why the printer in hand cannot read what the panel over it is set to.
    fn panel_blocker(&self) -> Option<String> {
        if !self.exposure.is_empty() && !self.printer_reads_per_layer() {
            return Some(tr!("layers-bands-refused"));
        }
        if self.adaptive.is_some() && !self.printer_reads_variable_height() {
            return Some(tr!("slicing-steps-by-header"));
        }
        let varies = !self.exposure.is_empty() || self.adaptive.is_some();
        if varies && self.format.is_one_for_the_stack() {
            let format = self.format.extension();
            return Some(tr!("slicing-one-for-the-stack", format = format));
        }
        None
    }

    /// Starts a job cutting `plate` into `output`. Fails when there is nothing on it, and a
    /// failed start leaves the next file to be written where the user names it, not sent.
    pub fn start(&mut self, scene: &Scene, plate: u32, output: PathBuf) -> Result<()> {
        let started = self.spawn(scene, plate, output);
        if started.is_err() {
            self.to_send = None;
        }
        started
    }

    fn spawn(&mut self, scene: &Scene, plate: u32, output: PathBuf) -> Result<()> {
        let Some(printer) = self.printer.clone() else {
            bail!(tr!("slicing-no-printer"));
        };
        if !self.chosen_resin {
            bail!(tr!("slicing-no-resin"));
        }
        let models = models_of(scene, plate);
        if models.is_empty() {
            bail!(tr!("slicing-nothing-visible-error"));
        }
        if scene.supports_pending(plate) {
            bail!(tr!("slicing-supports-growing-error"));
        }
        // The output name has the last word on the container, and only the profile knows
        // which revision of it the machine reads; see ADR 0047.
        let format = SlicedFormat::of(&output, self.format.ctb_version())
            .with_context(|| tr!("slicing-no-format", path = output.display().to_string()))?
            .at_revision_of(printer.output);

        self.held_back = None;
        self.asked = scene.plates().get(plate as usize).map(|plate| Asked {
            plate: plate.key,
            output: output.clone(),
        });
        self.job = Some(SliceJob::spawn(SliceRequest {
            plate: Plate {
                models,
                printer,
                material: self.material.clone(),
                panel: self.overrides(),
                cutting: self.cutting(),
                exposure: ExposurePlan::new(self.exposure.clone()),
                remove_islands: self.remove_islands,
                hanging_passes: self.hanging_passes,
                format,
                raster_window: worker_threads(),
                created_unix_s: now_unix_s(),
            },
            output,
            threads: worker_threads(),
            free_bytes,
            despite_memory: self.despite_memory,
        }));
        Ok(())
    }

    /// How the stack is folded as it is written: what the plate holds, and whether islands
    /// come out.
    pub fn fold(&self) -> Fold {
        Fold {
            held_layers: self.material.bottom_layers as usize,
            remove_islands: self.remove_islands,
            hanging_passes: self.hanging_passes,
            tolerance: Tolerance::of(&self.material),
        }
    }

    /// The panel the masks are drawn for, or `None` without a printer profile.
    pub fn raster_settings(&self) -> Option<RasterSettings> {
        self.printer
            .as_ref()
            .map(|printer| raster_settings(printer, self.overrides()))
    }

    /// What the window sets over the panel the printer profile describes.
    fn overrides(&self) -> PanelOverrides {
        PanelOverrides::of(self.edges, &self.material)
    }

    /// Drains the running job into the stage notice. Returns whether one is still running,
    /// which is what tells the window it has to keep repainting.
    pub fn poll(&mut self, scene: &Scene, status: &mut Status) -> bool {
        let Some(job) = self.job.as_mut() else {
            return false;
        };
        let Some(outcome) = job.poll() else {
            return true;
        };

        self.job = None;
        if let Outcome::Short(shortage) = outcome {
            self.hold_back(shortage);
            *status = Status::Idle;
            return false;
        }
        let to_send = self.to_send.take();
        if let Outcome::Written { path, .. } = &outcome {
            self.written = Some(Written {
                path: path.clone(),
                to_send,
            });
        }
        let failed = matches!(outcome, Outcome::Failed(_) | Outcome::Cancelled);
        *status = report(outcome, &self.material);
        if failed {
            self.queued.clear();
            return false;
        }
        self.start_queued(scene, status)
    }

    /// Where the last job wrote, until the file is taken.
    pub fn wrote(&self) -> Option<&Path> {
        self.written.as_ref().map(|written| written.path.as_path())
    }

    /// Takes the file the last job wrote, once.
    pub fn take_written(&mut self) -> Option<Written> {
        self.written.take()
    }

    /// Whether the running job writes a file to be sent on to the machine.
    pub fn is_sending(&self) -> bool {
        self.job.is_some() && self.to_send.is_some()
    }

    /// Says the next file written, from `plate` of `scene` as it stands, is for the printer
    /// `to` rather than for a name the user chose, which is what sends it on.
    pub fn send_when_written(&mut self, scene: &Scene, plate: u32, to: Destination) {
        let Some(entry) = scene.plates().get(plate as usize) else {
            return;
        };
        self.to_send = Some(ToSend {
            inputs: SliceInputs::of(self, scene, plate),
            plate: entry.key,
            to,
        });
    }
}

/// Turns a finished job into the line the stage notice shows.
fn report(outcome: Outcome, material: &MaterialProfile) -> Status {
    match outcome {
        Outcome::Written {
            path,
            layers,
            clipped_layers,
            volume_mm3,
        } => {
            let clipped = if clipped_layers == 0 {
                String::new()
            } else {
                tr!("slicing-clipped", count = clipped_layers)
            };
            let weight_g = material.weight_g(volume_mm3);
            let cost = material
                .cost(weight_g, volume_mm3)
                .map(|cost| format!(", {cost:.2} {}", material.details.currency))
                .unwrap_or_default();
            Status::Info(tr!(
                "slicing-wrote",
                path = path.display().to_string(),
                layers = layers,
                volume = format!("{:.1}", volume_mm3 / 1000.0),
                weight = format!("{weight_g:.1}"),
                cost = cost,
                clipped = clipped
            ))
        }
        // Said by a notice of its own, which asks whether to go on.
        Outcome::Short(_) => Status::Idle,
        Outcome::Cancelled => Status::Info(tr!("slicing-cancelled")),
        Outcome::Failed(message) => Status::Error(message),
    }
}

/// The clock the file is stamped with. One that reads before the epoch stamps the epoch:
/// the field is informational and no printer refuses a file over it. `web_time`, because
/// the standard clock panics in a browser.
fn now_unix_s() -> u64 {
    web_time::SystemTime::now()
        .duration_since(web_time::UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests;
