//! A plate assembled from what the command line was given — one model, several, a plate
//! file or a project — before it is written or measured.

use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use core_document::StoodOnSupports;
use core_edit::ObjectId;
use core_engine::{Cutting, Drained, Model, Plate, SupportPlan};
use core_format::ExposurePlan;
use core_geometry::{Aabb, BoundingVolume, Mesh, Scalar, Transform, Vec2, placed_aabb};
use core_pipeline::{PanelOverrides, SlicedFormat};
use core_supports::Resurfaced;
use printer_profiles::{MaterialProfile, PrinterProfile};

use crate::args::{ImportArgs, JobArgs, untyped};
use crate::hollowing::{HollowArgs, HollowReport};
use crate::modelling::ModelArgs;
use crate::pipeline::{
    OrientSummary, Watch, cutting_of, import, overrides_of, warn_if_grey_ignored,
};
use crate::profiles::Chosen;
use crate::recipe::{self, Prepared, RecipeRun, Saved};
use crate::report::{FitCheck, ImportReport, describe_fit};
use crate::sliced_file::now_unix_s;
use crate::steps::Fingerprint;
use crate::supports::SupportReport;
use crate::{meeting, plate_file, project};

mod document;
mod joint;
mod laying;

pub(crate) use document::{Seed, Staging, said};
pub(crate) use finished::{
    Finished, hollow_report, merged, placed_plan, support_report, usable_area,
};
pub(crate) use joint::CutReports;
pub use joint::{JointReport, PartsCutReport};
pub(crate) use landing::room_of;
pub(crate) use laying::placed_by_edits;
pub(crate) use placed::{lift, pick_and_keep_clear, shipped_printer, summary_of};
mod finished;
mod given;
mod landing;
mod modelled;
mod on_project;
mod placed;
mod repaired;

use given::{Given, check_adaptive, given, refuse_idle_cavity};
pub use given::{describes_a_plate, describes_a_project, refuse_one_model_flags};

/// What is done to one model on its way onto the plate.
#[derive(Debug, Clone)]
pub struct Shaping {
    pub import: ImportArgs,
    pub hollow: HollowArgs,
    pub supports: Option<SupportPlan>,
    /// The catalogue id those supports were named by, `None` for a profile of a file.
    pub supports_id: Option<String>,
    /// Where the middle of the model's footprint goes, plate millimetres, standing on the
    /// plate; `None` leaves it where the file and the flags put it.
    pub position: Option<Vec2>,
    /// Which of its hollow and supports a plate file's key gave rather than a flag.
    pub keyed: Keyed,
    /// The objects of the plate `--only` names, empty for every one.
    pub only: Vec<ObjectId>,
    /// Whether the finishing flags' points are in the object's own frame, not the plate's.
    pub points_in_object: bool,
}

/// The plate file's keys that ask a step of a recipe to run, as their flags do.
#[derive(Debug, Clone, Copy, Default)]
pub struct Keyed {
    pub hollow: bool,
    pub supports: bool,
}

impl Shaping {
    /// What the flags ask of every model.
    pub fn of(job: &JobArgs) -> Result<Self> {
        Ok(Self {
            import: job.import.clone(),
            hollow: job.hollow.clone(),
            supports: job.supports.plan()?,
            supports_id: (job.supports.supports.clone())
                .filter(|_| job.supports.support_profile.is_none()),
            position: None,
            keyed: Keyed::default(),
            only: job.only.iter().copied().map(ObjectId).collect(),
            points_in_object: job.points_in_object,
        })
    }

    /// What `import` asks of a model taken on its own, hollowing and supporting nothing.
    pub fn of_import(import: ImportArgs) -> Result<Self> {
        Ok(Self {
            import,
            hollow: untyped()?,
            supports: None,
            supports_id: None,
            position: None,
            keyed: Keyed::default(),
            only: Vec::new(),
            points_in_object: false,
        })
    }
}

/// What `--drain-at auto` found and drilled, in plate millimetres where the model `stood` when
/// it searched: steps after, an arrange among them, may move it.
#[derive(Debug, Clone)]
pub struct Searched {
    pub drained: Drained,
    pub stood: Transform,
}

/// One model's way onto the plate, and what each stage found on it.
pub struct Part {
    /// The object it is on the plate, as `--only` names it.
    pub id: Option<ObjectId>,
    /// The file it came from, or its name in the project it was saved in.
    pub input: PathBuf,
    /// What it is called: its object's name, with the steps that made it of its model.
    pub name: String,
    /// Absent for a model out of a project, which was repaired when it was imported.
    pub import: Option<ImportReport>,
    pub oriented: Option<OrientSummary>,
    pub hollow: Option<HollowReport>,
    pub drains: Option<Searched>,
    pub supports: Option<SupportReport>,
    /// How the model with its supports and raft sits on the plate where it was put down.
    pub standing: Option<FitCheck>,
    /// The inputs of the other parts it, or its supports, meet (ADR 0392).
    pub meets: Vec<PathBuf>,
    /// What `--prepare` decided for it.
    pub prepared: Option<Prepared>,
    /// What each step of the recipe it was prepared by decided.
    pub recipe: Option<RecipeRun>,
    /// What became of the joint of the cut it came from.
    pub joint: Option<JointReport>,
    /// What became of the cut into parts it came from.
    pub parts_cut: Option<PartsCutReport>,
    /// The degrees about Z it was turned by to fit the plate, asked by nobody.
    pub turned_to_fit_deg: Option<Scalar>,
    /// What the repairs and mends of this run did to its supports.
    pub resurfaced: Resurfaced,
    /// Whether an edit of this run took off the supports it stood on, and none stand since.
    pub supports_dropped: bool,
    /// Where it stands on the plate: what carries its own frame onto the plate's.
    pub placed: Option<Transform>,
}

impl Part {
    /// Nothing found on this model would stop it printing correctly.
    pub fn is_clean(&self) -> bool {
        self.import.as_ref().is_none_or(ImportReport::is_clean)
            && self.hollow.as_ref().is_none_or(HollowReport::is_clean)
            && self.standing.as_ref().is_none_or(|check| check.fit.fits())
            && self.meets.is_empty()
            && !self.left_unjoined()
    }

    /// Whether a joint asked of the cut it came from was put in nowhere.
    pub fn left_unjoined(&self) -> bool {
        self.joint.as_ref().is_some_and(JointReport::is_missing)
            || self
                .parts_cut
                .as_ref()
                .is_some_and(PartsCutReport::is_missing)
    }

    /// How the model sits on the plate: where it was put down, or else as imported.
    pub fn fit(&self) -> Option<&FitCheck> {
        let imported = self.import.as_ref().and_then(|import| import.fit.as_ref());
        self.standing.as_ref().or(imported)
    }
}

/// Everything a run needs but the output: the models standing where they print, the
/// machine and resin, and how the stack is cut and drawn.
pub struct Staged {
    pub parts: Vec<Part>,
    pub models: Vec<Model>,
    /// The object each of `models` is, or the one it is a plug for; empty where not known.
    pub model_ids: Vec<ObjectId>,
    pub printer: Option<PrinterProfile>,
    pub material: MaterialProfile,
    pub cutting: Cutting,
    pub panel: PanelOverrides,
    pub exposure: ExposurePlan,
    pub remove_islands: bool,
    /// Layers more taken of what is left hanging over a removed island.
    pub hanging_passes: u32,
    /// Whether the stack is watched for resin with no way out.
    pub drainage: bool,
    /// The plate as a recipe's last save step wrote it.
    pub saved: Option<Saved>,
    /// Where the standard machine stood in for what the plate names or leaves out.
    pub cautions: Vec<String>,
    /// The key of the plate's models where a server keeps steps, which its check is kept by.
    pub(crate) fingerprint: Option<Fingerprint>,
}

impl Staged {
    /// The run's input for a file of `format` (default: the printer's), or `None` with no printer.
    /// The models move into the plate so the caller can free them before the write.
    pub fn take_plate(
        &mut self,
        format: Option<SlicedFormat>,
        raster_window: usize,
    ) -> Option<Plate> {
        let printer = self.printer.clone()?;
        let format = format
            .unwrap_or_else(|| printer.output.into())
            .at_revision_of(printer.output);
        Some(Plate {
            models: std::mem::take(&mut self.models),
            material: self.material.clone(),
            panel: self.panel,
            cutting: self.cutting,
            exposure: self.exposure.clone(),
            remove_islands: self.remove_islands,
            hanging_passes: self.hanging_passes,
            format,
            raster_window,
            created_unix_s: now_unix_s(),
            printer,
        })
    }
}

/// Stages whatever `inputs` name. `arrange` spreads several models over the plate; `plate`
/// picks one of a project's, counted from one.
pub fn stage(
    inputs: &[PathBuf],
    arrange: bool,
    plate: Option<u32>,
    job: &JobArgs,
    watch: &Watch,
) -> Result<Staged> {
    let given = crate::spent::timed("stage:given", || given(inputs))?;
    if plate.is_some() && !matches!(given, Given::Project(_)) {
        bail!("--plate picks a plate of a project (.encrust)");
    }
    match given {
        Given::Models(paths) => {
            if job.supports.update_profiles {
                bail!("--update-profiles brings a project's support groups up; models have none");
            }
            let chosen = job.profile.resolve(job.slicing.layer_height)?;
            models(paths, arrange, job, &chosen, watch)
        }
        Given::PlateFile(path) => {
            job.edits.refuse_for_plate_file()?;
            plate_file::stage(path, arrange, job, watch)
        }
        Given::Project(path) => {
            project::refuse_for_projects(job)?;
            let mut told = on_project::Told::default();
            let mut opened = project::updated(project::opened(path, watch)?, job)?;
            let mut stood = StoodOnSupports::of(&opened.0.manifest.objects);
            let plate_index = match plate {
                Some(number) => project::chosen_plate(&opened.0.manifest, number)?,
                None => opened.0.manifest.active_plate,
            };
            if project::shaped_by_flags(job, arrange) {
                (opened, told) =
                    on_project::shaped(path, opened, plate_index, (job, arrange), watch)?;
                if job.supports.asked() {
                    // A piece that needs none was asked for its supports, not robbed of them.
                    stood = StoodOnSupports::of(&opened.0.manifest.objects);
                }
            }
            let opened = on_project::named_on_plate(opened, plate_index, job)?;
            let (project, seed) = job.edits.applied(opened, &mut told.cuts, watch)?;
            let mut staged = project::stage_checked(path, (&project, &seed), plate, job, watch)?;
            told.give(&mut staged.parts);
            say_dropped(
                &mut staged.parts,
                &stood.dropped_in(&project.manifest.objects),
            );
            Ok(staged)
        }
        Given::Projects(paths) => {
            project::refuse_for_projects(job)?;
            let mut shaping = job.clone();
            if job.profile.shapes_only {
                // render and export pick what --only names themselves, once the plate is laid.
                shaping.only.clear();
            }
            if project::shaped_by_flags(&shaping, false) {
                bail!(
                    "several projects take no flag that shapes models; write them to one with \
                     --project-out first, then give the flags on that project"
                );
            }
            let laid = project::laid_together(paths, watch.stop)?;
            // Named first: a printer given alone brings the resin the plate is spread and cut on.
            let (mut laid, seed) = on_project::named_on_plate((laid, None), 0, job)?;
            if arrange {
                laid = project::spread(laid, job)?;
            }
            let laid = project::updated((laid, seed), job)?;
            let mut cuts = CutReports::default();
            let (project, seed) = job.edits.applied(laid, &mut cuts, watch)?;
            let mut staged =
                project::stage_checked(&paths[0], (&project, &seed), None, job, watch)?;
            cuts.give(&mut staged.parts);
            Ok(staged)
        }
    }
}

/// Marks each of `parts` among `dropped`, and says it stands on no supports any more.
fn say_dropped(parts: &mut [Part], dropped: &[ObjectId]) {
    for part in parts {
        part.supports_dropped = part.id.is_some_and(|id| dropped.contains(&id));
        if part.supports_dropped {
            tracing::warn!(
                "{} stands on no supports now: the edit that changed its shape took them off; \
                 --supports stands them again",
                part.name
            );
        }
    }
}

/// Names each model of a saved plate that does not stand inside the build volume.
pub(crate) fn print_off_the_plate(parts: &[Part]) {
    let off = parts.iter().filter_map(|part| {
        let check = part.standing.as_ref().filter(|check| !check.fit.fits())?;
        Some((part, check))
    });
    for (part, check) in off {
        println!(
            "{}\n  fits           {}\n",
            part.input.display(),
            describe_fit(check)
        );
    }
}

/// Every model in `paths`, shaped as the flags ask.
pub fn models(
    paths: &[PathBuf],
    arrange: bool,
    job: &JobArgs,
    chosen: &Chosen,
    watch: &Watch,
) -> Result<Staged> {
    let shaping = Shaping::of(job)?;
    refuse_idle_cavity(job, &shaping)?;
    if paths.len() > 1 {
        refuse_one_model_flags(&shaping, job.model.combine.is_some())?;
        let one_spot = job.model.label.is_some() || job.model.part_off.is_some();
        if one_spot && job.model.combine.is_none() {
            bail!("--label-at and --part-off point at one model; --combine makes the models one");
        }
    }
    let entries: Vec<_> = paths
        .iter()
        .map(|path| (path.clone(), shaping.clone()))
        .collect();
    plate_of(&entries, arrange, job, chosen, watch)
}

/// Imports, places, hollows and supports every entry, or takes each through the recipe
/// asked for, and stages the plate they make.
pub fn plate_of(
    entries: &[(PathBuf, Shaping)],
    arrange: bool,
    job: &JobArgs,
    chosen: &Chosen,
    watch: &Watch,
) -> Result<Staged> {
    chosen.measured()?;
    let printer = chosen.printer.as_ref();
    check_adaptive(job, printer)?;
    let asked = recipe::Asked::of(job)?;
    if asked.is_some() && job.edits.edits.is_some() {
        bail!("--edits takes the flags' plate, and a recipe prepares its own");
    }
    let (staging, found) = laying::shaped(entries, (job, chosen), watch, asked.is_some())?;
    check_pieces(&staging, entries, (&job.model, arrange), asked.is_some())?;
    refuse_past_any_stack(&staging, job, chosen.material.layer_height_mm)?;
    watch.stop.check()?;

    let drift_mm = chosen.material.compensation.fit_drift_mm();
    let held = (printer, drift_mm);
    let (laid, saved) = match &asked {
        Some(asked) => {
            let ctx = recipe::Ctx { job, chosen, watch };
            laid_by_recipe(asked, (staging, found), (entries, arrange), &ctx)?
        }
        None => {
            let edits = (entries, &job.edits);
            (
                laying::laid(staging, found, edits, (held, arrange), watch)?,
                None,
            )
        }
    };
    let machine = (job, chosen);
    let mut staged =
        crate::spent::timed("stage:machine", || staged_of(laid, entries, machine, watch))?;
    staged.saved = saved;
    Ok(staged)
}

/// Refuses, before anything is hollowed, a model no stack holds whichever way it is stood; one
/// `--edits` still shapes is left to the cut.
fn refuse_past_any_stack(staging: &Staging, job: &JobArgs, layer_height_mm: f32) -> Result<()> {
    if job.profile.shapes_only || job.edits.edits.is_some() {
        return Ok(());
    }
    for id in staging.ids() {
        let Some(bounds) = staging.mesh(id).and_then(|mesh| mesh.aabb()) else {
            continue;
        };
        let least_mm = (bounds.maxs - bounds.mins).min_element();
        core_slicer::check_stack(layer_height_mm, least_mm)
            .context("cannot work out the layers")?;
    }
    Ok(())
}

/// The plate `laid` staged on the machine, its parts marked where they meet, drained where a
/// part is hollow or cut through.
fn staged_of(
    laid: Laid,
    entries: &[(PathBuf, Shaping)],
    machine: (&JobArgs, &Chosen),
    watch: &Watch,
) -> Result<Staged> {
    let Laid {
        mut parts,
        models,
        owners,
        fingerprint,
        ..
    } = laid;
    meeting::mark(&mut parts, &models, &owners, watch)?;
    let model_ids = (owners.iter())
        .filter_map(|&part| parts.get(part).and_then(|part| part.id))
        .collect();
    let (job, chosen) = machine;
    if watch.talk {
        warn_if_grey_ignored(&job.raster, chosen.printer.as_ref());
    }
    let drainage = job.slicing.check_drainage
        || parts.iter().any(|part| part.hollow.is_some())
        || entries
            .iter()
            .any(|(_, shaping)| shaping.hollow.wanted() || shaping.hollow.cutting());
    Ok(Staged {
        model_ids,
        fingerprint,
        ..staged((parts, models), drainage, machine, watch.talk)
    })
}

/// Every entry's object taken through the recipe `asked`, the plate arranged where asked, and
/// what the recipe said of each part.
fn laid_by_recipe(
    asked: &recipe::Asked,
    (staging, found): (Staging, Vec<Found>),
    (entries, arrange): (&[(PathBuf, Shaping)], bool),
    ctx: &recipe::Ctx,
) -> Result<(Laid, Option<Saved>)> {
    let printer = ctx.chosen.printer.as_ref();
    for (_, shaping) in entries {
        placed::refuse_unknown_picks(&staging, &shaping.import.transform)?;
    }
    let left = recipe::lay(asked, (staging, found), entries, ctx)?;
    let mut staging = left.staging;
    placed::copied(&mut staging, entries, printer, ctx.watch)?;
    if arrange {
        laying::arranged(&mut staging, entries, printer, ctx.watch)?;
    }
    let reported = (left.found, left.finished);
    let out = ctx.job.edits.project_out.as_deref();
    let mut laid = staging.laid(reported, (entries, out), printer, ctx.watch)?;
    let mut said = left.said;
    for (part, &entry) in laid.parts.iter_mut().zip(&laid.part_entries) {
        if let Some((prepared, run)) = said.get_mut(entry).and_then(Option::take) {
            part.prepared = prepared;
            part.recipe = Some(run);
        }
    }
    Ok((laid, left.saved))
}

/// `models` staged to be cut for `parts` on the machine a run asks, at its resin's layer height,
/// watched for trapped resin where `drainage` says.
pub(crate) fn staged(
    (parts, models): (Vec<Part>, Vec<Model>),
    drainage: bool,
    (job, chosen): (&JobArgs, &Chosen),
    talk: bool,
) -> Staged {
    Staged {
        parts,
        models,
        model_ids: Vec::new(),
        printer: chosen.printer.clone(),
        material: chosen.material.clone(),
        cutting: cutting_of(job, &chosen.material, talk),
        panel: overrides_of(&job.raster, &chosen.material),
        exposure: ExposurePlan::new(job.slicing.exposure_at.clone()),
        remove_islands: job.raster.remove_islands,
        hanging_passes: job.raster.hanging_passes,
        drainage,
        saved: None,
        cautions: Vec::new(),
        fingerprint: None,
    }
}

/// What importing one model reported, and how it was turned.
pub(crate) type Found = (ImportReport, Option<OrientSummary>);

/// Each entry's model imported, with what its import reported, all it asks after the import
/// left to edits.
fn imported(
    entries: &[(PathBuf, Shaping)],
    chosen: &Chosen,
    watch: &Watch,
) -> Result<(Vec<Mesh>, Vec<Found>)> {
    let mut meshes = Vec::with_capacity(entries.len());
    let mut found = Vec::with_capacity(entries.len());
    for (path, shaping) in entries {
        let asked = asked_of(&shaping.import);
        let (mesh, import) = import(path, &asked, chosen, watch)?;
        meshes.push(mesh);
        found.push((import, None));
        watch.stop.check()?;
    }
    Ok((meshes, found))
}

/// What import itself is asked of a model, all after it left to edits.
fn asked_of(import: &ImportArgs) -> ImportArgs {
    let mut asked = import.clone();
    repaired::left_to_edits(&mut asked);
    placed::left_to_edits(&mut asked.transform);
    asked
}

/// The box `model` and its supports stand in, plate millimetres.
pub(crate) fn bounds(model: &Model) -> Option<Aabb> {
    let supports = model.support_meshes().filter_map(|mesh| mesh.aabb());
    placed_aabb(&model.mesh, model.transform)
        .into_iter()
        .chain(supports)
        .reduce(|one, other| one.merged(&other))
}

/// Every model of a plate put down, and which part each model, plug or piece is of.
pub(crate) struct Laid {
    parts: Vec<Part>,
    models: Vec<Model>,
    /// The part each of `models` belongs to, by its index in `parts`.
    owners: Vec<usize>,
    /// The entry of the command line each of `parts` came from.
    part_entries: Vec<usize>,
    /// The key of the plate's models where a server keeps steps.
    fingerprint: Option<Fingerprint>,
}

/// How a model put down in `stands_in` sits on `printer`'s plate, said when supports changed
/// what stands there or it does not fit.
pub(crate) fn standing_of(
    stands_in: Option<Aabb>,
    printer: Option<&PrinterProfile>,
    supported: bool,
    talk: bool,
) -> Option<FitCheck> {
    let check = FitCheck::of(&stands_in?, printer?);
    if talk && (supported || !check.fit.fits()) {
        println!("On the plate\n  fits           {}\n", describe_fit(&check));
    }
    Some(check)
}

/// Refuses what the run cannot take: one model's pieces for a recipe, a cut's halves on one
/// spot, or an `--only` naming no object of the plate.
fn check_pieces(
    staging: &Staging,
    entries: &[(PathBuf, Shaping)],
    (model, arrange): (&ModelArgs, bool),
    prepared: bool,
) -> Result<()> {
    if model.plane_cut().is_some() && !model.cut_upright && !arrange {
        bail!(
            "--cut and --cut-plane lay the halves down where they would stand on each other; add --arrange or --cut-upright"
        );
    }
    let unknown = staging.unknown_only();
    if !unknown.is_empty() {
        let ids: Vec<String> = unknown.iter().map(|id| id.0.to_string()).collect();
        bail!(
            "--only {} names no object of the plate; `encrust inspect` lists them",
            ids.join(",")
        );
    }
    for (entry, (path, _)) in entries.iter().enumerate() {
        let pieces = staging.targets(entry).len();
        if pieces > 1 && prepared {
            bail!(
                "{} comes out of --cut or --split in {pieces} pieces, and a recipe takes a model as one; shape them by flags, or save the plate with --project-out and prepare that",
                path.display()
            );
        }
    }
    Ok(())
}

/// Whether anything done to this model past import has a report of its own to print.
fn shapes_anything(shaping: &Shaping) -> bool {
    shaping.hollow.wanted() || shaping.hollow.cutting() || shaping.supports.is_some()
}
