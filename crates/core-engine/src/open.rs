use std::path::Path;
use std::sync::Arc;

use core_format::ExposurePlan;
use core_geometry::{Bvh, Mesh};
use core_pipeline::{PanelOverrides, SlicedFormat};
use core_slicer::{ONE_SAMPLE, WINDOW_LAYERS};
use core_supports::{ModelSupports, SupportTree};
use core_volume::{Cancel, Drilled, ModelHollow, ModelRead};
use printer_profiles::{Catalogue, MaterialProfile, PrinterProfile, Raft, SupportProfile};

use crate::project::{
    Manifest, ModelMeshes, ObjectState, Project, hollow_of, supports_of, supports_without_drilled,
};
use crate::{Cutting, EngineError, Model, Plate};

/// What opening a project into a plate needs that the file does not say.
#[derive(Debug, Clone, Copy)]
pub struct Opening {
    /// Which of the project's plates is opened.
    pub plate: u32,
    /// Layers rasterised at once.
    pub raster_window: usize,
    /// When the file is made, seconds since the Unix epoch.
    pub created_unix_s: u64,
}

/// The printer and resin a project is opened for, which the file names but does not
/// carry (ADR 0261).
#[derive(Debug, Clone)]
pub struct Machine {
    pub printer: PrinterProfile,
    /// The catalogue id the printer is known by, which the resin's tuning is keyed on.
    pub printer_id: Option<String>,
    pub resin: MaterialProfile,
}

impl Machine {
    /// The printer and resin `manifest` names for `plate`, as `catalogue` has them.
    pub fn named(
        manifest: &Manifest,
        plate: u32,
        catalogue: &Catalogue,
    ) -> Result<Self, EngineError> {
        let (printer_id, resin_id) = manifest.machine_of(plate);
        let printer_id = printer_id.ok_or(EngineError::NoPrinter)?;
        let resin_id = resin_id.ok_or(EngineError::NoResin)?;
        Ok(Self {
            printer: catalogue.printer(printer_id)?.profile.clone(),
            printer_id: Some(printer_id.to_owned()),
            resin: catalogue.resin(resin_id)?.profile.clone(),
        })
    }

    /// The printer and resin handed over as the TOML they are kept as, which is how a
    /// caller with no catalogue of the user's names them.
    pub fn from_toml(printer: &str, resin: &str) -> Result<Self, EngineError> {
        Ok(Self {
            printer: PrinterProfile::from_toml_str(printer, Path::new("printer.toml"))?,
            printer_id: None,
            resin: MaterialProfile::from_toml_str(resin, Path::new("resin.toml"))?,
        })
    }
}

/// One plate of `project` as a run takes it on `machine`: the geometry the file holds,
/// meshed and cut but never decided again (ADR 0191), printed as the profiles say (ADR 0380).
pub fn open_plate(
    project: &Project,
    machine: &Machine,
    opening: &Opening,
) -> Result<Plate, EngineError> {
    let models = plate_models(project, opening.plate);
    open_plate_of(models, project, machine, opening)
}

/// As [`open_plate`], with the plate's `models` made already, in plate order.
pub fn open_plate_of(
    models: Vec<Model>,
    project: &Project,
    machine: &Machine,
    opening: &Opening,
) -> Result<Plate, EngineError> {
    let manifest = &project.manifest;
    let material = match machine.printer_id.as_deref() {
        Some(id) => machine.resin.starting_point(id),
        None => machine.resin.clone(),
    };

    let slicing = &manifest.slicing;
    Ok(Plate {
        models,
        printer: machine.printer.clone(),
        panel: PanelOverrides::of(material.edges, &material),
        cutting: Cutting {
            layer_height_mm: material.layer_height_mm,
            adaptive: None,
            samples: ONE_SAMPLE,
            compensation: material.compensation,
            slice_window: WINDOW_LAYERS,
        },
        material,
        exposure: ExposurePlan::default(),
        remove_islands: slicing.remove_islands,
        hanging_passes: slicing.hanging_passes,
        format: SlicedFormat::from(slicing.format).at_revision_of(machine.printer.output),
        raster_window: opening.raster_window,
        created_unix_s: opening.created_unix_s,
    })
}

/// The models printed on `plate` of `project`, standing where the file has them, for a caller
/// that picks its own machine.
pub fn plate_models(project: &Project, plate: u32) -> Vec<Model> {
    let manifest = &project.manifest;
    let table = support_table(manifest);
    (manifest.objects.iter())
        .zip(&project.models)
        .filter(|(object, _)| object.printable_on(plate))
        .map(|(object, meshes)| model(object, meshes, &table, manifest.supports.raft))
        .collect()
}

/// Object `index` of `project` as a run cuts it, its supports under it.
pub fn object_model(project: &Project, index: usize) -> Option<Model> {
    let manifest = &project.manifest;
    let (object, meshes) = (manifest.objects.get(index)?, project.models.get(index)?);
    Some(model(
        object,
        meshes,
        &support_table(manifest),
        manifest.supports.raft,
    ))
}

/// The profile of every support group, the first of which everything falls back to.
fn support_table(manifest: &Manifest) -> Vec<SupportProfile> {
    let table: Vec<SupportProfile> = manifest
        .supports
        .groups
        .iter()
        .map(|group| group.profile.clone())
        .collect();
    if table.is_empty() {
        vec![SupportProfile::default()]
    } else {
        table
    }
}

/// The object's cuts taken out of what it prints from exactly, as the window takes them
/// out, or `None` without cuts or where that fails and the winding rule takes them out.
fn drilled_of(hollow: &ModelHollow, meshes: &ModelMeshes) -> Option<Arc<Mesh>> {
    if let Some(saved) = hollow.drilled(meshes.printed()) {
        return Some(Arc::clone(&saved.mesh));
    }
    let cuts = hollow.cut_bodies()?;
    let read = ModelRead::new(Arc::clone(&meshes.source));
    let cavity = hollow.cavity_faces();
    let drilled = Drilled::of_read(&read, meshes.printed(), cavity, cuts, Cancel::never()).ok()?;
    Some(drilled.mesh)
}

/// One object as it prints: the shell the file holds, the bodies its holes cut, and the
/// trees it keeps, meshed to the profile of their group.
fn model(
    object: &ObjectState,
    meshes: &ModelMeshes,
    table: &[SupportProfile],
    plate_raft: Option<Raft>,
) -> Model {
    let (hollow, drilled, supports) = stood(object, meshes, table, plate_raft);
    Model {
        mesh: Arc::clone(meshes.printed()),
        transform: object.transform,
        cuts: hollow.cut_bodies().cloned(),
        drilled,
        supports: supports.meshes().unwrap_or_default().to_vec(),
        raft: supports.raft().cloned(),
        crowded_mm: supports.crowded().to_vec(),
    }
}

/// The object's cavity, what prints of it with its holes cut, and the trees standing under it.
fn stood(
    object: &ObjectState,
    meshes: &ModelMeshes,
    table: &[SupportProfile],
    plate_raft: Option<Raft>,
) -> (ModelHollow, Option<Arc<Mesh>>, ModelSupports) {
    let hollow = hollow_of(&object.hollow, meshes);
    let drilled = drilled_of(&hollow, meshes);
    // Against what prints, as the window stood them, so a cavity's supports are swept
    // against the cavity and a drilled hole's against its bore (ADR 0322, 0332).
    let surface = drilled.as_ref().unwrap_or(meshes.printed());
    let bvh = Bvh::build(surface);
    let supports = supports_of(
        &object.supports,
        hollow.drains(),
        &meshes.source,
        surface,
        &bvh,
        object.transform,
        &object.support_table(table, plate_raft),
    );
    (hollow, drilled, supports)
}

/// How many trees stand under an object as a run cuts it, and how many tips they carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SupportCount {
    pub trees: usize,
    pub standing: usize,
}

/// The trees under `object` of `manifest` as [`object_model`] stands them: read from the file,
/// or grown where opening grows them again from their points (ADR 0443).
pub fn support_count(
    manifest: &Manifest,
    object: &ObjectState,
    meshes: &ModelMeshes,
) -> SupportCount {
    let held = &object.supports;
    let (_, taken) = supports_without_drilled(held, &object.hollow.drains);
    if taken == 0 && (!held.grown.is_empty() || held.points.is_empty()) {
        let trees = held.grown.iter().chain(&held.frozen);
        return SupportCount {
            trees: held.grown.len() + held.frozen.len(),
            standing: trees.map(SupportTree::tip_count).sum(),
        };
    }
    let table = support_table(manifest);
    let (.., supports) = stood(object, meshes, &table, manifest.supports.raft);
    SupportCount {
        trees: supports.trees().len(),
        standing: supports.standing(),
    }
}
