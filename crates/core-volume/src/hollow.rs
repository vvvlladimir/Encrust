use std::borrow::Cow;
use std::collections::HashSet;
use std::ops::Range;

use core_geometry::{
    Bvh, Mat3, Mat4, Mesh, Scalar, Transform, Vec3, glam::IVec3, signed_volume, smallest_scale,
};

use serde::{Deserialize, Serialize};

use crate::build::{DEFAULT_BUDGET_BYTES, FieldSettings, build_signed};
use crate::cancel::{Cancel, Step};
use crate::csg::assemble;
use crate::drain::{Channel, DrainHole, HoleKind};
use crate::error::VolumeError;
use crate::extract::extract;
use crate::grid::tile_of;
use crate::infill::{Carved, InfillSettings, cut};
use crate::sdf::Sdf;
use crate::shells::outer_shells;
use crate::sign::{SignMode, Signer};

mod floor;
mod kept;
mod opening;

/// How far past its own surface a hollowing field reaches.
///
/// Two voxels, not the three a field takes by default: a cube the cavity passes through
/// has no corner further than the root of three from it, so two is everything marching
/// cubes can read, and the build is a third less work for it.
pub(crate) const BAND_VOXELS: Scalar = 2.0;

/// The lattice a `precision` of 0 and of 1 ask for, in millimetres.
const COARSE_LATTICE_MM: Scalar = 0.8;
const FINE_LATTICE_MM: Scalar = 0.05;

/// Lattice squares the model's surface may be cut into, whatever precision asks for.
///
/// The cost of a field follows the surface's area over the square of the lattice, so that
/// area is what the ceiling is stated in. The model's longest side is not: a spire and a
/// block of the same height ask for the same spacing under it and cost nothing alike.
/// Seven million is a tenth of a millimetre on a ball the width of a Mars 4 plate, which
/// is where the side-based ceiling stood; see
/// `docs/decisions/0083-precision-is-capped-by-the-surface-it-pays-for.md`.
const MAX_LATTICE_SQUARES: Scalar = 7.0e6;

/// The thinnest wall the finest lattice can carry three voxels across, in millimetres.
///
/// Under this a wall is thinner than the lattice can resolve, so what comes out is not the
/// wall that was asked for. It is the only floor there is: what used to keep walls above
/// 0.3 mm was the field such a wall asked for, and that is no longer what it costs.
pub const MIN_WALL_MM: Scalar = 3.0 * FINE_LATTICE_MM;

/// The lattice a wall of `thickness_mm` on a model of `area_mm2` is cut on at
/// `precision`.
///
/// Precision runs from 0 to 1 and is the only handle on how smooth the cavity comes out,
/// the way every resin slicer states it. It moves the spacing geometrically, because the
/// cost is its square; a wall is always given three voxels whatever the setting, because a
/// wall the lattice cannot resolve is not a wall, and nothing is ever finer than the
/// model's own size allows.
pub fn lattice_mm(thickness_mm: Scalar, precision: Scalar, area_mm2: Scalar) -> Scalar {
    let precision = precision.clamp(0.0, 1.0);
    let asked = COARSE_LATTICE_MM * (FINE_LATTICE_MM / COARSE_LATTICE_MM).powf(precision);
    let resolves_the_wall = if thickness_mm.is_finite() && thickness_mm > 0.0 {
        thickness_mm / 3.0
    } else {
        FINE_LATTICE_MM
    };
    let the_model_allows = if area_mm2.is_finite() && area_mm2 > 0.0 {
        (area_mm2 / MAX_LATTICE_SQUARES).sqrt()
    } else {
        FINE_LATTICE_MM
    };
    asked
        .min(resolves_the_wall)
        .max(the_model_allows)
        .clamp(FINE_LATTICE_MM, COARSE_LATTICE_MM)
}

/// Which surface the wall is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum HollowMode {
    /// The wall grows inward from the model's own surface, which keeps its outside
    /// exactly as it was.
    #[default]
    Internal,
    /// The wall grows outward, so the model becomes the cavity of a mould around it.
    External,
}

impl HollowMode {
    /// The modes a picker offers, in the order it draws them.
    pub const ALL: [Self; 2] = [Self::Internal, Self::External];

    pub fn label(self) -> &'static str {
        match self {
            Self::Internal => "Internal",
            Self::External => "External",
        }
    }
}

/// A flat-ended rod of `core_mm` from `from` to `to`, grown by `radius_mm` and `wall_mm` all
/// round — with no core, a ball swept between them —, inside which the wall stays solid.
///
/// It is what keeps a cavity out of a thin spar, away from a detail that would print
/// hollow and snap, or off a channel that is to come out as a pipe; the cavity has it
/// taken out of it before anything is meshed.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Blocker {
    pub from: Vec3,
    pub to: Vec3,
    pub radius_mm: Scalar,
    /// The rod's own radius, millimetres: a walled hole's, so its wall is even at its end.
    #[serde(default)]
    pub core_mm: Scalar,
    /// Solid past `radius_mm` in plate millimetres, which no scale changes: a sleeve's wall,
    /// as thick as the shell's at any size of the model.
    #[serde(default)]
    pub wall_mm: Scalar,
}

impl Blocker {
    pub fn ball(center: Vec3, radius_mm: Scalar) -> Self {
        Self::rod(center, center, 0.0, radius_mm)
    }

    pub fn along(from: Vec3, to: Vec3, radius_mm: Scalar) -> Self {
        Self::rod(from, to, 0.0, radius_mm)
    }

    /// A rod of `core_mm` from `from` to `to` with `radius_mm` of solid all round it.
    pub fn rod(from: Vec3, to: Vec3, core_mm: Scalar, radius_mm: Scalar) -> Self {
        Self {
            from,
            to,
            radius_mm,
            core_mm,
            wall_mm: 0.0,
        }
    }

    /// This blocker with `wall_mm` of solid round it, in plate millimetres.
    #[must_use]
    pub fn walled(self, wall_mm: Scalar) -> Self {
        Self { wall_mm, ..self }
    }

    /// This blocker carried by `carry`, its sizes by `least`, the least scale it holds; its
    /// wall is already in plate millimetres.
    #[must_use]
    pub fn carried(&self, carry: Mat4, least: Scalar) -> Self {
        Self::rod(
            carry.transform_point3(self.from),
            carry.transform_point3(self.to),
            self.core_mm * least,
            self.radius_mm * least,
        )
        .walled(self.wall_mm)
    }

    /// How far inside this blocker `point` lies, in millimetres; negative outside it.
    pub fn depth_at(&self, point: Vec3) -> Scalar {
        let span = self.to - self.from;
        let length = span.length();
        let offset = point - self.from;
        let axis = if length > 0.0 {
            span / length
        } else {
            Vec3::ZERO
        };
        let along = offset.dot(axis);
        // The signed distance to the rod: across its side and past its flat ends.
        let radial = (offset - axis * along).length() - self.core_mm;
        let axial = (along - length / 2.0).abs() - length / 2.0;
        let distance = radial.max(axial).min(0.0) + radial.max(0.0).hypot(axial.max(0.0));
        self.radius_mm + self.wall_mm - distance
    }
}

/// A sleeve of solid `wall_mm` thick around every leg of every channel and along every
/// walled hole, as blockers: a channel is a pipe through the part and a walled hole a recess
/// in it (ADR 0076, 0346), so neither opens into the cavity. See `docs/design/hollowing.md`.
pub fn sleeves(channels: &[Channel], holes: &[DrainHole], wall_mm: Scalar) -> Vec<Blocker> {
    let legs = channels.iter().flat_map(|channel| {
        let radius = channel.diameter_mm / 2.0;
        channel
            .points
            .windows(2)
            .map(move |pair| Blocker::along(pair[0], pair[1], radius).walled(wall_mm))
    });
    let recesses = holes
        .iter()
        .filter(|hole| hole.kind == HoleKind::Walled)
        .map(|hole| {
            let tip = hole.at + hole.axis.normalize_or_zero() * hole.depth_mm;
            let widest = hole.diameter_mm * hole.taper.max(1.0);
            Blocker::rod(hole.at, tip, widest / 2.0, 0.0).walled(wall_mm)
        });
    legs.chain(recesses).collect()
}

/// Everything one hollowing run needs.
#[derive(Debug, Clone, PartialEq)]
pub struct HollowSettings {
    /// Wall thickness in millimetres.
    pub thickness_mm: Scalar,
    pub mode: HollowMode,
    /// How smooth the cavity comes out, from 0 to 1. It is not the layer height: the
    /// outside of the model never passes through the lattice, so this only has to resolve
    /// the wall.
    pub precision: Scalar,
    pub sign: SignMode,
    /// What fills the cavity, or `None` to leave it empty.
    pub infill: Option<InfillSettings>,
    /// Where the wall stays solid.
    pub blockers: Vec<Blocker>,
    /// The wall stays solid wherever the model is thinner than this, millimetres on the
    /// plate; `None` hollows every part the wall leaves room in (ADR 0404).
    pub solid_under_mm: Option<Scalar>,
    /// Which way the plate lies, in the space the wall is measured in ([`plate_down`]),
    /// where the cavity is to open through the floor the model stands on; `None` keeps it
    /// closed. Only a shell has a floor to open (ADR 0313).
    pub open_toward: Option<Vec3>,
    /// What the run may take in bytes, or zero for no ceiling. A lattice that would cost
    /// more is coarsened until it fits rather than left to run the machine out of memory.
    pub budget_bytes: usize,
}

impl HollowSettings {
    /// What a wall of `thickness_mm` asks for, at the default precision.
    pub fn for_wall(thickness_mm: Scalar) -> Self {
        Self {
            thickness_mm,
            ..Self::default()
        }
    }

    /// The lattice spacing this wall and precision come to on a model of `area_mm2`, in
    /// millimetres.
    pub fn voxel_mm(&self, area_mm2: Scalar) -> Scalar {
        lattice_mm(self.thickness_mm, self.precision, area_mm2)
    }
}

impl Default for HollowSettings {
    fn default() -> Self {
        Self {
            thickness_mm: 2.0,
            mode: HollowMode::default(),
            precision: 0.5,
            sign: SignMode::default(),
            infill: None,
            blockers: Vec::new(),
            solid_under_mm: None,
            open_toward: None,
            budget_bytes: DEFAULT_BUDGET_BYTES,
        }
    }
}

/// A hollowed model, and how much resin the cavity saves.
#[derive(Debug, Clone, PartialEq)]
pub struct Hollowed {
    /// The whole solid, ready to slice: the outer surface, the cavity wound the other way
    /// and whatever fills it. The three are appended rather than welded, because the
    /// positive winding rule the rasteriser fills by already subtracts the cavity; see
    /// `docs/decisions/0059-a-hollow-is-the-model-with-its-cavity-appended.md`.
    pub mesh: Mesh,
    /// Which faces of `mesh` bound the space the resin fills: the cavity's own surface
    /// for a shell, the model's own for a mould. Empty when nothing was carved. A viewport
    /// draws that range on its own to show what a drain hole has to let out; see
    /// `docs/design/hollowing.md`.
    pub cavity: Range<usize>,
    /// Volume the cavity takes out of the model, in cubic millimetres.
    pub cavity_mm3: Scalar,
    /// The lattice the cavity was actually cut on, in millimetres.
    pub voxel_mm: Scalar,
    /// Whether the lattice had to be coarsened from what precision asked for to stay
    /// inside the budget.
    pub coarsened: bool,
}

/// The field a model's cavity is cut from, kept so its blockers and infill can change without
/// building it again; [`carve`] cuts it only at the shape and settings it was built for.
#[derive(Debug, Clone)]
pub struct CavityField {
    offset: Sdf,
    /// A mould's void where its thin parts are kept solid: the model opened (ADR 0404).
    void: Option<Sdf>,
    shape: Mat3,
    mode: HollowMode,
    voxel_mm: Scalar,
    coarsened: bool,
    /// What carving it may take besides, in bytes, or zero for no ceiling.
    budget_bytes: usize,
}

impl CavityField {
    /// What holding this field costs, in bytes.
    pub fn bytes(&self) -> usize {
        self.offset.bytes() + self.void.as_ref().map_or(0, Sdf::bytes)
    }
}

/// Turns a solid model into a shell of `thickness_mm`, with an optional lattice inside it.
///
/// The model itself is never remeshed: only the cavity comes out of a field, so the
/// outside keeps every triangle it was imported with. See `docs/design/hollowing.md`.
/// `cancel` stops the run inside the field it builds, with [`VolumeError::Cancelled`].
pub fn hollow(
    mesh: &Mesh,
    bvh: &Bvh,
    settings: &HollowSettings,
    cancel: Cancel<'_>,
) -> Result<Hollowed, VolumeError> {
    hollow_at_scale(mesh, bvh, settings, Mat3::IDENTITY, cancel)
}

/// [`hollow`] for a model that stands on the plate scaled and stretched by `shape`, the
/// placement with its turn taken out (`Transform::unturned`): the wall, the infill and the
/// blockers are measured in millimetres of the plate, and the shell comes back in the
/// model's own space. See `docs/decisions/0185-a-wall-is-measured-on-the-plate.md`.
pub fn hollow_at_scale(
    mesh: &Mesh,
    bvh: &Bvh,
    settings: &HollowSettings,
    shape: Mat3,
    cancel: Cancel<'_>,
) -> Result<Hollowed, VolumeError> {
    let field = cavity_field(mesh, bvh, settings, shape, cancel)?;
    carve(mesh, &field, settings, cancel)
}

/// Which way the plate lies from a model standing under `transform`, in the space its wall
/// is measured in (`Transform::unturned`): what [`HollowSettings::open_toward`] asks for to
/// open the floor the model stands on.
pub fn plate_down(transform: Transform) -> Vec3 {
    let shape = transform.unturned();
    if shape.determinant().abs() < Scalar::EPSILON {
        return Vec3::NEG_Z;
    }
    // The placement is its turn after its shape, so the turn is what is left of it.
    let turn = transform.linear() * shape.inverse();
    (turn.transpose() * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z)
}

/// The field [`hollow_at_scale`] cuts its cavity from, on the finest lattice that fits the
/// budget, kept off what is thinner than `solid_under_mm`. The settings' blockers, infill
/// and open floor play no part in it.
pub fn cavity_field(
    mesh: &Mesh,
    bvh: &Bvh,
    settings: &HollowSettings,
    shape: Mat3,
    cancel: Cancel<'_>,
) -> Result<CavityField, VolumeError> {
    let placed = placed(mesh, shape)?;
    cancel.begin(Step::Preparing, 0);
    // A surface left open where bodies overlap is signed only by the winding number.
    let shells = outer_shells(&placed, settings.sign != SignMode::Pseudonormal);
    let (surface, surface_bvh) = match &shells.surface {
        Some(surface) => (surface, Cow::Owned(Bvh::build(surface))),
        None if shape == Mat3::IDENTITY => (&*placed, Cow::Borrowed(bvh)),
        None => (&*placed, Cow::Owned(Bvh::build(&placed))),
    };
    // One signer for every field of the run, through the hierarchy the shells were told by.
    let signer = match &shells.winding {
        Some(winding) => Signer::of_shells(surface, settings.sign, (&placed, winding)),
        None => Signer::new(surface, settings.sign),
    };
    let fields = (surface, &*surface_bvh, &signer);
    let (offset, voxel_mm, coarsened) = field_to_budget(fields, settings, cancel)?;
    let opened = opening::opened(fields, settings, voxel_mm, cancel)?;
    let (offset, void) = match settings.mode {
        HollowMode::Internal => (opening::kept_inside(offset, opened.as_ref())?, None),
        HollowMode::External => (offset, opened),
    };
    Ok(CavityField {
        offset,
        void,
        shape,
        mode: settings.mode,
        voxel_mm,
        coarsened,
        budget_bytes: settings.budget_bytes,
    })
}

/// The shell `field` was built for, with the settings' blockers kept solid, its infill
/// standing in the cavity and its floor opened where they ask. `mesh` is the model the
/// field was built from, in its own space, and the blockers are in that space too.
pub fn carve(
    mesh: &Mesh,
    field: &CavityField,
    settings: &HollowSettings,
    cancel: Cancel<'_>,
) -> Result<Hollowed, VolumeError> {
    let placed = placed(mesh, field.shape)?;
    // A blocker's radius was brought into the model's space through the least scale.
    let smallest = smallest_scale(field.shape);
    let blockers: Vec<Blocker> = settings
        .blockers
        .iter()
        .map(|blocker| blocker.carried(Mat4::from_mat3(field.shape), smallest))
        .collect();

    let mut hollowed = match field.mode {
        HollowMode::External => match outer_shells(&placed, false).surface {
            Some(surface) => mould(&surface, field, cancel),
            None => mould(&placed, field, cancel),
        },
        HollowMode::Internal => {
            let floor = settings.open_toward.map(|toward| floor::Opening {
                toward,
                wall_mm: settings.thickness_mm,
                band_mm: field.offset.band_mm(),
                voxel_mm: field.voxel_mm,
            });
            shelled(&placed, field, &blockers, floor, settings.infill, cancel)
        }
    }?;
    hollowed.coarsened = field.coarsened;
    if field.shape != Mat3::IDENTITY {
        let back = field.shape.inverse();
        for vertex in &mut hollowed.mesh.vertices {
            *vertex = back * *vertex;
        }
    }
    Ok(hollowed)
}

/// `mesh` as it stands on the plate under `shape`, borrowed when the shape moves nothing.
fn placed(mesh: &Mesh, shape: Mat3) -> Result<Cow<'_, Mesh>, VolumeError> {
    if shape == Mat3::IDENTITY {
        return Ok(Cow::Borrowed(mesh));
    }
    if !shape.is_finite() || shape.determinant() <= 0.0 {
        return Err(VolumeError::BadScale(shape));
    }
    Ok(Cow::Owned(Mesh::new(
        mesh.vertices.iter().map(|vertex| shape * *vertex).collect(),
        mesh.faces.clone(),
    )))
}

/// The cavity's field over `surface`, on the finest lattice that fits the budget, with the
/// lattice it settled on and whether that is coarser than precision asked for.
fn field_to_budget(
    (surface, bvh, signer): Fields<'_>,
    settings: &HollowSettings,
    cancel: Cancel<'_>,
) -> Result<(Sdf, Scalar, bool), VolumeError> {
    surface.aabb().ok_or(VolumeError::EmptyMesh)?;
    if !settings.thickness_mm.is_finite() || settings.thickness_mm <= 0.0 {
        return Err(VolumeError::BadThickness(settings.thickness_mm));
    }

    let asked_mm = settings.voxel_mm(surface.surface_area());
    coarsening(asked_mm, |voxel_mm| {
        offset_field((surface, bvh, signer), settings, voxel_mm, cancel)
    })
    .map(|(field, voxel_mm)| (field, voxel_mm, voxel_mm > asked_mm))
}

/// How many times a lattice may be coarsened before the run is given up on.
///
/// Each attempt prices the whole field before filling any of it, so a coarsening costs the
/// walk over the faces and nothing else; three is far more than the one step the estimate
/// normally needs.
const COARSENINGS: usize = 3;

/// What `build` makes on a lattice of `voxel_mm`, or where the memory budget refuses that,
/// on the one the field priced as fitting, and the lattice it was made on.
///
/// The priced lattice is taken a twentieth coarser still: a second run may have more to pay
/// for, as a hollow's blockers, and a run refused twice over is worse than one voxel blunter.
pub(crate) fn coarsening<T>(
    voxel_mm: Scalar,
    mut build: impl FnMut(Scalar) -> Result<T, VolumeError>,
) -> Result<(T, Scalar), VolumeError> {
    let mut voxel_mm = voxel_mm;
    for _ in 0..COARSENINGS {
        match build(voxel_mm) {
            Err(VolumeError::TooFine { fits_at_mm, .. }) => voxel_mm = fits_at_mm * 1.05,
            other => return other.map(|built| (built, voxel_mm)),
        }
    }
    build(voxel_mm).map(|built| (built, voxel_mm))
}

/// The surface a run's fields are built over, its hierarchy, and what signs them.
pub(super) type Fields<'a> = (&'a Mesh, &'a Bvh, &'a Signer<'a>);

/// The field of the surface a wall off `surface`, on a lattice of `voxel_mm`.
fn offset_field(
    (surface, bvh, signer): Fields<'_>,
    settings: &HollowSettings,
    voxel_mm: Scalar,
    cancel: Cancel<'_>,
) -> Result<Sdf, VolumeError> {
    let field = FieldSettings {
        voxel_mm,
        band_voxels: BAND_VOXELS,
        // The wall is the distance from the mesh to the surface the cavity is cut on:
        // inward for a shell, outward for a mould.
        iso_mm: match settings.mode {
            HollowMode::External => wall_mm(settings.thickness_mm, voxel_mm),
            HollowMode::Internal => -wall_mm(settings.thickness_mm, voxel_mm),
        },
        sign: settings.sign,
        clip: None,
        budget_bytes: settings.budget_bytes,
    };
    build_signed(surface, bvh, &field, Some(signer), cancel)
}

/// How far off the mesh the cavity is cut for a wall of `thickness_mm` on a lattice of
/// `voxel_mm`: half a voxel past it, so the wall asked for is the thinnest (ADR 0449).
fn wall_mm(thickness_mm: Scalar, voxel_mm: Scalar) -> Scalar {
    thickness_mm + WALL_MARGIN_VOXELS * voxel_mm
}

/// What meshing the lattice takes off a wall at its thinnest, in voxels: the half voxel
/// clustering pulls a vertex by, which covers the interpolation's slack on a corpus (ADR 0449).
const WALL_MARGIN_VOXELS: Scalar = 0.5;

/// The model with the void `field` bounds appended to it wound inward, and whatever lattice
/// stands in it appended after. `floor`, where given, carries the void out through the
/// floor the model stands on.
fn shelled(
    mesh: &Mesh,
    field: &CavityField,
    blockers: &[Blocker],
    floor: Option<floor::Opening>,
    infill: Option<InfillSettings>,
    cancel: Cancel<'_>,
) -> Result<Hollowed, VolumeError> {
    let opened = floor.and_then(|opening| floor::opened(&field.offset, mesh, opening));
    let floor = floor.filter(|_| opened.is_some());
    let open = opened.as_ref().unwrap_or(&field.offset);
    let blocked = blocked(open, blockers);
    let cavity = blocked.as_ref().unwrap_or(open);
    let cavity_mesh = kept::kept(extract(cavity, cancel), mesh, blockers, field.voxel_mm);
    cancel.begin(Step::Shaping, 0);
    let Carved { void, solid } = match &infill {
        Some(infill) => cut(cavity, cavity_mesh, infill, field.budget_bytes, cancel)?,
        None => Carved {
            void: cavity_mesh,
            solid: Mesh::default(),
        },
    };
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    // The opening reaches past the floor, and a lattice standing in it is stopped at the floor.
    let solid = match floor {
        Some(opening) => floor::stopped_at_floor(solid, mesh, opening.toward),
        None => solid,
    };
    // Where the floor is open, the shell is cut exactly near it, so the model shows it gone.
    let through = floor.and_then(|opening| floor::cut_through(mesh, &void, opening));
    let cavity_mm3 = (volume_of(&void) - volume_of(&solid)).max(0.0);
    if let Some((mut whole, cavity)) = through {
        append(&mut whole, &solid);
        return Ok(Hollowed {
            mesh: whole,
            cavity,
            cavity_mm3,
            voxel_mm: field.voxel_mm,
            coarsened: false,
        });
    }

    // Grown to what the three parts come to before the first is copied: a mesh that
    // doubles its way there holds the old copy and the new one at once, and the cavity of
    // a real model is millions of triangles.
    let mut whole = Mesh::new(
        Vec::with_capacity(mesh.vertices.len() + void.vertices.len() + solid.vertices.len()),
        Vec::with_capacity(mesh.faces.len() + void.faces.len() + solid.faces.len()),
    );
    append(&mut whole, mesh);
    let cavity_faces = whole.faces.len()..whole.faces.len() + void.faces.len();
    append(&mut whole, &flipped(&void));
    append(&mut whole, &solid);
    Ok(Hollowed {
        mesh: whole,
        cavity: cavity_faces,
        // Where a scaffold's struts overlap at a node, their volume counts twice, a few
        // percent at most.
        cavity_mm3,
        voxel_mm: field.voxel_mm,
        coarsened: false,
    })
}

/// The model turned inside out: the grown surface becomes the outside and the model's own
/// becomes the cavity.
fn mould(mesh: &Mesh, field: &CavityField, cancel: Cancel<'_>) -> Result<Hollowed, VolumeError> {
    let mut whole = extract(&field.offset, cancel);
    let opened = field.void.as_ref().map(|void| extract(void, cancel));
    cancel.begin(Step::Shaping, 0);
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    // The void of a mould is the model it was taken off, so that is what holds the resin.
    let void = opened.as_ref().unwrap_or(mesh);
    let cavity = whole.faces.len()..whole.faces.len() + void.faces.len();
    append(&mut whole, &flipped(void));
    Ok(Hollowed {
        mesh: whole,
        cavity,
        cavity_mm3: volume_of(void),
        voxel_mm: field.voxel_mm,
        coarsened: false,
    })
}

/// The cavity with every blocker taken out of it, or `None` when there are none.
fn blocked(cavity: &Sdf, blockers: &[Blocker]) -> Option<Sdf> {
    if blockers.is_empty() {
        return None;
    }

    let grid = cavity.grid();
    let band_mm = cavity.band_mm();
    let mut candidates: HashSet<IVec3> = cavity.tile_keys().collect();
    for blocker in blockers {
        let reach = Vec3::splat(blocker.core_mm + blocker.radius_mm + blocker.wall_mm + band_mm);
        let first = tile_of(grid.voxel(blocker.from.min(blocker.to) - reach));
        let last = tile_of(grid.voxel(blocker.from.max(blocker.to) + reach));
        for z in first.z..=last.z {
            for y in first.y..=last.y {
                for x in first.x..=last.x {
                    candidates.insert(IVec3::new(x, y, z));
                }
            }
        }
    }

    Some(assemble(grid, band_mm, candidates, |voxel| {
        let point = grid.position(voxel);
        blockers.iter().fold(cavity.value(voxel), |value, blocker| {
            value.max(blocker.depth_at(point))
        })
    }))
}

/// The same surface wound the other way, so that what it encloses is taken out of
/// whatever it is appended to.
fn flipped(mesh: &Mesh) -> Mesh {
    Mesh::new(
        mesh.vertices.clone(),
        mesh.faces.iter().map(|[a, b, c]| [*a, *c, *b]).collect(),
    )
}

/// What a closed surface encloses, in cubic millimetres, whichever way it is wound.
fn volume_of(mesh: &Mesh) -> Scalar {
    signed_volume(mesh).abs()
}

fn append(whole: &mut Mesh, part: &Mesh) {
    let offset = whole.vertices.len() as u32;
    whole.vertices.extend_from_slice(&part.vertices);
    whole.faces.extend(
        part.faces
            .iter()
            .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
    );
}
