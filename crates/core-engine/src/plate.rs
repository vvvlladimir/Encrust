use std::sync::Arc;

use core_format::ExposurePlan;
use core_geometry::{Mesh, Transform, Vec3};
use core_pipeline::{PanelOverrides, SlicedFormat};
use core_supports::ModelSupports;
use printer_profiles::{MaterialProfile, PrinterProfile};

use crate::cut::Cutting;

/// One model on the plate, as it will be printed: geometry, and where it stands.
///
/// What produced that geometry — the wall of a cavity, the profile of a support — stays
/// with whoever placed it. A run cuts the result (ADR 0129).
#[derive(Debug, Clone)]
pub struct Model {
    /// The model as it is sliced: its shell when it is hollowed, otherwise the mesh it
    /// was imported as, in the model's own space.
    pub mesh: Arc<Mesh>,
    /// Where the model stands on the plate.
    pub transform: Transform,
    /// Drain holes and channels as `core_volume::drill` lays them, in the model's own space:
    /// taken out of the model and its raft exactly, or by the winding rule where the
    /// engine cannot read it (ADR 0322, 0441).
    pub cuts: Option<Arc<Mesh>>,
    /// `mesh` with `cuts` already taken out exactly, where a front end has it to hand;
    /// `bake` takes them out itself otherwise.
    pub drilled: Option<Arc<Mesh>>,
    /// The support trees standing under it, already in plate coordinates.
    pub supports: Vec<Arc<Mesh>>,
    /// The raft they stand on, in plate coordinates: what of the supports its cuts reach.
    pub raft: Option<Arc<Mesh>>,
    /// The contacts of its supports nearer the model than their clearance, plate mm, for whoever
    /// reports the plate (ADR 0528).
    pub crowded_mm: Vec<Vec3>,
    /// What its supports come to, for whoever reports the plate.
    pub support_count: SupportCount,
}

/// How many support trees stand under a model, and how many tips they carry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SupportCount {
    pub trees: usize,
    pub tips: usize,
}

impl SupportCount {
    /// The count of `supports` as they stand, none before they are built.
    pub fn of(supports: &ModelSupports) -> Self {
        Self {
            trees: supports.trees().len(),
            tips: supports.standing(),
        }
    }
}

impl Model {
    /// A model with nothing cut out of it and nothing standing under it.
    pub fn placed(mesh: Arc<Mesh>, transform: Transform) -> Self {
        Self {
            mesh,
            transform,
            cuts: None,
            drilled: None,
            supports: Vec::new(),
            raft: None,
            crowded_mm: Vec::new(),
            support_count: SupportCount::default(),
        }
    }

    /// Every mesh of its supports: the trees, then the raft.
    pub fn support_meshes(&self) -> impl Iterator<Item = &Arc<Mesh>> {
        self.supports.iter().chain(&self.raft)
    }
}

/// Everything one run needs: what is on the plate, the machine, the resin, and how the
/// stack is cut and drawn.
#[derive(Debug, Clone)]
pub struct Plate {
    pub models: Vec<Model>,
    pub printer: PrinterProfile,
    pub material: MaterialProfile,
    /// What the masks are drawn with, over what the printer profile states.
    pub panel: PanelOverrides,
    pub cutting: Cutting,
    /// Exposure bands over the resin's own; empty means the resin's throughout.
    pub exposure: ExposurePlan,
    /// Whether every island is taken out of the written file.
    pub remove_islands: bool,
    /// How many layers more of what stood on an island taken out go too, one a pass,
    /// when islands are taken out at all (ADR 0228).
    pub hanging_passes: u32,
    /// Which container is written. The output name has the last word on it (ADR 0047),
    /// so whoever holds the name resolves it before the run starts.
    pub format: SlicedFormat,
    /// Layers rasterised at once. Peak memory is this many masks (ADR 0010).
    pub raster_window: usize,
    /// When the file is made, seconds since the Unix epoch, read off the caller's clock.
    pub created_unix_s: u64,
}
