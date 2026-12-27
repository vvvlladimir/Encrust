//! The `.encrust` project file: the plate as it stands, written to be opened as it was. Only cheap
//! pure functions are redone in `restore`; see `docs/formats/encrust-project.md`, ADR 0191.

mod blob;
mod cavity;
mod cut_state;
mod defaults;
mod drilled;
mod header;
mod ids;
mod link;
mod made_on;
mod merge;
mod piece;
mod plates;
mod plugs_laid;
mod precision;
mod restore;

pub use cavity::{BuiltCavity, Cavity, inner_faces};
pub use cut_state::{CutState, LineSettings, PARTS_BRUSH_MM};
pub use defaults::{FIRST_GROUP, FIRST_PLATE};
pub use drilled::{SavedDrilled, saved_drilled};
pub use header::{MIN_READER, VERSION, newer_at};
pub use ids::{ObjectId, assign as assign_ids};
pub use link::{Link, follow_profiles, is_built_to, link_groups, link_of, own_carried, renamed};
pub use made_on::{SupportsMadeOn, other_resin, supports_key};
pub use merge::{insert, join_groups, regroup};
pub use piece::{PieceRole, english_title};
pub use plates::PlateEntry;
pub use plugs_laid::PlugsLaid;
pub use precision::PartsPrecision;
pub use restore::{hollow_of, supports_of, supports_without_drilled};

use std::io::{Read, Seek, Write};
use std::path::Path;
use std::sync::Arc;

use core_geometry::{Mesh, MeshDiagnostics, Orientation, Region, Scalar, Transform, Vec3};
use core_pipeline::NewFile;
use core_supports::{ProjectSettings, SupportPoint, SupportTree};
use core_volume::{
    Blocker, Cancel, Channel, DrainHole, HoleShape, HollowMode, InfillSettings, PLUG_GAP_MM,
};
use printer_profiles::{AutoProfile, OutputFormat, Raft, SupportProfile};
use serde::{Deserialize, Serialize};

/// What a project file is called, and what an open or save dialog filters on.
pub const EXTENSION: &str = "encrust";

const MANIFEST: &str = "project.json";
pub(crate) const PREVIEW: &str = "preview.png";

/// The axis a copy is flipped on, or a cut plane stands on, in the model's own frame:
/// for a model standing as it was imported, the plate's axis of the same name.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axis {
    X,
    Y,
    Z,
}

impl Axis {
    /// Every axis, in the order a picker lists them.
    pub const ALL: [Self; 3] = [Self::X, Self::Y, Self::Z];

    /// The axis's name as the window shows it.
    pub fn label(self) -> &'static str {
        match self {
            Self::X => "X",
            Self::Y => "Y",
            Self::Z => "Z",
        }
    }

    /// The next axis round (Y after X, Z after Y, X after Z), then the one after it.
    pub fn others(self) -> [Self; 2] {
        match self {
            Self::X => [Self::Y, Self::Z],
            Self::Y => [Self::Z, Self::X],
            Self::Z => [Self::X, Self::Y],
        }
    }

    /// The axis's unit direction.
    pub fn unit(self) -> Vec3 {
        match self {
            Self::X => Vec3::X,
            Self::Y => Vec3::Y,
            Self::Z => Vec3::Z,
        }
    }
}

/// Which halves of a cut stay on the plate.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Keep {
    #[default]
    Both,
    Below,
    Above,
}

impl Keep {
    /// Every choice, in the order a picker lists them.
    pub const ALL: [Self; 3] = [Self::Both, Self::Below, Self::Above];

    /// The choice as the window shows it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Both => "Both",
            Self::Below => "Lower",
            Self::Above => "Upper",
        }
    }
}

/// The grid of copies the Array button lays out.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Array {
    pub columns: u32,
    pub rows: u32,
}

impl Default for Array {
    fn default() -> Self {
        Self {
            columns: 2,
            rows: 2,
        }
    }
}

/// Why a `.encrust` file could not be opened.
#[derive(Debug, thiserror::Error)]
pub enum ProjectError {
    #[error("cannot read the project file")]
    Io(#[from] std::io::Error),
    // The caller names the file it was asked for, so a second name here only says it twice.
    #[error(transparent)]
    Write(std::io::Error),
    #[error("this is not an Encrust project: {0}")]
    NotAProject(String),
    #[error(
        "this project is of format {found}, older than any this build reads: open the models it was built from and build the plate again"
    )]
    TooOld { found: u32 },
    #[error(
        "this project was saved by Encrust {}, which is newer than this one: update Encrust to open it",
        written_by.as_deref().unwrap_or("of a later format")
    )]
    TooNew { written_by: Option<String> },
    #[error(
        "{} was saved by Encrust {written_by}, which is newer than this one: save under another name, so that nothing it holds is lost",
        path.display()
    )]
    NewerOnDisk {
        path: std::path::PathBuf,
        written_by: String,
    },
    #[error("the project's manifest is damaged: {0}")]
    BadManifest(#[from] serde_json::Error),
    #[error("the model {name} in the project is missing or damaged")]
    BadMesh { name: String },
    #[error("stopped before the project was written")]
    Cancelled,
}

/// What the plate reduces to, for telling a saved one from an edited one.
///
/// Read on demand rather than every frame: it captures the plate, which clones every
/// painted patch. Asked when the window is being closed, and nowhere else.
pub fn digest(manifest: &Manifest) -> u64 {
    use std::hash::{Hash, Hasher};
    // The drilled models are a cache: one landing after a save edits nothing.
    let mut manifest = manifest.clone();
    for object in &mut manifest.objects {
        object.hollow.drilled = None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    serde_json::to_vec(&manifest)
        .unwrap_or_default()
        .hash(&mut hasher);
    hasher.finish()
}

/// A project as the window holds it: the manifest, and the geometry of each object in
/// the same order as [`Manifest::objects`].
#[derive(Debug, Clone)]
pub struct Project {
    pub manifest: Manifest,
    pub models: Vec<ModelMeshes>,
    /// The plate as a PNG, for whatever lists the file before opening it.
    pub preview: Option<Vec<u8>>,
}

/// The geometry one object carries: the mesh it was imported as, and the shell hollowing
/// built from it, which is what prints.
#[derive(Debug, Clone)]
pub struct ModelMeshes {
    pub source: Arc<Mesh>,
    /// The hollowed shell as it stands, or `None` for a model that is still solid.
    pub shell: Option<Arc<Mesh>>,
    /// What prints with its cuts taken out, as `ObjectHollowState::drilled` says it was cut;
    /// a cache, so `None` wherever it was not kept.
    pub drilled: Option<Arc<Mesh>>,
}

impl ModelMeshes {
    /// What this object prints as: its shell when it has one, the mesh it came in as
    /// otherwise.
    pub fn printed(&self) -> &Arc<Mesh> {
        self.shell.as_ref().unwrap_or(&self.source)
    }
}

/// Everything a project holds but its meshes, as `project.json` stores it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Manifest {
    /// The format the file was read in, [`VERSION`] for a plate made here. Never written:
    /// a file always gets this build's header.
    #[serde(skip)]
    pub version: u32,
    /// The release that wrote the file it was read from, where that file says.
    #[serde(skip)]
    pub written_by: Option<String>,
    /// What the active plate is cut with, taken up only together with its printer.
    pub slicing: SlicingState,
    pub supports: SupportState,
    pub hollow: HollowState,
    pub drain: DrainState,
    pub cut: CutState,
    pub array: Array,
    /// Each plate, with the printer and resin it prints on, in the order the plate bar
    /// shows them (ADR 0498).
    pub plates: Vec<PlateEntry>,
    pub active_plate: u32,
    pub objects: Vec<ObjectState>,
    /// The id the next object made takes, so one deleted is never given again; absent in an
    /// older file, and read as one past the highest present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_id: Option<ObjectId>,
}

/// What the plate's slices do beyond the print settings, which are taken from the printer
/// and resin each time a project opens (ADR 0380).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SlicingState {
    pub remove_islands: bool,
    /// Layers more of what stood on an island taken out that go too; absent, and so
    /// none, before ADR 0228.
    #[serde(default)]
    pub hanging_passes: u32,
    pub format: OutputFormat,
}

/// The support tool as it was left: its groups and what the next support is drawn with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportState {
    /// One entry per group, group 0 first; see `docs/decisions/0094`.
    pub groups: Vec<Group>,
    pub active: u16,
    pub fill: ProjectSettings,
    pub brush_radius_mm: Scalar,
    pub flood_angle_deg: Scalar,
    /// How far apart a line of supports drawn with shift stands; a file without it reads
    /// the default (ADR 0330).
    #[serde(default = "inline_spacing")]
    pub inline_spacing_mm: Scalar,
    #[serde(default)]
    pub fill_profiles: FillProfiles,
    /// The raft every model without one of its own stands on (ADR 0253). A file without
    /// it reads as the raft of the first group's profile, which is what it used to be.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub raft: Option<Raft>,
    /// The automatic profile supports are sized by; `None`, and a file without it, never
    /// had one chosen (ADR 0334).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sizing: Option<AutoSizing>,
}

/// The automatic profile a run sizes supports by, numbers as edited, and whether a run uses
/// it or builds to the group in hand (ADR 0325, 0334).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoSizing {
    pub on: bool,
    pub profile: AutoProfile,
}

/// Which saved support profile a fill builds its rim and its inside to, by id; `None`, and
/// a file without it, builds to the group in hand (ADR 0331).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FillProfiles {
    #[serde(default)]
    pub rim: Option<String>,
    #[serde(default)]
    pub inside: Option<String>,
}

/// A named set of support settings that supports are drawn with.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub name: String,
    pub profile: SupportProfile,
    /// The saved profile it is built to; a file without it links by name (ADR 0468).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub link: Option<Link>,
}

/// What the next hollowing is done with. A hollowed model carries its own [`Cavity`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HollowState {
    pub thickness_mm: Scalar,
    pub mode: HollowMode,
    pub precision: Scalar,
    pub infill_on: bool,
    pub infill: InfillSettings,
    /// Whether a shell opens through the floor it stands on; a file without it reads a
    /// closed one (ADR 0313).
    #[serde(default)]
    pub open_floor: bool,
    /// The wall stays solid wherever the model is thinner than this, millimetres; off in a
    /// file from before ADR 0404.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub solid_under_mm: Option<Scalar>,
}

/// What the next drain hole is drilled to. The holes standing carry their own sizes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DrainState {
    pub diameter_mm: Scalar,
    pub depth_mm: Scalar,
    pub taper: Scalar,
    /// The next hole's outline and its turn in degrees, and how much narrower than its hole
    /// a plug is drawn, millimetres a side. A file without them reads a round hole and the
    /// default gap (ADR 0313).
    #[serde(default)]
    pub shape: HoleShape,
    #[serde(default)]
    pub turn_deg: Scalar,
    #[serde(default = "plug_gap")]
    pub plug_gap_mm: Scalar,
    /// Whether each hole gets a plug beside its model; a file without it reads them on.
    #[serde(default = "plugs_on")]
    pub plugs: bool,
}

/// What a model keeps of the Drain tool's settings as its own: its plugs' gap, millimetres a
/// side. A file's own hole sizes are the window's now, and read past (ADR 0397).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OwnDrain {
    #[serde(default = "plug_gap")]
    pub plug_gap_mm: Scalar,
}

impl DrainState {
    /// A round hole, with the default plug gap.
    pub fn round(diameter_mm: Scalar, depth_mm: Scalar, taper: Scalar) -> Self {
        Self {
            diameter_mm,
            depth_mm,
            taper,
            shape: HoleShape::Round,
            turn_deg: 0.0,
            plug_gap_mm: PLUG_GAP_MM,
            plugs: true,
        }
    }
}

fn inline_spacing() -> Scalar {
    core_supports::INLINE_SPACING_MM
}

fn plug_gap() -> Scalar {
    PLUG_GAP_MM
}

fn plugs_on() -> bool {
    true
}

/// One model on a plate: where it stands, and what was done to it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ObjectState {
    /// A file written before ids reads as [`ObjectId::UNSET`] until [`read_from`] gives one.
    #[serde(default)]
    pub id: ObjectId,
    /// The name of the model it was read from, without the steps in `roles`.
    pub name: String,
    /// What edits made it of that model, in order (ADR 0483). A file without them reads as
    /// a model with none, its steps in `name`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub roles: Vec<PieceRole>,
    pub plate: u32,
    pub transform: Transform,
    pub visible: bool,
    pub summary: Summary,
    pub supports: ObjectSupportState,
    pub hollow: ObjectHollowState,
    /// The Hollow and Drain settings this model keeps instead of the plate's, where it has
    /// its own (ADR 0227). A file without them reads as a model with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_hollow: Option<HollowState>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_drain: Option<OwnDrain>,
    /// The support profiles this model is built to instead of its groups', where it has
    /// its own (ADR 0246). A file without them reads as a model with none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_supports: Vec<OwnSupportState>,
    /// The raft this model stands on instead of the plate's, where it has its own
    /// (ADR 0253). A file without it reads as a model with none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_raft: Option<Raft>,
    /// Which model of the file, by its place among them, this one is a plug for (ADR 0313).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plug_of: Option<u32>,
    /// What its plugs were cut for; a file without it has them all cut again (ADR 0490).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub plugs_laid: Option<PlugsLaid>,
    /// The faces the Relief brush painted, the only ones a texture is pressed into while
    /// any are (ADR 0318). A file without it reads as a model with none.
    #[serde(default, skip_serializing_if = "Region::is_empty")]
    pub relief_painted: Region,
    /// The faces painted as what shows, which a clean surface keeps supports off instead of
    /// what it reads off the shape (ADR 0410). A file without it reads as a model with none.
    #[serde(default, skip_serializing_if = "Region::is_empty")]
    pub shown_painted: Region,
    /// How high over its raft the model was asked to stand, mm: what an orient onto supports
    /// lifts it by in place of the profile's (ADR 0507). A file without it asks none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lift_mm: Option<Scalar>,
}

impl ObjectState {
    /// Whether slicing `plate` takes this model: it stands there and is not hidden.
    pub fn printable_on(&self, plate: u32) -> bool {
        self.plate == plate && self.visible
    }

    /// The plate's `table` of group profiles as this model is built to it: its own
    /// profile in place of a group's wherever it keeps one, and under them the raft that
    /// is its own, or `plate_raft`, or failing both the first group's.
    pub fn support_table(
        &self,
        table: &[SupportProfile],
        plate_raft: Option<Raft>,
    ) -> Vec<SupportProfile> {
        let own = self
            .own_supports
            .iter()
            .map(|own| (own.group, &own.profile));
        own_table(table.to_vec(), own, self.own_raft.or(plate_raft))
    }
}

/// `table` with the profiles one model keeps of its `own` put in place of its groups',
/// by group number, and `raft` under them, or the first group's where there is none. Every
/// group stands on that one raft, so it is written into each; see `docs/decisions/0266`.
pub fn own_table<'a>(
    mut table: Vec<SupportProfile>,
    own: impl IntoIterator<Item = (u16, &'a SupportProfile)>,
    raft: Option<Raft>,
) -> Vec<SupportProfile> {
    for (group, profile) in own {
        if let Some(plate) = table.get_mut(group as usize) {
            plate.clone_from(profile);
        }
    }
    if let Some(raft) = raft.or_else(|| table.first().map(|ground| ground.raft)) {
        for profile in &mut table {
            profile.raft = raft;
        }
    }
    table
}

/// One group's profile as one model keeps it: an edit that has not been saved over the
/// profile it was taken from, or another profile altogether.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OwnSupportState {
    pub group: u16,
    pub profile: SupportProfile,
}

/// What mesh repair found at import, kept because the stored mesh is already repaired and
/// loading it would report nothing to do.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Summary {
    pub vertices_merged: usize,
    pub faces_removed: usize,
    /// Seams stitched on import; a file without it reads as none (ADR 0521).
    #[serde(default)]
    pub seams_stitched: usize,
    pub orientation: Orientation,
    pub diagnostics: MeshDiagnostics,
}

/// One model's supports: the points placed, the regions painted, and every tree
/// standing — the ones an automatic run grew as well as the ones a hand froze.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectSupportState {
    pub points: Vec<SupportPoint>,
    pub painted: Region,
    pub blocked: Region,
    pub frozen: Vec<SupportTree>,
    /// The grown trees, in the model's own space, as the run left them. They are not
    /// grown again on opening: a tree is where the file says it is.
    pub grown: Vec<SupportTree>,
    /// How much of the height in `transform` is the raft's lift, millimetres (ADR 0238).
    /// A file without it reads as a model no raft has lifted.
    #[serde(default)]
    pub raft_lift_mm: f32,
    /// The resin they were made on (ADR 0500); a file without it reads as unknown.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub made_on: Option<SupportsMadeOn>,
}

/// One model's hollowing: the blockers, drains and channels placed on it, and the shell
/// standing on it.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ObjectHollowState {
    pub blockers: Vec<Blocker>,
    pub drains: Vec<DrainHole>,
    pub channels: Vec<Channel>,
    /// The shell as it was built, or `None` for a model that is still solid. Its geometry
    /// is the object's `shell.mesh`.
    pub built: Option<BuiltCavity>,
    /// The model with its cuts taken out as last saved, its geometry the object's
    /// `drilled.mesh`; a file without it cuts them again (ADR 0506).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub drilled: Option<SavedDrilled>,
}

/// Bytes of a mesh written between two looks at whether the run is given up on.
const WRITTEN_AT_ONCE: usize = 1 << 20;

/// Writes the project into `sink`, which is the only thing a browser can offer.
pub fn write_to<W: Write + Seek>(sink: W, project: &Project) -> Result<(), ProjectError> {
    write_until(sink, project, Cancel::never())
}

/// The same, given up on with [`ProjectError::Cancelled`] once `cancel` is asked.
fn write_until<W: Write + Seek>(
    sink: W,
    project: &Project,
    cancel: Cancel<'_>,
) -> Result<(), ProjectError> {
    let mut zip = zip::ZipWriter::new(sink);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    let mut manifest = project.manifest.clone();
    manifest.mark_supports_made_on();
    zip.start_file(MANIFEST, options)?;
    zip.write_all(&serde_json::to_vec_pretty(&header::Stamped::new(
        &manifest,
    ))?)?;
    if let Some(png) = &project.preview {
        // A PNG is compressed already; deflating it again only costs time.
        let stored = options.compression_method(zip::CompressionMethod::Stored);
        zip.start_file(PREVIEW, stored)?;
        zip.write_all(png)?;
    }
    let mut write_mesh = |name: String, mesh: &Mesh| {
        zip.start_file(name, options)?;
        for bytes in blob::write(mesh).chunks(WRITTEN_AT_ONCE) {
            if cancel.asked() {
                return Err(ProjectError::Cancelled);
            }
            zip.write_all(bytes)?;
        }
        Ok(())
    };
    for (index, model) in project.models.iter().enumerate() {
        write_mesh(source_name(index), &model.source)?;
        if let Some(shell) = &model.shell {
            write_mesh(shell_name(index), shell)?;
        }
        if let Some(drilled) = &model.drilled {
            write_mesh(drilled_name(index), drilled)?;
        }
    }
    zip.finish()?;
    Ok(())
}

/// Writes the project to `path`, replacing whatever was there once it is whole on disk, but
/// never a project of a newer format, whose contents this build would lose.
pub fn save(path: &Path, project: &Project) -> Result<(), ProjectError> {
    save_aside(path, project, Cancel::never())?
        .keep()
        .map_err(ProjectError::Write)
}

/// The same left aside, for a caller that judges its run before the file takes the place of
/// what stands at `path`; given up on once `cancel` is asked.
pub fn save_aside(
    path: &Path,
    project: &Project,
    cancel: Cancel<'_>,
) -> Result<NewFile, ProjectError> {
    if let Some(written_by) = newer_at(path) {
        return Err(ProjectError::NewerOnDisk {
            path: path.to_owned(),
            written_by,
        });
    }
    let mut file = NewFile::beside(path).map_err(ProjectError::Write)?;
    write_until(file.sink(), project, cancel).map_err(|error| match error {
        ProjectError::Io(source) => ProjectError::Write(source),
        other => other,
    })?;
    Ok(file)
}

/// Reads a project back from `source`. A file of a format this build cannot read is refused
/// whole: reading as far as the manifest parses would drop what it does not have.
pub fn read_from<R: Read + Seek>(source: R) -> Result<Project, ProjectError> {
    let mut zip = zip::ZipArchive::new(source)
        .map_err(|error| ProjectError::NotAProject(error.to_string()))?;

    let mut manifest = header::manifest(&manifest_text(&mut zip)?)?;

    ids::assign(&mut manifest.objects);
    let mut models = Vec::with_capacity(manifest.objects.len());
    for (index, object) in manifest.objects.iter().enumerate() {
        let source = Arc::new(mesh_at(&mut zip, &source_name(index))?);
        let shell = match object.hollow.built {
            Some(_) => Some(Arc::new(mesh_at(&mut zip, &shell_name(index))?)),
            None => None,
        };
        // A cache: one missing or damaged is cut again rather than refusing the project.
        let drilled = (object.hollow.drilled.as_ref())
            .and_then(|_| mesh_at(&mut zip, &drilled_name(index)).ok())
            .map(Arc::new);
        models.push(ModelMeshes {
            source,
            shell,
            drilled,
        });
    }

    let preview = match zip.by_name(PREVIEW) {
        Ok(mut entry) => {
            let mut png = Vec::new();
            entry.read_to_end(&mut png)?;
            Some(png)
        }
        Err(_) => None,
    };
    Ok(Project {
        manifest,
        models,
        preview,
    })
}

/// Reads a project back from a file at `path`.
pub fn load(path: &Path) -> Result<Project, ProjectError> {
    let file = std::fs::File::open(path)?;
    read_from(std::io::BufReader::new(file))
}

/// The text of `project.json` out of the archive.
fn manifest_text<R: Read + Seek>(zip: &mut zip::ZipArchive<R>) -> Result<String, ProjectError> {
    let mut entry = zip
        .by_name(MANIFEST)
        .map_err(|_| ProjectError::NotAProject(format!("no {MANIFEST} inside")))?;
    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    Ok(text)
}

/// One mesh blob out of the archive, by the name the manifest implies it has.
fn mesh_at<R: Read + Seek>(zip: &mut zip::ZipArchive<R>, name: &str) -> Result<Mesh, ProjectError> {
    let mut entry = zip.by_name(name).map_err(|_| ProjectError::BadMesh {
        name: name.to_owned(),
    })?;
    let mut bytes = Vec::new();
    entry.read_to_end(&mut bytes)?;
    blob::read(name, &bytes)
}

fn source_name(index: usize) -> String {
    format!("models/{index}/source.mesh")
}

fn shell_name(index: usize) -> String {
    format!("models/{index}/shell.mesh")
}

fn drilled_name(index: usize) -> String {
    format!("models/{index}/drilled.mesh")
}

impl From<zip::result::ZipError> for ProjectError {
    fn from(error: zip::result::ZipError) -> Self {
        match error {
            zip::result::ZipError::Io(io) => Self::Io(io),
            other => Self::NotAProject(other.to_string()),
        }
    }
}

#[cfg(test)]
mod tests;
