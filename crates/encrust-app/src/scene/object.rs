use super::import_summary::{ImportSummary, Mapped};
use super::support_surface::SupportShell;
use super::{MadeOn, ModelName, ObjectId, Scene, Shaped, ShownPatch};
use crate::drain::Traps;
use crate::drilling::{PrintedSupports, SupportsUnder};
use core_engine::project::HollowState;
use core_engine::project::PlugsLaid;
use core_geometry::{
    Aabb, Bvh, Mesh, Quat, Region, Scalar, Transform, Vec3, placed_aabb, signed_volume,
};
use core_supports::ModelSupports;
use core_volume::ModelHollow;
use printer_profiles::{Raft, SupportProfile};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// One imported model placed on the build plate.
///
/// The mesh stays in model space and is shared behind an `Arc`, so the renderer and,
/// later, a background slicing thread read it without copying. Placement lives in
/// `transform` and reaches the GPU as a matrix.
#[derive(Debug, Clone)]
pub struct SceneObject {
    pub id: ObjectId,
    pub name: ModelName,
    /// Which plate of the project this stands on; see `docs/decisions/0098`.
    pub plate: u32,
    pub mesh: Arc<Mesh>,
    /// The hierarchy of `mesh`, in the model's own space. Built alongside it by
    /// [`Imported::new`], and shared so that a clone of the object is free.
    pub bvh: Arc<Bvh>,
    pub transform: Transform,
    /// Where the model's mass sits in its own space. Measured alongside `bvh` by
    /// [`Imported::new`], and what the gizmo stands on; see `docs/decisions/0110`.
    pub center_of_mass: Vec3,
    pub summary: ImportSummary,
    pub visible: bool,
    /// Where the user put supports on this model, and the columns built from them.
    pub supports: ModelSupports,
    /// The resin those supports were made on (ADR 0500).
    pub made_on: MadeOn,
    /// The cavity inside this model, and where its wall is to stay solid.
    pub hollow: ModelHollow,
    /// Its supports as they print, its cuts taken out, and their hierarchies.
    pub printed_supports: PrintedSupports,
    /// What the last drainage check found in it.
    pub traps: Traps,
    /// The texture the file carried, until it is pressed in.
    pub mapped: Option<Arc<Mapped>>,
    /// The faces the Relief brush painted: while any are, only they take the texture.
    pub relief_painted: Region,
    /// The faces painted as what shows, which a clean surface keeps supports off (ADR 0410).
    pub shown_painted: Region,
    /// The same drawn over the model while the brush that paints it is in reach.
    pub shown_patch: ShownPatch,
    /// The tool settings this model keeps instead of the plate's.
    pub own: OwnSettings,
    /// How high over its raft the user stood the model, millimetres: what auto-orient
    /// lifts it by onto supports in place of the profile's lift.
    pub lift_mm: Option<f32>,
    /// The model this one is a plug for, laid beside it by the Drain tool (ADR 0313).
    pub plug_of: Option<ObjectId>,
    /// What this model's plugs were last laid for; `None` where a project did not say.
    pub plugs_laid: Option<PlugsLaid>,
    /// Read back from a project: the plugs standing are taken as they are, the record giving
    /// only which holes go bare, until the next lay records them anew (ADR 0313, 0504).
    pub plugs_read: bool,
    pub(super) bounds: PlacedBounds,
    /// The printed surface supports stand against and its hierarchy, once built; see
    /// [`SceneObject::support_surface`].
    pub(super) support_shell: Option<SupportShell>,
}

/// The Hollow and Drain settings a model keeps instead of the plate's, where it has its
/// own, and the support profiles it is built to instead of its groups'; see
/// `docs/decisions/0227` and `docs/decisions/0246`.
#[derive(Debug, Clone, Default, PartialEq, serde::Serialize)]
pub struct OwnSettings {
    pub hollow: Option<HollowState>,
    /// The plugs' gap, millimetres a side; the hole sizes are the window's (ADR 0397).
    pub plug_gap_mm: Option<Scalar>,
    /// By the number of the group each one stands in for.
    pub supports: BTreeMap<u16, SupportProfile>,
    /// The raft under this model, where it is not the plate's; see ADR 0253.
    pub raft: Option<Raft>,
}

/// The last bounds measured over a mesh's vertices, and the placement they were for, so
/// that a frame asking again with nothing moved does not walk a million vertices.
#[derive(Debug, Default)]
pub(super) struct PlacedBounds(Mutex<Option<(usize, Transform, Aabb)>>);

impl Clone for PlacedBounds {
    fn clone(&self) -> Self {
        Self(Mutex::new(self.cached()))
    }
}

impl PlacedBounds {
    pub(super) fn cached(&self) -> Option<(usize, Transform, Aabb)> {
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub(super) fn get(&self, mesh: &Arc<Mesh>, transform: Transform) -> Option<Aabb> {
        let key = Arc::as_ptr(mesh) as usize;
        if let Some((cached_key, at, bounds)) = self.cached()
            && cached_key == key
            && at == transform
        {
            return Some(bounds);
        }
        let bounds = placed_aabb(mesh, transform)?;
        *self
            .0
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some((key, transform, bounds));
        Some(bounds)
    }
}

/// A model as a background job took it, so what the job makes replaces only that model,
/// unmoved and unchanged.
#[derive(Debug, Clone)]
pub struct Taken {
    pub id: ObjectId,
    pub name: ModelName,
    /// The plate it stood on, which is where what replaces it goes down.
    pub plate: u32,
    pub(super) mesh: Arc<Mesh>,
    pub(super) transform: Transform,
    off_raft_mm: f32,
}

impl Taken {
    pub fn of(object: &SceneObject) -> Self {
        Self {
            id: object.id,
            name: object.name.clone(),
            plate: object.plate,
            mesh: Arc::clone(&object.mesh),
            transform: object.transform,
            off_raft_mm: object.down_mm(object.supports.raft_lift_mm()),
        }
    }

    /// How far everything made of it comes down off its raft, mm.
    pub fn off_raft_mm(&self) -> f32 {
        self.off_raft_mm
    }

    /// Whether the model is still on the plate as it was taken. A new project reuses ids,
    /// so the mesh itself is compared, not only the id.
    pub fn is_current(&self, scene: &Scene) -> bool {
        scene
            .get(self.id)
            .is_some_and(|object| self.stands_as(object))
    }

    /// Whether `object` is the model taken, standing where it was on the same plate.
    pub fn stands_as(&self, object: &SceneObject) -> bool {
        self.is_model(object) && object.transform == self.transform && object.plate == self.plate
    }

    /// Whether `object` still stands turned and sized as the model was taken: what a job
    /// that rewrites the mesh in its own space depends on, where a move does not matter.
    pub fn is_shaped_alike_to(&self, object: &SceneObject) -> bool {
        self.is_model(object) && object.transform.linear() == self.transform.linear()
    }

    /// Whether `object` is the model taken, still with the mesh it was taken with.
    pub fn is_model(&self, object: &SceneObject) -> bool {
        object.id == self.id && Arc::ptr_eq(&object.mesh, &self.mesh)
    }
}

impl SceneObject {
    /// `point` in the model's own coordinates; `None` for a model scaled flat.
    pub fn local(&self, point: Vec3) -> Option<Vec3> {
        Some(self.transform.inverse_matrix()?.transform_point3(point))
    }

    /// The mesh the model's cuts are taken out of: its shell once hollowed.
    pub fn uncut(&self) -> &Arc<Mesh> {
        self.hollow.shell().unwrap_or(&self.mesh)
    }

    /// What its printed raft is built from: its raft, its cuts and where it stood when the
    /// raft was built, so a raft drawn while trees regrow is drilled where it stands.
    pub fn supports_under(&self) -> SupportsUnder<'_> {
        SupportsUnder {
            raft: self.supports.drawn_raft(),
            cuts: self.hollow.cut_bodies(),
            transform: self.drawn_at(),
        }
    }

    /// Where the model stood when its drawn columns were built; where it stands without any.
    fn drawn_at(&self) -> Transform {
        if self.supports.drawn().is_empty() {
            self.transform
        } else {
            self.supports.drawn_at()
        }
    }

    /// The raft as it prints: drilled by the model's cuts where that has been done, as it
    /// stands otherwise.
    pub fn raft_shown(&self) -> Option<&core_supports::Shaded> {
        self.printed_supports.shown(self.supports_under())
    }

    /// The raft as it prints and its hierarchy, once built for it where the model stands;
    /// none while a raft built elsewhere is carried to it.
    pub fn raft_built(&self) -> Option<(&core_supports::Shaded, &Arc<Bvh>)> {
        if self.drawn_at() != self.transform {
            return None;
        }
        self.printed_supports.built(self.supports_under())
    }

    /// The resin its supports as last built come to, mm³; none until they are built.
    pub fn supports_mm3(&self) -> Scalar {
        let meshes = self.supports.every_mesh();
        meshes.map(|mesh| signed_volume(mesh).abs()).sum()
    }

    /// The mesh the model prints as: its cuts taken out exactly where they have been, its
    /// shell or its own mesh while they are cut by the winding rule.
    pub fn printed(&self) -> &Arc<Mesh> {
        let uncut = self.uncut();
        self.hollow
            .drilled(uncut)
            .map_or(uncut, |drilled| &drilled.mesh)
    }

    /// Bounds of the placed model, in plate coordinates: of its vertices as placed, not
    /// of its own box turned, which grows by up to √3 at an angle. Cached per transform.
    pub fn world_bounds(&self) -> Option<Aabb> {
        self.bounds.get(&self.mesh, self.transform)
    }

    /// A direction in the model's own space, as the placement turns it. A scale or a
    /// stretch bends a normal the other way from a point, hence the inverse transpose.
    pub fn world_normal(&self, local: Vec3) -> Vec3 {
        (self.transform.normal_matrix() * local).normalize_or_zero()
    }

    /// Where the handles stand: the model's centre of mass in plate coordinates, turned
    /// and stretched the way the model is. See `docs/decisions/0110`.
    pub fn pivot(&self) -> Transform {
        Transform {
            translation: self
                .transform
                .to_matrix()
                .transform_point3(self.center_of_mass),
            ..self.transform
        }
    }

    /// Replaces the model's own geometry, as a relief pressed into it does.
    ///
    /// Everything indexed by the old surface goes: its supports, its cavity and the map
    /// that was pressed in are all about a mesh that no longer exists.
    pub fn reshape(&mut self, shaped: Shaped) {
        let Shaped {
            mesh,
            bvh,
            center_of_mass,
            diagnostics,
        } = shaped;
        self.bvh = bvh;
        self.center_of_mass = center_of_mass;
        self.summary = ImportSummary {
            diagnostics,
            ..self.summary.clone()
        };
        self.supports = ModelSupports::default();
        self.hollow = ModelHollow::default();
        self.traps.clear();
        self.mapped = None;
        self.relief_painted.clear();
        self.shown_painted.clear();
        self.mesh = mesh;
    }

    /// Places the model under a pivot the gizmo has dragged, turned or stretched, so
    /// that its centre of mass lands back on that pivot.
    pub fn settle(&mut self, pivot: Transform) {
        self.transform = Transform {
            translation: pivot.translation - pivot.linear() * self.center_of_mass,
            ..pivot
        };
    }

    /// Turns the model about its centre of mass until the face whose plate-space normal
    /// is `normal` looks straight down, and stands it on the plate. False for a zero
    /// normal, which a degenerate face reports.
    pub fn lay_face_down(&mut self, normal: Vec3) -> bool {
        let Some(normal) = normal.try_normalize() else {
            return false;
        };
        let turn = Quat::from_rotation_arc(normal, Vec3::NEG_Z);
        self.settle(self.pivot().turned(turn));
        self.stand_on_plate();
        true
    }

    /// How high the model's lowest point stands over its raft, millimetres.
    pub fn lift(&self) -> Option<f32> {
        let bounds = self.world_bounds()?;
        Some(bounds.mins.z - self.supports.raft_lift_mm())
    }

    /// Stands the model `lift_mm` over its raft and keeps that as the lift asked for, or
    /// forgets it at nought, where auto-orient goes back to the profile's.
    pub fn lift_to(&mut self, lift_mm: f32) {
        if let Some(bounds) = self.world_bounds() {
            let raft_mm = self.supports.raft_lift_mm();
            self.transform.translation += core_document::lift_by(&bounds, raft_mm, lift_mm);
        }
        self.lift_mm = (lift_mm > 0.0).then_some(lift_mm);
    }

    /// Lets the model down as its raft lifts it `by_mm` less, never under the plate; up where
    /// `by_mm` is negative.
    pub fn lower(&mut self, by_mm: f32) {
        self.transform.translation.z -= self.down_mm(by_mm);
    }

    fn down_mm(&self, by_mm: f32) -> f32 {
        if by_mm == 0.0 {
            return 0.0;
        }
        (self.world_bounds()).map_or(0.0, |bounds| core_document::lowering_mm(&bounds, by_mm))
    }

    /// Moves the model straight down, or up, until its lowest point touches the plate.
    /// Nothing lifts it there, so no raft's lift is left to be taken back off it later.
    pub fn stand_on_plate(&mut self) {
        if let Some(bounds) = self.world_bounds() {
            self.transform.translation += core_geometry::drop_to_plate(&bounds);
            self.supports.set_raft_lift_mm(0.0);
        }
    }
}
