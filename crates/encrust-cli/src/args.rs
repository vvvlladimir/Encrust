//! The groups of flags several subcommands share, flattened into each that takes them.

use std::num::NonZeroU8;
use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use core_edit::defaults::{SHOWN_RADIUS_MM, lattice_precision};
use core_edit::ranges;
use core_engine::{ByHand, ShownAt, SupportPlan};
use core_format::ExposureRange;
use core_geometry::{
    DEFAULT_SEAM_TOLERANCE, DEFAULT_SMALLEST_SHELL_MM2, DEFAULT_WELD_TOLERANCE, MendMethod, Scalar,
    Vec3,
};
use core_plate::{OrientGoal, OrientPreset};
use core_raster::GreyRange;
use core_slicer::{AdaptiveSettings, WINDOW_LAYERS};
use core_volume::Tiling;
use printer_profiles::{STANDARD_PRINTER, SupportProfile};

use crate::fixes::FixArgs;
use crate::hollowing::HollowArgs;
use crate::modelling::ModelArgs;
use crate::numbers::{finite, not_negative, positive, share, within};
use crate::placing::PlacingArgs;
use crate::plate_edits::EditArgs;
use crate::profiles::{Chosen, Selection};
use crate::raster_report::parse_grey_range;
use crate::report::{parse_exposure_band, parse_rotation, parse_scale};
use crate::resin_set::ResinSet;
use crate::sliced_file::{CtbRevision, warn_if_carried};
use crate::supports::{MergePoints, merge_points};

mod orient_pick;
mod unexposed;

pub use orient_pick::OrientPick;
pub(crate) use unexposed::{given, warn_of_unexposed};

/// Which printer to check against and which resin to expose with.
#[derive(Debug, Clone, Default, clap::Args)]
#[command(next_help_heading = "Printer and resin")]
pub struct ProfileArgs {
    /// Printer profile as a TOML file. Wins over --printer.
    #[arg(short, long, value_name = "PATH")]
    pub profile: Option<PathBuf>,

    /// Printer from the catalogue, by id: --printer elegoo-mars-4-ultra.
    #[arg(long, value_name = "ID")]
    pub printer: Option<String>,

    /// Resin profile as a TOML file, holding the exposure and lift settings. Wins over --resin.
    #[arg(short, long, value_name = "PATH")]
    pub material: Option<PathBuf>,

    /// Resin from the catalogue, by id. Its numbers are retuned for the chosen printer.
    #[arg(long, value_name = "ID")]
    pub resin: Option<String>,

    #[command(flatten)]
    pub set: ResinSet,

    /// The printer on the network a project's plate is sent to, by the address its printer
    /// profile lists; with --project-out it is put on that plate (ADR 0499).
    #[arg(long, value_name = "ADDRESS")]
    pub send_to: Option<String>,

    /// Checks on the standard printer with the stock resin numbers where a project's
    /// plate names none, as a chat client's job does (ADR 0457); no file is written on it.
    #[arg(long, conflicts_with_all = ["profile", "printer", "material", "resin"])]
    pub standard_machine: bool,

    /// Set by a run that shapes the plate and exposes nothing: a printer or resin it lacks is
    /// stood in for, and nothing is held against the stand-in.
    #[arg(skip)]
    pub shapes_only: bool,
}

impl ProfileArgs {
    /// The printer and resin named, the resin as this run prints it at `layer_height_mm`.
    pub fn resolve(&self, layer_height_mm: Option<Scalar>) -> Result<Chosen> {
        let chosen = crate::profiles::resolve(&self.selection())?;
        self.printed(chosen, layer_height_mm)
    }

    /// `chosen` with its resin as this run prints it: at `layer_height_mm`, by the numbers typed.
    pub(crate) fn printed(
        &self,
        chosen: Chosen,
        layer_height_mm: Option<Scalar>,
    ) -> Result<Chosen> {
        let material = self.set.over(&chosen.material, layer_height_mm);
        if let Some(printer) = &chosen.printer {
            if !self.shapes_only {
                self.set.check_on(&material, printer)?;
            }
            if self.set.exposure.is_none() {
                warn_if_carried(&chosen.material, &material);
            }
        }
        Ok(Chosen {
            material,
            invented_exposure: chosen.invented_exposure
                && !self.standard_machine
                && !self.shapes_only,
            ..chosen
        })
    }

    /// The catalogue printer named, the standard one with `--standard-machine`.
    pub fn printer_id(&self) -> Option<&str> {
        (self.printer.as_deref()).or(self.standard_machine.then_some(STANDARD_PRINTER))
    }

    /// Refuses `--standard-machine` where a file is written: its exposure nobody measured.
    pub fn refuse_standard_machine(&self) -> Result<()> {
        if self.standard_machine {
            bail!("--standard-machine only checks: name the printer and the resin the file is for");
        }
        Ok(())
    }

    pub fn selection(&self) -> Selection<'_> {
        Selection {
            printer_id: self.printer_id(),
            printer_path: self.profile.as_deref(),
            resin_id: self.resin.as_deref(),
            resin_path: self.material.as_deref(),
        }
    }
}

/// What happens to a model on its way in: repair, placement and relief.
#[derive(Debug, Clone, clap::Args)]
#[command(next_help_heading = "Model")]
pub struct ImportArgs {
    /// Distance below which vertices are merged, millimetres.
    #[arg(long, value_name = "MM", default_value_t = DEFAULT_WELD_TOLERANCE, value_parser = not_negative)]
    pub weld_tolerance: Scalar,

    /// Skip the topology check, dropping faces laid over others, stitching seams and fixing the winding.
    #[arg(long)]
    pub no_validate: bool,

    /// Repair the model as the window's Repair does, by `repair` unless another method is
    /// named; it is kept as it came if that would leave more wrong.
    #[arg(long, value_name = "METHOD", num_args = 0..=1, require_equals = true,
          default_missing_value = "repair", conflicts_with = "no_validate")]
    pub repair: Option<RepairMethod>,

    /// How far a vertex may stand off an open edge for --repair to stitch it in, millimetres.
    #[arg(long, value_name = "MM", default_value_t = DEFAULT_SEAM_TOLERANCE, requires = "repair", value_parser = within(ranges::SEAM_MM))]
    pub seam_tolerance: Scalar,

    /// Smallest area a shell enclosing nothing keeps under --repair, square millimetres.
    #[arg(long, value_name = "MM2", default_value_t = DEFAULT_SMALLEST_SHELL_MM2,
          requires = "repair", value_parser = within(ranges::SMALLEST_SHELL_MM2))]
    pub smallest_shell: Scalar,

    /// Turn these faces the other way, numbered from 0 on the model as import leaves it.
    #[arg(
        long,
        value_name = "FACES",
        value_delimiter = ',',
        conflicts_with = "no_validate"
    )]
    pub flip_faces: Vec<usize>,

    /// Drop these faces, numbered as for --flip-faces.
    #[arg(
        long,
        value_name = "FACES",
        value_delimiter = ',',
        conflicts_with = "no_validate"
    )]
    pub drop_faces: Vec<usize>,

    /// Drop these shells, numbered from 1 as `inspect --shells` lists them.
    #[arg(
        long,
        value_name = "SHELLS",
        value_delimiter = ',',
        conflicts_with = "no_validate"
    )]
    pub drop_shells: Vec<usize>,

    /// Lay faces between two open edges, each as its two vertices: A-B:C-D. May repeat.
    #[arg(long, value_name = "A-B:C-D", conflicts_with = "no_validate")]
    pub bridge: Vec<crate::edits::BridgeEdges>,

    #[command(flatten)]
    pub transform: TransformArgs,

    /// Press the file's own texture into the model as relief, this many mm deep; negative sinks it.
    /// Needs a model carrying UVs and an image beside it, or --relief-image.
    #[arg(long, value_name = "MM", allow_hyphen_values = true, value_parser = within(ranges::RELIEF_MM))]
    pub relief: Option<Scalar>,

    /// Press this picture in instead, tiled over the model from three sides, so a model
    /// with no UVs takes a relief too.
    #[arg(long, value_name = "PATH", requires = "relief")]
    pub relief_image: Option<PathBuf>,

    /// How wide one tile of --relief-image is on the model, millimetres.
    #[arg(long, value_name = "MM", default_value_t = Tiling::default().tile_mm,
          requires = "relief_image", value_parser = within(ranges::RELIEF_TILE_MM))]
    pub relief_tile: Scalar,

    /// How far the tiles of --relief-image are turned, degrees.
    #[arg(
        long,
        value_name = "DEG",
        value_parser = finite,
        default_value_t = 0.0,
        allow_hyphen_values = true,
        requires = "relief_image"
    )]
    pub relief_angle: Scalar,

    /// Read the texture's black as high and its white as low.
    #[arg(long, requires = "relief")]
    pub relief_invert: bool,

    /// Read mid grey as the surface itself: white raises it and black sinks it, each by
    /// half of --relief, so the model keeps about its size.
    #[arg(long, requires = "relief")]
    pub relief_symmetric: bool,

    /// Blur the texture by this many of its pixels before pressing it.
    #[arg(long, value_name = "PX", default_value_t = 0.0, requires = "relief", value_parser = within(ranges::RELIEF_SMOOTH_PX))]
    pub relief_smooth: Scalar,

    /// Leave faces within this many degrees of facing the plate as they are.
    #[arg(long, value_name = "DEG", default_value_t = 0.0, requires = "relief", value_parser = within(ranges::RELIEF_HOLD_DEG))]
    pub relief_hold_bottom: Scalar,

    /// Leave faces within this many degrees of facing straight up as they are.
    #[arg(long, value_name = "DEG", default_value_t = 0.0, requires = "relief", value_parser = within(ranges::RELIEF_HOLD_DEG))]
    pub relief_hold_top: Scalar,

    /// How fine the lattice --relief and --hollow are cut on, 0 to 1. Not the layer height:
    /// the outside of the model never passes through the lattice.
    #[arg(long, value_name = "0..1", default_value_t = lattice_precision(), value_parser = share)]
    pub precision: Scalar,
}

/// Where the model stands on the plate.
#[derive(Debug, Clone, clap::Args)]
pub struct TransformArgs {
    /// Rotation in degrees around X, Y and Z, applied in that order.
    #[arg(long, value_name = "X,Y,Z", value_parser = parse_rotation, allow_hyphen_values = true)]
    pub rotate: Option<Vec3>,

    /// Uniform factor, or per-axis factors as X,Y,Z.
    #[arg(long, value_name = "S", value_parser = parse_scale, allow_hyphen_values = true)]
    pub scale: Option<Vec3>,

    /// Centre the model on the plate, inside its inset, and sit it on z = 0.
    #[arg(long)]
    pub center: bool,

    /// Stand the model this high off the plate once placed, mm, room for supports under it;
    /// an --orient on supports stands its poses at it too.
    #[arg(long, value_name = "MM", value_parser = within(ranges::LIFT_MM))]
    pub lift: Option<f32>,

    /// Turn the model the way it prints best, at its --scale and before anything else.
    #[arg(long)]
    pub orient: bool,

    /// What --orient searches for.
    #[arg(long, value_enum, default_value_t = Goal::FewestSupports, requires = "orient")]
    pub orient_goal: Goal,

    /// Hold --orient to the poses with the fewest contacts where the model shows, read off
    /// its shape.
    #[arg(long, requires = "orient")]
    pub clean_surface: bool,

    /// How far --orient may turn the model from the way its file stands it, degrees.
    #[arg(long, value_name = "DEG", requires = "orient", value_parser = within(ranges::TILT_DEG))]
    pub max_tilt: Option<Scalar>,

    /// Report the search's best N ways to stand the model, each with what it prints.
    #[arg(long, value_name = "N", requires = "orient",
          value_parser = clap::value_parser!(u16).range(1..=16))]
    pub orient_choices: Option<u16>,

    /// Stand the model the Nth way the search ranks, counted from one, not the first; `ID:N`
    /// gives object ID its own way, as `inspect` lists ids, beside an `N` for the rest.
    #[arg(long, value_name = "N|ID:N,...", requires = "orient", value_parser = orient_pick::parse)]
    pub orient_pick: Option<OrientPick>,

    /// Keep supports off the surface near this point, plate mm as the model stands turned by
    /// --orient-keep-clear-turn and centred on z = 0. Repeat for more.
    #[arg(long, value_name = "X,Y,Z", value_parser = crate::hollowing::point,
          allow_hyphen_values = true, requires = "orient")]
    pub orient_keep_clear: Vec<Vec3>,

    /// The turn, degrees around X, Y and Z, the --orient-keep-clear points were given in.
    #[arg(long, value_name = "X,Y,Z", value_parser = parse_rotation, allow_hyphen_values = true,
          requires = "orient_keep_clear")]
    pub orient_keep_clear_turn: Option<Vec3>,

    /// How far from a --orient-keep-clear point a support still touches it, mm.
    #[arg(
        long,
        value_name = "MM",
        default_value_t = 4.0,
        requires = "orient_keep_clear"
    , value_parser = positive)]
    pub orient_keep_clear_radius: Scalar,

    #[command(flatten)]
    pub placing: PlacingArgs,
}

impl TransformArgs {
    /// Whether a flag moves, turns or sizes the model, its copies aside.
    pub fn places(&self) -> bool {
        self.scale.is_some()
            || self.rotate.is_some()
            || self.center
            || self.orient
            || self.lift.is_some()
            || self.placing.mirror.is_some()
            || self.placing.move_by.is_some()
    }
}

/// Which repair `--repair` runs.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum RepairMethod {
    /// Collapse, stitch seams, drop specks, patch holes and turn the patches outward.
    Repair,
    /// Patch every hole and turn the patches outward.
    CloseHoles,
    /// Patch only the holes a single missing face leaves.
    CloseSmallHoles,
    /// Turn the faces wound the wrong way, and add nothing.
    Turn,
    /// Repair, then wrap every shell in one outer surface.
    Wrap,
    /// Repair, wrap and repair again.
    Deep,
}

impl From<RepairMethod> for core_volume::RepairMethod {
    fn from(method: RepairMethod) -> Self {
        match method {
            RepairMethod::Repair => Self::Mend(MendMethod::Repair),
            RepairMethod::CloseHoles => Self::Mend(MendMethod::CloseHoles),
            RepairMethod::CloseSmallHoles => Self::Mend(MendMethod::CloseSmallHoles),
            RepairMethod::Turn => Self::Mend(MendMethod::Turn),
            RepairMethod::Wrap => Self::Wrap,
            RepairMethod::Deep => Self::Deep,
        }
    }
}

/// What an orientation is searched for, as [`OrientPreset`] names it.
#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum Goal {
    /// The least resin in the supports.
    FewestSupports,
    /// The lightest pull on the film.
    LeastPeel,
    /// The shortest stack.
    ShortestPrint,
    /// Every goal at once, each giving up as even a share of its best as it can.
    Auto,
}

impl From<Goal> for OrientPreset {
    fn from(goal: Goal) -> Self {
        match goal {
            Goal::FewestSupports => OrientGoal::FewestSupports.into(),
            Goal::LeastPeel => OrientGoal::LeastPeel.into(),
            Goal::ShortestPrint => OrientGoal::ShortestPrint.into(),
            Goal::Auto => Self::Auto,
        }
    }
}

/// What the model stands on.
#[derive(Debug, Clone, clap::Args)]
#[command(next_help_heading = "Supports")]
pub struct SupportArgs {
    /// Stand supports under the model before slicing it, built to a profile of the
    /// catalogue: light, medium, heavy or one saved in the window; `auto` sizes each one by
    /// what it holds, as the window's Auto does.
    #[arg(long, value_name = "ID")]
    pub supports: Option<String>,

    /// Support profile as a TOML file. Wins over --supports.
    #[arg(long, value_name = "PATH")]
    pub support_profile: Option<PathBuf>,

    /// Hold up the cavity --hollow leaves as well as the outside.
    #[arg(long)]
    pub support_cavity: bool,

    /// Merge the supports whose contacts are nearest these points into one, as the window's
    /// Merge into one does: X,Y,Z;X,Y,Z, plate mm as `--json` lists them. Repeatable.
    #[arg(long = "merge-supports", value_name = "X,Y,Z;X,Y,Z", value_parser = merge_points, allow_hyphen_values = true)]
    pub merge_supports: Vec<MergePoints>,
    /// Stand a support under the surface nearest this point as well, plate mm as the model
    /// prints, lift included, as a click in the window's Edit mode does. Repeat for more.
    #[arg(long, value_name = "X,Y,Z", value_parser = crate::hollowing::point,
          allow_hyphen_values = true)]
    pub support_at: Vec<Vec3>,

    /// Stand only the supports --support-at places, none automatically.
    #[arg(long, requires = "support_at")]
    pub support_only_at: bool,

    /// Paint the faces within R mm (4) of this point as the side meant to be seen, as the
    /// window's Clean surface brush does: contacts there stand sparser and lightest. Plate mm
    /// as the model prints, lift included. Repeat for more strokes.
    #[arg(long, value_name = "X,Y,Z[:R]", value_parser = shown_at, allow_hyphen_values = true)]
    pub shown_at: Vec<ShownAt>,

    /// Bring a project's support groups up to their profiles as saved now, the numbers changed
    /// on its plate kept, as the window's Update to the saved profile does.
    #[arg(long)]
    pub update_profiles: bool,
}

/// `T` as its flags leave it when none is typed.
pub(crate) fn untyped<T: clap::Args + clap::FromArgMatches>() -> Result<T> {
    let command = T::augment_args(clap::Command::new("untyped").no_binary_name(true));
    let matches = command.try_get_matches_from(std::iter::empty::<&str>())?;
    Ok(T::from_arg_matches(&matches)?)
}

/// `X,Y,Z` or `X,Y,Z:R`, a point and the radius painted round it.
fn shown_at(text: &str) -> Result<ShownAt, String> {
    let (point, radius) = match text.split_once(':') {
        Some((point, radius)) => (point, Some(radius)),
        None => (text, None),
    };
    let at_mm = crate::hollowing::point(point)?;
    let radius_mm = match radius {
        Some(radius) => positive(radius)?,
        None => SHOWN_RADIUS_MM,
    };
    Ok(ShownAt { at_mm, radius_mm })
}

impl SupportArgs {
    /// Whether this run stands supports.
    pub fn asked(&self) -> bool {
        self.supports.is_some() || self.support_profile.is_some()
    }

    /// Whether a point on the model is given for the supports, which only a profile stands.
    pub fn points_given(&self) -> bool {
        !self.support_at.is_empty() || !self.shown_at.is_empty() || !self.merge_supports.is_empty()
    }

    /// What this run stands supports to, or `None` for a run that stands none.
    pub fn plan(&self) -> Result<Option<SupportPlan>> {
        let plan = if let Some(path) = &self.support_profile {
            let profile = SupportProfile::load(path)
                .with_context(|| format!("cannot load {}", path.display()))?;
            Some(SupportPlan::of(profile))
        } else {
            self.supports
                .as_deref()
                .map(crate::profiles::plan_of)
                .transpose()?
        };
        if plan.is_none() && !self.merge_supports.is_empty() {
            bail!("--merge-supports merges the supports --supports stands, and none is asked for");
        }
        if plan.is_none() && !self.shown_at.is_empty() {
            bail!(
                "--shown-at paints where supports stand, and neither --supports nor --support-profile was given"
            );
        }
        if plan.is_none() && !self.support_at.is_empty() {
            bail!(
                "--support-at stands supports, and neither --supports nor --support-profile was given"
            );
        }
        Ok(plan.map(|plan| SupportPlan {
            cavity: self.support_cavity,
            merges: self
                .merge_supports
                .iter()
                .map(|merge| merge.0.clone())
                .collect(),
            by_hand: ByHand {
                at_mm: self.support_at.clone(),
                only: self.support_only_at,
            },
            shown_at: self.shown_at.clone(),
            ..plan
        }))
    }
}

/// How the model is cut into layers, and how long each is exposed.
#[derive(Debug, Clone, clap::Args)]
#[command(next_help_heading = "Slicing")]
pub struct SliceArgs {
    /// Layer thickness in millimetres. Defaults to the material profile's own height.
    #[arg(short = 'l', long, value_name = "MM", value_parser = positive)]
    pub layer_height: Option<Scalar>,

    /// Exposure over a band of print height, repeatable: --exposure-at 0:10:4.5.
    /// The bottom block keeps the resin's own exposure whatever the bands say.
    #[arg(long = "exposure-at", value_name = "FROM:TO:SECONDS", value_parser = parse_exposure_band)]
    pub exposure_at: Vec<ExposureRange>,

    /// Slice thick where the surface is vertical and thin where it is shallow, against
    /// the cusp target of --cusp. --layer-height becomes the thickest layer allowed.
    #[arg(long)]
    pub adaptive: bool,

    /// Stair-step an adaptive stack may leave on the surface, millimetres.
    #[arg(long, value_name = "MM", default_value_t = AdaptiveSettings::default().cusp_mm, value_parser = positive)]
    pub cusp: Scalar,

    /// Thinnest layer an adaptive stack may use, millimetres. Every thickness is a whole
    /// number of it; defaults to half the layer height, which always is one.
    #[arg(long, value_name = "MM", value_parser = positive)]
    pub min_layer_height: Option<Scalar>,

    /// Sample this many planes inside each layer, so a feature thinner than a layer is
    /// not lost to which side of the middle it fell on. Costs its own slicing pass each.
    #[arg(long, value_name = "N", default_value = "1")]
    pub samples_per_layer: NonZeroU8,

    /// Layers sliced at once. Fewer holds less of the stack and rebuilds the face index
    /// more often, which trades memory for time.
    #[arg(long, value_name = "N", default_value_t = WINDOW_LAYERS)]
    pub slice_window: usize,

    /// Look for resin that cannot get out, on a model that was hollowed elsewhere. A run
    /// that hollows checks anyway.
    #[arg(long)]
    pub check_drainage: bool,
}

/// How each layer becomes a mask on the panel.
#[derive(Debug, Clone, clap::Args)]
#[command(next_help_heading = "Masks")]
pub struct RasterArgs {
    /// Shade each edge pixel by how much of it the model covers, whatever the resin says.
    #[arg(long, conflicts_with = "no_anti_alias")]
    pub anti_alias: bool,

    /// Expose each pixel fully or not at all, whatever the resin says.
    #[arg(long)]
    pub no_anti_alias: bool,

    /// Also dim the edge of a surface facing the plate by how little of the layer it fills,
    /// so a shallow slope fades between layers, whatever the resin says.
    #[arg(long, conflicts_with = "no_smooth_layer_steps")]
    pub smooth_layer_steps: bool,

    /// Leave the steps between layers as they are, whatever the resin says.
    #[arg(long)]
    pub no_smooth_layer_steps: bool,

    /// Round anti-aliased edges to this many greys, white included. Unset, the resin's.
    #[arg(long, value_name = "N")]
    pub grey_levels: Option<NonZeroU8>,

    /// The greys an edge is spread over, overriding the printer profile's: one dimmer than
    /// MIN is raised to it first. 0..255 keeps every grey as it is.
    #[arg(long, value_name = "MIN..MAX", value_parser = parse_grey_range)]
    pub grey_range: Option<GreyRange>,

    /// Fade every edge over a box this many pixels either side, before the range spreads it.
    /// Unset, the resin's.
    #[arg(long, value_name = "PX", value_parser = clap::value_parser!(u8).range(0..=8))]
    pub blur: Option<u8>,

    /// Take every island out of the written file: a piece cured over nothing, and nothing
    /// that stood on it.
    #[arg(long)]
    pub remove_islands: bool,

    /// With --remove-islands, take this many layers more of whatever is left hanging over
    /// a removed island, one layer of it a pass.
    #[arg(
        long,
        value_name = "N",
        default_value_t = 0,
        requires = "remove_islands"
    )]
    pub hanging_passes: u32,

    /// Layers rasterised at once. Peak memory is this many masks; defaults to the number
    /// of threads.
    #[arg(long, value_name = "N")]
    pub raster_window: Option<usize>,

    /// Which `.ctb` revision to write, when the output is one; the machine's own by default.
    #[arg(long, value_name = "N")]
    pub ctb_version: Option<CtbRevision>,
}

/// Everything one model's run is told, shared by `slice` and `batch`.
#[derive(Debug, Clone, clap::Args)]
pub struct JobArgs {
    #[command(flatten)]
    pub profile: ProfileArgs,

    #[command(flatten)]
    pub import: ImportArgs,

    #[command(flatten)]
    pub model: ModelArgs,

    #[command(flatten)]
    pub edits: EditArgs,

    #[command(flatten)]
    pub hollow: HollowArgs,

    #[command(flatten)]
    pub supports: SupportArgs,

    #[command(flatten)]
    pub slicing: SliceArgs,

    #[command(flatten)]
    pub raster: RasterArgs,

    #[command(flatten)]
    pub fixes: FixArgs,

    /// Shape only the objects of the plate with these ids, as `inspect` lists them; every
    /// object when left out.
    #[arg(long, value_name = "ID,...", value_delimiter = ',')]
    pub only: Vec<u64>,

    /// Read every finishing flag's points (`--drain-at` to `--merge-supports`) in the model's
    /// own frame, so a point stays on the model wherever an edit before it moves it.
    #[arg(long)]
    pub points_in_object: bool,

    /// Prepare each model as the engine's defaults would: repair it if it has defects, orient
    /// it, hollow, drain and hold up its cavity where a wall saves resin, and stand it on
    /// automatic supports. The same as `--recipe prepare`, writing to `out` without -o.
    #[arg(long, conflicts_with = "recipe")]
    pub prepare: bool,

    /// Prepare each model step by step by a recipe: the id of a built-in one (`prepare`), one
    /// of yours by file stem, or a recipe file. A flag given wins over what it sets in every
    /// step of its kind.
    #[arg(long, value_name = "ID|PATH")]
    pub recipe: Option<String>,

    /// Exit with code 3 when the model has defects or does not fit.
    #[arg(long)]
    pub strict: bool,
}

impl JobArgs {
    /// The same job for a run that shapes the plate and exposes nothing.
    pub fn shaping_only(&self) -> Self {
        let profile = ProfileArgs {
            shapes_only: true,
            ..self.profile.clone()
        };
        Self {
            profile,
            ..self.clone()
        }
    }

    /// The files the job itself is read from, which no output of its run may replace.
    pub fn files_read(&self) -> impl Iterator<Item = &PathBuf> {
        [
            &self.profile.profile,
            &self.profile.material,
            &self.import.relief_image,
            &self.supports.support_profile,
            &self.edits.edits,
        ]
        .into_iter()
        .flatten()
    }

    /// The recipe each model is prepared by, by id or path: `--recipe`, or `prepare` for
    /// `--prepare`.
    pub fn recipe_asked(&self) -> Option<&str> {
        self.recipe
            .as_deref()
            .or(self.prepare.then_some(crate::recipe::PREPARE))
    }
}
