//! The plugs laid for an object's drain holes, kept as objects of their own (ADR 0313, 0490).

use std::sync::Arc;

use core_edit::ObjectId;
use core_engine::project::{ModelMeshes, PieceRole, PlugsLaid};
use core_geometry::{Aabb, Mesh, Transform, transform_mesh};
use core_plate::{ArrangeSettings, Footprint};

use super::{Document, new_object};
use crate::arrange::{footprint_of, standing_of, supports_of};
use crate::drain::PlugsPlate;
use crate::error::ApplyError;
use crate::piece::{Piece, Role};

impl PlugsPlate for Document {
    fn plugs_of(&self, model: ObjectId) -> Vec<(usize, ObjectId)> {
        let named = (self.index_of(model)).and_then(|index| u32::try_from(index).ok());
        (self.project.manifest.objects.iter())
            .filter(|object| object.plug_of.is_some() && object.plug_of == named)
            .filter_map(|object| match object.roles.last() {
                Some(PieceRole::Plug(number)) => Some((*number, object.id)),
                _ => None,
            })
            .collect()
    }

    fn standing_at(&self, model: ObjectId) -> Result<(Transform, Aabb), ApplyError> {
        let (state, meshes) = self.object(model).ok_or(ApplyError::NoObject(model))?;
        let bounds = (transform_mesh(meshes.printed(), state.transform).aabb())
            .ok_or(ApplyError::NoSurface(model))?;
        Ok((state.transform, bounds))
    }

    fn taken(&self, model: ObjectId, leaving: &[ObjectId]) -> Result<Vec<Footprint>, ApplyError> {
        let (state, _) = self.object(model).ok_or(ApplyError::NoObject(model))?;
        let ids: Vec<ObjectId> = (self.printable_on(state.plate).into_iter())
            .filter(|id| !leaving.contains(id))
            .collect();
        let supports = supports_of(self, &ids);
        let standing = standing_of(self, &ids, &supports)?;
        let cell_mm = ArrangeSettings::default().cell_mm;
        Ok((standing.iter())
            .filter_map(|one| footprint_of(one, cell_mm))
            .collect())
    }

    fn renumber(&mut self, plug: ObjectId, number: usize) {
        if let Some(index) = self.index_of(plug)
            && let Some(last) = self.project.manifest.objects[index].roles.last_mut()
        {
            *last = PieceRole::Plug(number);
        }
    }

    fn take_off(&mut self, plug: ObjectId) -> Vec<ObjectId> {
        self.remove(plug)
    }

    fn add(
        &mut self,
        model: ObjectId,
        plugs: Vec<(usize, Mesh)>,
        laid: PlugsLaid,
    ) -> Result<Vec<ObjectId>, ApplyError> {
        let index = self.index_of(model).ok_or(ApplyError::NoObject(model))?;
        self.project.manifest.objects[index].plugs_laid = Some(laid);
        let old = self.project.manifest.objects[index].clone();
        let mut added = Vec::with_capacity(plugs.len());
        for (number, mesh) in plugs {
            let piece = Piece::sound(Role::Made(PieceRole::Plug(number)), mesh);
            let plug = ObjectId(self.next_id);
            self.next_id += 1;
            added.push(plug);
            let mut state = new_object(plug, &old, &piece);
            state.plug_of = u32::try_from(index).ok();
            let meshes = ModelMeshes {
                source: Arc::new(piece.mesh),
                shell: None,
            };
            let end = self.project.manifest.objects.len();
            self.put_at(end, state, meshes);
        }
        Ok(added)
    }
}

impl Document {
    /// Takes the plugs laid for object `id` off the plate, answering their ids.
    pub(crate) fn take_plugs_of(&mut self, id: ObjectId) -> Vec<ObjectId> {
        let named = (self.index_of(id)).and_then(|index| u32::try_from(index).ok());
        let plugs: Vec<ObjectId> = (self.project.manifest.objects.iter())
            .filter(|object| object.plug_of.is_some() && object.plug_of == named)
            .map(|object| object.id)
            .collect();
        for plug in &plugs {
            if let Some(index) = self.index_of(*plug) {
                self.take_at(index);
            }
        }
        plugs
    }
}
