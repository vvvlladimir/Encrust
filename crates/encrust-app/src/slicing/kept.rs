//! The file last sliced to be sent of each plate, kept so that another printer is sent it
//! without a second slice while nothing it was written from has changed (ADR 0497, 0499).

use std::path::{Path, PathBuf};

use core_format::ExposureRange;
use printer_profiles::{EdgeSmoothing, MaterialProfile, PrinterProfile};

use super::Slicing;
use crate::job::SlicedFormat;
use crate::network::Destination;
use crate::preview::{stack_fingerprint, stack_fingerprint_of};
use crate::scene::{PlateKey, Scene, SceneObject};

/// What a sliced file is written from, the clock aside: equal inputs write the same file.
#[derive(Debug, Clone)]
pub struct SliceInputs {
    /// The plate as it stands and how it is cut; see [`stack_fingerprint`].
    stack: u64,
    /// The plate's models, held so the meshes `stack` names by address are not freed and
    /// their addresses given to new ones.
    #[expect(dead_code, reason = "held, never read")]
    pinned: Vec<SceneObject>,
    printer: Option<PrinterProfile>,
    material: MaterialProfile,
    edges: EdgeSmoothing,
    exposure: Vec<ExposureRange>,
    remove_islands: bool,
    hanging_passes: u32,
    format: SlicedFormat,
}

impl SliceInputs {
    /// What `slicing` would write `plate` of `scene` from now.
    pub fn of(slicing: &Slicing, scene: &Scene, plate: u32) -> Self {
        Self {
            stack: stack_fingerprint_of(scene, plate, slicing.cutting()),
            pinned: scene.printable(plate).cloned().collect(),
            printer: slicing.printer.clone(),
            material: slicing.material.clone(),
            edges: slicing.edges,
            exposure: slicing.exposure.clone(),
            remove_islands: slicing.remove_islands,
            hanging_passes: slicing.hanging_passes,
            format: slicing.format,
        }
    }

    /// Whether `slicing` would write the active plate of `scene` from these inputs.
    fn hold_for(&self, slicing: &Slicing, scene: &Scene) -> bool {
        self.format == slicing.format
            && self.edges == slicing.edges
            && self.remove_islands == slicing.remove_islands
            && self.hanging_passes == slicing.hanging_passes
            && self.exposure == slicing.exposure
            && self.material == slicing.material
            && self.printer == slicing.printer
            && self.stack == stack_fingerprint(scene, slicing.cutting())
    }
}

/// A file being written to be sent: what it is written from, the plate it is of, and the
/// printer it goes to, fixed when it was asked for.
pub struct ToSend {
    pub inputs: SliceInputs,
    pub plate: PlateKey,
    pub to: Destination,
}

/// A file written to be sent, and what it was written from. One the window wrote for itself
/// is deleted with it; one the user named stays theirs.
pub struct KeptSlice {
    path: PathBuf,
    inputs: SliceInputs,
    owned: bool,
}

impl Drop for KeptSlice {
    fn drop(&mut self) {
        if self.owned {
            crate::network::delete_temporary(&self.path);
        }
    }
}

impl Slicing {
    /// Keeps `path`, written from `inputs`, for the next printer `plate` is sent to, deleted in
    /// its turn when `owned`; the file kept before for that plate goes.
    pub fn keep(&mut self, plate: PlateKey, path: PathBuf, inputs: SliceInputs, owned: bool) {
        if let Some(old) = self.kept.get_mut(&plate)
            && old.path == path
        {
            old.owned = false;
        }
        let kept = KeptSlice {
            path,
            inputs,
            owned,
        };
        self.kept.insert(plate, kept);
    }

    /// The kept file of the active plate, while it would still be written into it.
    pub fn kept_for(&self, scene: &Scene) -> Option<&Path> {
        let active = scene.plates().get(scene.active_plate() as usize)?;
        let kept = self.kept.get(&active.key)?;
        kept.inputs
            .hold_for(self, scene)
            .then_some(kept.path.as_path())
    }

    /// Lets every kept file go, as the window closes.
    pub fn forget_every_kept(&mut self) {
        self.kept.clear();
    }

    /// Lets the kept file of `plate` go, before a new one is written to be sent in its place.
    pub fn forget_kept(&mut self, plate: PlateKey) {
        self.kept.remove(&plate);
    }
}
