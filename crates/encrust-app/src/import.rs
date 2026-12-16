use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use core_document::landing_mm;
use core_geometry::{
    DEFAULT_WELD_TOLERANCE, Heightmap, Transform, Welded, diagnose, orient_outward,
    remove_duplicate_faces, weld,
};
use core_mesh_io::{Loaded, ModelFile, loader_for_extension};

use crate::arrange::make_room_for;
use crate::camera::OrbitCamera;
use crate::files::{self, Handed, Wanted};
use crate::i18n::tr;
use crate::job::{ImportJob, ImportOutcome, ImportStage};
use crate::panels::frame_view;
use crate::plate::BuildPlate;
use crate::recent::picture::Parts;
use crate::scene::{ImportSummary, Imported, Mapped, PlateKey, Scene};
use crate::status::Status;

/// The imports currently being read, one thread each.
///
/// Opening a model is seconds of work on a real part, so none of it happens on the thread
/// that draws; see `docs/decisions/0038`. Several files dropped at once open at once.
#[derive(Debug, Default)]
pub struct Imports {
    jobs: Vec<Landing>,
    /// The files on disk that reached the plate since the window last took them, for the
    /// recent list, each with what its picture is drawn from.
    opened: Vec<(PathBuf, Parts)>,
}

/// An import and the plate in front when it started, which it lands on whichever plate is in
/// front when it ends (#319).
#[derive(Debug)]
struct Landing {
    job: ImportJob,
    plate: PlateKey,
    build: BuildPlate,
}

impl Imports {
    /// Starts opening a mesh onto the plate in front, of `build`'s size. The one way a model
    /// reaches the plate.
    pub fn open(&mut self, file: Handed, (scene, build): (&Scene, &BuildPlate)) {
        let job = ImportJob::spawn(file, build.clone());
        self.land(job, scene, build);
    }

    /// Starts building a sliced file back into a model, its panel lying as `placement` says.
    pub fn open_sliced(
        &mut self,
        file: Handed,
        placement: crate::sliced::Placement,
        (scene, build): (&Scene, &BuildPlate),
    ) {
        self.land(ImportJob::spawn_sliced(file, placement), scene, build);
    }

    fn land(&mut self, job: ImportJob, scene: &Scene, build: &BuildPlate) {
        self.jobs.push(Landing {
            job,
            plate: scene.active_key(),
            build: build.clone(),
        });
    }

    /// The files that reached the plate since the last call.
    pub fn take_opened(&mut self) -> Vec<(PathBuf, Parts)> {
        std::mem::take(&mut self.opened)
    }

    pub fn is_busy(&self) -> bool {
        !self.jobs.is_empty()
    }

    /// Gives up every import under way: a sliced file's rebuild stops, a mesh's read is
    /// thrown away when it ends.
    pub fn cancel(&mut self, status: &mut Status) {
        if self.jobs.is_empty() {
            return;
        }
        self.jobs.clear();
        *status = Status::Info(tr!("import-cancelled"));
    }

    /// The share of the one import under way that is done; `None` for several, or for one
    /// that cannot count its work.
    pub fn fraction(&self) -> Option<f32> {
        match self.jobs.as_slice() {
            [landing] => landing.job.fraction(),
            _ => None,
        }
    }

    /// What the stage notice says while files are being read.
    pub fn label(&self) -> Option<String> {
        let first = &self.jobs.first()?.job;
        Some(match self.jobs.len() {
            1 => first.label(),
            rest => tr!("import-and-more", first = first.label(), count = rest - 1),
        })
    }

    /// Puts every finished import on free room of the plate it started on, or, that one gone,
    /// of the plate in front, of `plate`'s size; answers whether one still runs.
    pub fn poll(
        &mut self,
        scene: &mut Scene,
        plate: &BuildPlate,
        camera: &mut OrbitCamera,
        status: &mut Status,
    ) -> bool {
        let mut opened = Vec::new();
        self.jobs.retain_mut(|landing| match landing.job.poll() {
            None => true,
            Some(outcome) => {
                let job = &landing.job;
                let on = (landing.plate, landing.build.clone());
                opened.push((job.path().to_path_buf(), job.is_on_disk(), outcome, on));
                false
            }
        });

        for (path, on_disk, outcome, (key, build)) in opened {
            let (number, build) = match scene.plate_keyed(key) {
                Some(number) => (number, build),
                None => (scene.active_plate(), plate.clone()),
            };
            match outcome {
                ImportOutcome::Opened(imported) => {
                    if on_disk {
                        let parts = vec![(Arc::clone(&imported.mesh), imported.transform)];
                        self.opened.push((path.clone(), parts));
                    }
                    let id = scene.insert_on(number, *imported);
                    *status = match make_room_for(scene, (number, &build), &[id]) {
                        Ok(_) => {
                            Status::Info(tr!("status-opened", path = path.display().to_string()))
                        }
                        Err(refused) => refused,
                    };
                    if number == scene.active_plate() {
                        frame_view(scene, plate, camera);
                    }
                }
                ImportOutcome::Failed(message) => *status = Status::Error(message),
            }
        }

        self.is_busy()
    }
}

/// Asks for a model, a mesh or a sliced file, and starts opening it.
pub fn open_dialog(window: &mut crate::panels::Window) {
    if let Some(file) = files::pick(Wanted::Model) {
        crate::app::open_by_what_it_is(window, file);
    }
}

/// Loads a mesh, makes the repairs that change nothing it encloses, and stands it on the
/// middle of the plate, which landing moves clear of what is there.
///
/// The repair order matches the CLI's: weld first, because on an unwelded mesh every edge
/// looks like a boundary and neither the orientation fix nor the diagnostics mean
/// anything; then the faces laid over others, which would read as branching. `stage` is
/// called before each part of the work starts.
pub fn prepare(
    file: &Handed,
    plate: &BuildPlate,
    stage: &mut dyn FnMut(ImportStage),
) -> Result<Imported> {
    let path = file.path();
    // With its extension: one cube from an STL, an OBJ and a 3MF is otherwise one name thrice.
    let name = files::file_name(path);
    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .with_context(|| tr!("import-no-extension", name = name.clone()))?;

    let loader = loader_for_extension(extension)
        .with_context(|| tr!("import-cannot-load", name = name.clone()))?;

    stage(ImportStage::Reading);
    let loaded = match file {
        Handed::Path(path) => loader.load(path),
        Handed::Bytes { bytes, .. } => loader.read(ModelFile {
            path,
            source: &mut std::io::Cursor::new(&bytes[..]),
            beside: &|name| file.beside(name),
        }),
    }
    .with_context(|| tr!("import-cannot-load", name = name.clone()))?;

    stage(ImportStage::Repairing);
    // Repaired in place and moved out at the end, so a mesh of tens of megabytes is
    // never held twice.
    let mut welded = weld(&loaded.mesh, DEFAULT_WELD_TOLERANCE);
    let doubled = remove_duplicate_faces(&mut welded.mesh);
    // Kept only where there is a map to carry through the repair, which is the one thing
    // that renumbers and turns round the faces it is indexed by.
    let before = loaded.uvs.is_some().then(|| welded.mesh.faces.clone());
    let orientation = orient_outward(&mut welded.mesh);
    let mapped = before.and_then(|before| mapped(&loaded, &welded, &doubled, &before));
    let diagnostics = diagnose(&welded.mesh);
    let summary = ImportSummary::new(&welded, doubled.len(), orientation, diagnostics);
    let mesh = welded.mesh;

    let bounds = mesh
        .aabb()
        .with_context(|| tr!("import-no-vertices", name = name.clone()))?;
    let placement = landing_mm(&bounds, plate.plate_area());

    stage(ImportStage::Indexing);
    Ok(Imported {
        mapped,
        ..Imported::new(
            name,
            Arc::new(mesh),
            Transform::from_translation(placement),
            summary,
        )
    })
}

/// The file's textures, over the mesh as the repair left it: welding's dropped faces, then
/// the doubled ones, then the turned ones.
///
/// A file that carries coordinates but no image it can read is not mapped: there would be
/// nothing to press. One image it cannot read among several is refused whole rather than
/// silently renumbering the rest, which the map is indexed by.
fn mapped(
    loaded: &Loaded,
    welded: &Welded,
    doubled: &[u32],
    before: &[[u32; 3]],
) -> Option<Arc<Mapped>> {
    if loaded.textures.is_empty() {
        return None;
    }
    let heights: Vec<Heightmap> = loaded
        .textures
        .iter()
        .map(|texture| {
            texture
                .decode()
                .inspect_err(|error| tracing::warn!(%error, "the texture cannot be read"))
                .ok()
        })
        .collect::<Option<_>>()?;
    let flipped: Vec<u32> = before
        .iter()
        .zip(&welded.mesh.faces)
        .enumerate()
        .filter(|(_, (was, is))| was != is)
        .map(|(face, _)| face as u32)
        .collect();

    Some(Arc::new(Mapped {
        names: loaded
            .textures
            .iter()
            .map(|texture| texture.name.clone())
            .collect(),
        uvs: loaded
            .uvs
            .as_ref()?
            .without(&welded.dropped)
            .without(doubled)
            .flipping(&flipped),
        heights,
    }))
}

/// Puts an already placed object back in the middle of the plate, standing on z = 0.
pub fn recenter(scene: &mut Scene, plate: &BuildPlate, index: usize) -> Option<()> {
    let object = scene.objects_mut().get_mut(index)?;
    let bounds = object.world_bounds()?;
    object.transform.translation += landing_mm(&bounds, plate.plate_area());
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    fn fixture(name: &str) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    /// Prepares a file with the stages thrown away, which is what the tests care about.
    fn prepared(path: &Path) -> Result<Imported> {
        prepare(
            &Handed::Path(path.to_owned()),
            &BuildPlate::default(),
            &mut |_| {},
        )
    }

    #[test]
    fn a_file_without_an_extension_is_rejected() {
        let error = prepared(Path::new("model")).expect_err("a file with no extension");
        assert!(error.to_string().contains("extension"));
    }

    #[test]
    fn an_unsupported_extension_is_rejected() {
        assert!(prepared(&fixture("model.gcode")).is_err());
    }

    /// BUG-23: the stage notice has one line, and a reader's own error already carries the
    /// whole path, so what we add to it names the file alone.
    #[test]
    fn a_failure_names_the_file_and_not_the_path_it_was_opened_from() {
        let error = prepared(&fixture("model.gcode")).expect_err("no loader reads a program");
        let first = error.to_string();
        assert_eq!(first, "cannot load model.gcode");
        assert!(
            !first.contains(std::path::MAIN_SEPARATOR),
            "the path is the reader's to state, got {first}"
        );
    }

    #[test]
    fn a_prepared_model_carries_a_hierarchy_of_its_own_mesh() {
        let imported = prepared(&fixture("cube.stl")).expect("the fixture is a sound cube");
        assert!(!imported.mesh.is_empty());
        assert!(
            !imported.bvh.is_empty(),
            "a model is indexed before it lands"
        );
        assert!(
            imported.transform.translation.z.abs() < 1e-5,
            "an import stands on the plate, got {}",
            imported.transform.translation
        );
    }

    #[test]
    fn a_model_is_named_after_its_file_with_the_extension_on_it() {
        let imported = prepared(&fixture("cube.stl")).expect("a sound cube opens");
        assert_eq!(imported.name.source, "cube.stl");
    }

    #[test]
    fn a_model_handed_over_as_bytes_opens_as_it_does_from_disk() {
        let bytes = std::fs::read(fixture("cube.stl")).expect("the fixture is checked in");
        let handed = Handed::bytes("cube.stl", bytes.into());
        let imported =
            prepare(&handed, &BuildPlate::default(), &mut |_| {}).expect("a sound cube opens");
        let from_disk = prepared(&fixture("cube.stl")).expect("a sound cube opens");

        assert_eq!(imported.name.source, "cube.stl");
        assert_eq!(imported.mesh.faces.len(), from_disk.mesh.faces.len());
    }
}
