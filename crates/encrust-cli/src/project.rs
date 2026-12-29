//! A `.encrust` project saved by the window, sliced a plate at a time, its objects shaped by the
//! flags (ADR 0458); its printer and resin by id (ADR 0261), its settings under the flags' (0380).

use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Context, Result, bail};
use core_document::{Document, apply};
use core_edit::{Edit, Room};
use core_engine::project::{
    Manifest, ModelMeshes, ObjectState, Project, english_title, follow_profiles, insert,
    link_groups, load,
};
use core_geometry::{Vec3, placed_aabb};
use core_supports::touching;
use std::time::Duration;

use crate::hollowing::HollowReport;
use crate::supports::SupportReport;
use core_engine::{Machine, Model, Opening, object_model, open_plate_of, plate_models};
use core_format::ExposurePlan;
use core_supports::Resurfaced;
use core_volume::Cancel;
use printer_profiles::{MaterialProfile, PrinterProfile, STANDARD_PRINTER};

use crate::args::{JobArgs, ProfileArgs};
use crate::exit::Stop;
use crate::meeting;
use crate::pipeline::{Watch, cutting_of, overrides_of, raster_window, warn_if_grey_ignored};
use crate::profiles::{Chosen, OnPrinter, catalogue, tuned_on};
use crate::report::FitCheck;
use crate::sliced_file::now_unix_s;
use crate::stage::{Part, Seed, Staged, bounds, print_off_the_plate};
use crate::steps::{Key, plate_key};

mod by_machine;

pub use by_machine::every_plate;

/// A project to stage from, with its key where a server keeps steps: the plate this server
/// wrote to `path` where the file is still as written, else the file as read.
pub(crate) fn opened(path: &Path, watch: &Watch) -> Result<(Project, Seed)> {
    let Some(steps) = &watch.steps else {
        return Ok((open_until(path, watch.stop)?, None));
    };
    if let Some((key, document)) = steps.written(path) {
        return Ok((document.into_project(), Some((Arc::clone(steps), key))));
    }
    let project = open_until(path, watch.stop)?;
    let seed = (steps.file_key(path).ok())
        .map(|file| (Arc::clone(steps), Key::of(&[b"project"]).with(file)));
    Ok((project, seed))
}

/// The models `plate` of `project` prints, each as a server made it before where `seed` names
/// the plate it keeps.
fn models_of(project: &Project, plate: u32, seed: &Seed) -> Vec<Model> {
    let Some((steps, _)) = seed else {
        return plate_models(project, plate);
    };
    let supports = &project.manifest.supports;
    (project
        .manifest
        .objects
        .iter()
        .zip(&project.models)
        .enumerate())
    .filter(|(_, (object, _))| object.printable_on(plate))
    .filter_map(|(index, (object, meshes))| {
        steps.model((object, meshes, supports), || object_model(project, index))
    })
    .collect()
}

/// Opens a project to stage its plates from, warning where a newer Encrust saved it.
pub fn open(path: &Path) -> Result<Project> {
    let project = crate::spent::timed("project:read", || load(path))
        .with_context(|| format!("cannot open the project {}", path.display()))?;
    if let Some(release) = project.manifest.newer_release() {
        eprintln!(
            "warning: {} was saved by Encrust {release}, which is newer: what this version does not know is left out",
            path.display()
        );
    }
    Ok(project)
}

/// The same for a run `stop` may end, which goes no further with what it read.
fn open_until(path: &Path, stop: &Stop) -> Result<Project> {
    let project = open(path)?;
    stop.check()?;
    Ok(project)
}

/// The plate each of `paths` was left on, laid on one in the order given, the first's settings
/// kept.
pub fn laid_together(paths: &[PathBuf], stop: &Stop) -> Result<Project> {
    let opened = paths
        .iter()
        .map(|path| open_to_lay(path, stop))
        .collect::<Result<Vec<_>>>()?;
    laid_of(opened)
}

/// The project at `path` to lay beside others, saying which of its plates it brings.
fn open_to_lay(path: &Path, stop: &Stop) -> Result<Project> {
    let project = open_until(path, stop)?;
    say_other_plates(
        path,
        &project.manifest,
        "laying",
        "--plate N or --all-plates on that project alone takes the others",
    );
    Ok(project)
}

/// `projects` laid as [`laid_together`] lays the files they were read from.
fn laid_of(projects: Vec<Project>) -> Result<Project> {
    let mut opened = projects.into_iter();
    let first = opened.next().context("no project to lay on the plate")?;
    let mut laid = Project {
        manifest: Manifest {
            plates: vec![first.manifest.plates[first.manifest.active_plate as usize].clone()],
            active_plate: 0,
            objects: Vec::new(),
            ..first.manifest.clone()
        },
        models: Vec::new(),
        preview: None,
    };
    insert(&mut laid, first, 0);
    for project in opened {
        insert(&mut laid, project, 0);
    }
    Ok(laid)
}

/// `laid`, one plate, spread over the printer `job` or the plate names.
pub(crate) fn spread(laid: Project, job: &JobArgs) -> Result<Project> {
    let printer = machine(&laid.manifest, 0, job)?.printer;
    let (low_mm, plate_mm) = crate::stage::usable_area(&printer);
    let spread = Edit::Arrange {
        room: Room::of(low_mm, plate_mm),
    };
    let mut document = Document::from_project(laid);
    apply(&mut document, &spread, Cancel::never()).context("arranging the projects")?;
    Ok(document.into_project())
}

/// The plates holding a model to print, by index and name, as the window slices them all.
pub fn printable_plates(manifest: &Manifest) -> Vec<(u32, &str)> {
    (0..manifest.plates.len() as u32)
        .filter(|&plate| {
            manifest
                .objects
                .iter()
                .any(|object| object.printable_on(plate))
        })
        .map(|plate| (plate, manifest.plates[plate as usize].name.as_str()))
        .collect()
}

/// The plate `--plate` names, counted from one as the window's plate bar shows them.
pub fn chosen_plate(manifest: &Manifest, number: u32) -> Result<u32> {
    let count = manifest.plates.len() as u32;
    if !(1..=count).contains(&number) {
        bail!("--plate {number} is not a plate of this project, which has {count}");
    }
    let plate = number - 1;
    if !printable_plates(manifest)
        .iter()
        .any(|(index, _)| *index == plate)
    {
        bail!("plate {number} holds nothing to print");
    }
    Ok(plate)
}

/// The plate the project was left on, said aloud when other plates hold models too.
fn saved_plate(path: &Path, manifest: &Manifest) -> u32 {
    say_other_plates(
        path,
        manifest,
        "slicing",
        "--plate N or --all-plates slices the others",
    );
    manifest.active_plate
}

/// Warns, when plates other than the one `manifest` was saved on hold models, that only that
/// one is `doing`, and how to reach the rest.
fn say_other_plates(path: &Path, manifest: &Manifest, doing: &str, others_by: &str) {
    let active = manifest.active_plate;
    let others = printable_plates(manifest)
        .iter()
        .filter(|(plate, _)| *plate != active)
        .count();
    if others > 0 {
        let name = manifest
            .plates
            .get(active as usize)
            .map_or("", |entry| entry.name.as_str());
        tracing::warn!(
            "{} has {others} more plate(s) with models; {doing} plate {} \"{name}\", the one it \
             was saved on. {others_by}",
            path.display(),
            active + 1
        );
    }
}

/// `plate` of `project`, counted from one, staged, with what stands off the plate said.
pub(crate) fn stage_checked(
    path: &Path,
    (project, seed): (&Project, &Seed),
    plate: Option<u32>,
    job: &JobArgs,
    watch: &Watch,
) -> Result<Staged> {
    let plate = plate
        .map(|number| chosen_plate(&project.manifest, number))
        .transpose()?;
    let mut staged =
        crate::spent::timed("stage:project", || stage(path, project, plate, (job, seed)))?;
    if watch.talk {
        print_off_the_plate(&staged.parts);
    }
    let owners: Vec<usize> = (0..staged.models.len()).collect();
    crate::spent::timed("stage:meeting", || {
        meeting::mark(&mut staged.parts, &staged.models, &owners, watch)
    })?;
    Ok(staged)
}

/// Stages `plate` of the project, or the plate it was left on.
pub(crate) fn stage(
    path: &Path,
    project: &Project,
    plate: Option<u32>,
    (job, seed): (&JobArgs, &Seed),
) -> Result<Staged> {
    let manifest = &project.manifest;
    let plate = plate.unwrap_or_else(|| saved_plate(path, manifest));
    // The project keeps no print settings: the resin's, under what the flags change (ADR 0380).
    let machine = printed(tuned(manifest, plate, job)?, job)?;
    let stand_in = stands_in(&machine, job);
    let built = open_plate_of(
        models_of(project, plate, seed),
        project,
        &machine,
        &Opening {
            plate,
            raster_window: raster_window(&job.raster),
            created_unix_s: now_unix_s(),
        },
    )
    .with_context(|| format!("cannot build the plate {} holds", path.display()))?;
    warn_if_grey_ignored(&job.raster, Some(&built.printer));
    let material = built.material;

    let on_plate: Vec<_> = (manifest.objects.iter().zip(&project.models))
        .filter(|(object, _)| object.printable_on(plate))
        .collect();
    let drainage = job.slicing.check_drainage
        || on_plate.iter().any(|(object, _)| {
            let hollow = &object.hollow;
            hollow.built.is_some() || !hollow.drains.is_empty() || !hollow.channels.is_empty()
        });
    let fingerprint =
        (seed.as_ref()).and_then(|_| plate_key(on_plate.iter().copied(), &manifest.supports));
    Ok(Staged {
        fingerprint,
        model_ids: on_plate.iter().map(|(object, _)| object.id).collect(),
        parts: on_plate
            .iter()
            .zip(&built.models)
            .map(|((object, meshes), model)| Part {
                id: Some(object.id),
                input: PathBuf::from(english_title(&object.name, &object.roles)),
                name: english_title(&object.name, &object.roles),
                import: None,
                oriented: None,
                hollow: saved_hollow(manifest, object, meshes),
                drains: None,
                supports: saved_supports(manifest, object, model),
                standing: (bounds(model).filter(|_| !stand_in))
                    .map(|bounds| FitCheck::of(&bounds, &built.printer)),
                meets: Vec::new(),
                prepared: None,
                recipe: None,
                joint: None,
                parts_cut: None,
                turned_to_fit_deg: None,
                resurfaced: Resurfaced::default(),
                supports_dropped: false,
                placed: Some(object.transform),
            })
            .collect(),
        models: built.models,
        cutting: cutting_of(job, &material, false),
        panel: overrides_of(&job.raster, &material),
        exposure: ExposurePlan::new(job.slicing.exposure_at.clone()),
        printer: (!stand_in).then_some(built.printer),
        material,
        remove_islands: built.remove_islands,
        hanging_passes: built.hanging_passes,
        drainage,
        saved: None,
        cautions: stand_in_cautions(manifest, plate, &job.profile)?,
    })
}

/// What the cavity `object` carries as saved says of it, as `--hollow` would have.
fn saved_hollow(
    manifest: &Manifest,
    object: &ObjectState,
    meshes: &ModelMeshes,
) -> Option<HollowReport> {
    let built = object.hollow.built.as_ref()?;
    let state = object.own_hollow.as_ref().unwrap_or(&manifest.hollow);
    let faces = (meshes.source.faces.len(), meshes.printed().faces.len());
    let lattice = (built.cavity_mm3, built.voxel_mm, built.coarsened);
    Some(HollowReport::of(
        (state, object.transform),
        faces,
        lattice,
        Duration::ZERO,
    ))
}

/// Where the supports `object` holds touch it, plate mm, and how many stand: points whose trees
/// a move or a mend dropped grow again on opening, so each counts as one.
pub(crate) fn saved_contacts(object: &ObjectState) -> (Vec<Vec3>, usize) {
    let held = &object.supports;
    let to_plate = object.transform.to_matrix();
    let contacts = touching(&held.points, &held.grown)
        .into_iter()
        .chain(held.frozen.iter().flat_map(|tree| tree.contacts()))
        .map(|contact| to_plate.transform_point3(contact))
        .collect();
    let growing = match held.grown.len() {
        0 => held.points.len(),
        grown => grown,
    };
    (contacts, held.frozen.len() + growing)
}

/// What the supports `object` stands on as saved say of them, as `--supports` would have.
fn saved_supports(
    manifest: &Manifest,
    object: &ObjectState,
    model: &core_engine::Model,
) -> Option<SupportReport> {
    let (contacts, standing) = saved_contacts(object);
    if contacts.is_empty() && model.supports.is_empty() {
        return None;
    }
    let lowest = placed_aabb(&model.mesh, model.transform).map_or(0.0, |bounds| bounds.mins.z);
    Some(SupportReport {
        lifted_mm: lowest.max(0.0),
        contacts,
        standing,
        unheld: Vec::new(),
        crowded: model.crowded_mm.clone(),
        trees: standing,
        faces: model.supports.iter().map(|mesh| mesh.faces.len()).sum(),
        made_for_resin: manifest.supports_on_other_resin(object).map(str::to_owned),
    })
}

/// The printer and resin the flags name, else those `plate` names, from the user's catalogue,
/// the resin as this run prints it on the printer.
pub(crate) fn machine(manifest: &Manifest, plate: u32, job: &JobArgs) -> Result<Machine> {
    let machine = tuned(manifest, plate, job)?;
    let resin = (job.profile.set).over(&machine.resin, job.slicing.layer_height);
    Ok(Machine { resin, ..machine })
}

/// `machine` as [`machine`] answers it, said where the exposure is not the resin's own and
/// refused where the printer holds what a flag sets.
fn printed(machine: Machine, job: &JobArgs) -> Result<Machine> {
    let chosen = Chosen {
        printer: Some(machine.printer.clone()),
        material: machine.resin,
        invented_exposure: false,
    };
    let chosen = (job.profile).printed(chosen, job.slicing.layer_height)?;
    Ok(Machine {
        resin: chosen.material,
        ..machine
    })
}

/// The printer and resin of `plate`, the resin with the printer's tuning laid over it, so that
/// what a flag sets after it stands: the engine finds nothing left to tune.
fn tuned(manifest: &Manifest, plate: u32, job: &JobArgs) -> Result<Machine> {
    let flags = &job.profile;
    let (printer_named, resin_named) = manifest.machine_of(plate);
    let number = plate + 1;
    let (printer, printer_id) = match (&flags.profile, flags.printer.as_deref()) {
        (Some(path), _) => {
            let printer = PrinterProfile::load(path)
                .with_context(|| format!("cannot load {}", path.display()))?;
            (printer, None)
        }
        (None, Some(id)) => {
            let why = format!("--printer {id} is not among your printers");
            (printer_of(id, &why)?, Some(id.to_owned()))
        }
        (None, None) if flags.shapes_only || flags.standard_machine => {
            match had(printer_named, number, printer_of) {
                Some(printer) => (printer, printer_named.map(str::to_owned)),
                None => {
                    let id = flags.standard_machine.then(|| STANDARD_PRINTER.to_owned());
                    (printer_of(STANDARD_PRINTER, "the standard printer")?, id)
                }
            }
        }
        (None, None) => {
            let id = printer_named.with_context(|| {
                format!("plate {number} of the project names no printer: pick one with --printer")
            })?;
            let why = format!(
                "the printer {id} of plate {number} is not among yours: pick one with --printer"
            );
            (printer_of(id, &why)?, Some(id.to_owned()))
        }
    };
    let resin = match (&flags.material, &flags.resin) {
        (Some(path), _) => MaterialProfile::load(path)
            .with_context(|| format!("cannot load {}", path.display()))?,
        (None, Some(id)) => resin_of(id, &format!("--resin {id} is not among your resins"))?,
        (None, None) if flags.shapes_only || flags.standard_machine => {
            had(resin_named, number, resin_of).unwrap_or_default()
        }
        (None, None) => {
            let id = resin_named.with_context(|| {
                format!("plate {number} of the project names no resin: pick one with --resin")
            })?;
            let why = format!(
                "the resin {id} of plate {number} is not among yours: pick one with --resin"
            );
            resin_of(id, &why)?
        }
    };
    let on = match (&flags.profile, printer_id.as_deref()) {
        (Some(path), _) => Some(OnPrinter::File(path, &printer)),
        (None, id) => id.map(OnPrinter::Id),
    };
    let resin = tuned_on(&resin, on.as_ref())?;
    Ok(Machine {
        printer,
        printer_id,
        resin,
    })
}

/// What `read` makes of the profile plate `number` names, `None` where it names none or, said
/// aloud, one the user has not: a run that shapes or checks the plate goes on without it.
fn had<T>(
    named: Option<&str>,
    number: u32,
    read: impl FnOnce(&str, &str) -> Result<T>,
) -> Option<T> {
    let id = named?;
    let why = format!("{id} of plate {number} is not among yours, so the run goes on without it");
    read(id, &why)
        .map_err(|error| tracing::warn!("{error}"))
        .ok()
}

/// Where `--standard-machine` checked `plate` on less than it names: a printer or a resin the
/// user has not, or no resin beside a printer.
fn stand_in_cautions(manifest: &Manifest, plate: u32, flags: &ProfileArgs) -> Result<Vec<String>> {
    if !flags.standard_machine {
        return Ok(Vec::new());
    }
    let catalogue = catalogue()?;
    let number = plate + 1;
    let (printer, resin) = manifest.machine_of(plate);
    let mut cautions = Vec::new();
    if let Some(id) = printer.filter(|id| catalogue.printer(id).is_err()) {
        cautions.push(format!(
            "the printer {id} of plate {number} is not among yours: checked on the standard printer"
        ));
    }
    match resin {
        Some(id) if catalogue.resin(id).is_err() => cautions.push(format!(
            "the resin {id} of plate {number} is not among yours: checked on stock resin numbers"
        )),
        None if printer.is_some() => cautions.push(format!(
            "plate {number} names no resin: checked on stock resin numbers"
        )),
        _ => {}
    }
    Ok(cautions)
}

/// Whether `machine` stands in for a printer nobody named, which holds nothing back.
pub(crate) fn stands_in(machine: &Machine, job: &JobArgs) -> bool {
    job.profile.shapes_only && machine.printer_id.is_none() && job.profile.profile.is_none()
}

fn printer_of(id: &str, why: &str) -> Result<PrinterProfile> {
    let catalogue = catalogue()?;
    let entry = catalogue.printer(id).with_context(|| {
        format!("{why}; run `encrust profiles list` to see the printers there are")
    })?;
    Ok(entry.profile.clone())
}

fn resin_of(id: &str, why: &str) -> Result<MaterialProfile> {
    let catalogue = catalogue()?;
    let entry = catalogue.resin(id).with_context(|| {
        format!("{why}; run `encrust profiles list` to see the resins there are")
    })?;
    Ok(entry.profile.clone())
}

/// `opened` with its islands taken out where `--remove-islands` asks, and its support groups
/// brought up to the profiles saved since where `--update-profiles` does, no kept step fitting.
pub(crate) fn updated(
    (mut project, seed): (Project, Seed),
    job: &JobArgs,
) -> Result<(Project, Seed)> {
    if job.raster.remove_islands {
        let slicing = &mut project.manifest.slicing;
        (slicing.remove_islands, slicing.hanging_passes) = (true, job.raster.hanging_passes);
    }
    if !job.supports.update_profiles {
        return Ok((project, seed));
    }
    let catalogue = catalogue()?;
    link_groups(&mut project.manifest, &catalogue);
    let followed = follow_profiles(&mut project.manifest, &catalogue)
        .context("cannot carry the plate's edits onto the saved profiles")?;
    if followed.is_empty() {
        return Ok((project, seed));
    }
    Ok((project, None))
}

/// The flags a project cannot take: a recipe, which prepares models as they come in, and
/// models combined from files.
pub fn refuse_for_projects(job: &JobArgs) -> Result<()> {
    job.hollow.check_flags()?;
    let refused = [
        ("--prepare", job.prepare),
        ("--recipe", job.recipe.is_some()),
        ("--combine", job.model.combine.is_some()),
    ];
    if let Some((flag, _)) = refused.iter().find(|(_, given)| *given) {
        bail!("{flag} does not apply to a project; prepare the models it holds by their flags");
    }
    Ok(())
}

/// Whether a flag given shapes the project's models, so its plate is edited by them first.
pub fn shaped_by_flags(job: &JobArgs, arrange: bool) -> bool {
    let import = &job.import;
    let transform = &import.transform;
    arrange
        || !job.only.is_empty()
        || job.model.wanted()
        || import.repair.is_some()
        || !crate::edits::mend_asked(import).is_empty()
        || import.relief.is_some()
        || transform.places()
        || transform.placing.copies_it()
        || job.hollow.wanted()
        || job.hollow.cutting()
        || job.supports.asked()
        || job.supports.support_cavity
        || job.fixes.asked()
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use core_engine::project::save;

    use super::*;

    #[derive(Parser)]
    struct Flags {
        #[command(flatten)]
        job: JobArgs,
    }

    #[test]
    fn the_hanging_passes_a_project_was_saved_with_are_kept() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.encrust");
        let mut project = load(&fixture).expect("the fixture is a project");
        project.manifest.slicing.remove_islands = true;
        project.manifest.slicing.hanging_passes = 2;
        let path = std::env::temp_dir().join("encrust-cli-hanging-passes.encrust");
        save(&path, &project).expect("the temp dir is writable");

        let fixtures = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
        let flags = Flags::parse_from([
            "encrust".into(),
            "--profile".into(),
            fixtures.join("project-panel.toml"),
            "--material".into(),
            fixtures.join("test-resin.toml"),
        ]);
        let project = open(&path).expect("the project was just saved");
        let staged = stage(&path, &project, None, (&flags.job, &None)).expect("it stages");
        assert!(staged.remove_islands);
        assert_eq!(staged.hanging_passes, 2, "as the window would slice it");
    }

    #[test]
    fn islands_asked_out_of_a_project_saved_with_them_are_taken_out() {
        let fixture = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.encrust");
        let project = load(&fixture).expect("the fixture is a project");
        assert!(!project.manifest.slicing.remove_islands, "saved with them");
        let flags = Flags::parse_from(["encrust", "--remove-islands", "--hanging-passes", "3"]);

        refuse_for_projects(&flags.job).expect("a project takes the flags");
        let (project, _) = updated((project, None), &flags.job).expect("it is brought up to date");
        let slicing = &project.manifest.slicing;
        assert_eq!((slicing.remove_islands, slicing.hanging_passes), (true, 3));
    }
}
