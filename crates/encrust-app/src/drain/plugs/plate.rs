//! The scene as the core's plug laying sees it: what holds the plugs, never the rules (ADR 0490).

use core_document::{ApplyError, PlugsPlate, lay_plugs};
use core_engine::project::{PieceRole, PlugsLaid};
use core_geometry::{Aabb, Mesh, Transform};
use core_plate::{Footprint, PlateArea};

use crate::arrange::footprints_on;
use crate::landing::place;
use crate::scene::{ObjectId, Scene};

impl PlugsPlate for Scene {
    fn plugs_of(&self, model: ObjectId) -> Vec<(usize, ObjectId)> {
        (self.objects().iter())
            .filter(|object| object.plug_of == Some(model))
            .filter_map(|object| match object.name.roles.last() {
                Some(PieceRole::Plug(number)) => Some((*number, object.id)),
                _ => None,
            })
            .collect()
    }

    fn standing_at(&self, model: ObjectId) -> Result<(Transform, Aabb), ApplyError> {
        let object = self.get(model).ok_or(ApplyError::NoObject(model))?;
        let bounds = object.world_bounds().ok_or(ApplyError::NoSurface(model))?;
        Ok((object.transform, bounds))
    }

    fn taken(&self, model: ObjectId, leaving: &[ObjectId]) -> Result<Vec<Footprint>, ApplyError> {
        let object = self.get(model).ok_or(ApplyError::NoObject(model))?;
        Ok(footprints_on(self, object.plate, leaving))
    }

    fn renumber(&mut self, plug: ObjectId, number: usize) {
        if let Some(plug) = self.get_mut(plug)
            && let Some(last) = plug.name.roles.last_mut()
        {
            *last = PieceRole::Plug(number);
        }
    }

    fn take_off(&mut self, plug: ObjectId) -> Vec<ObjectId> {
        self.remove(plug);
        vec![plug]
    }

    fn add(
        &mut self,
        model: ObjectId,
        plugs: Vec<(usize, Mesh)>,
        laid: PlugsLaid,
    ) -> Result<Vec<ObjectId>, ApplyError> {
        let object = self.get_mut(model).ok_or(ApplyError::NoObject(model))?;
        object.plugs_laid = Some(laid);
        let (plate, name) = (object.plate, object.name.clone());
        let mut added = Vec::with_capacity(plugs.len());
        for (number, mesh) in plugs {
            let (id, _) = place(self, plate, name.then(Some(PieceRole::Plug(number))), mesh);
            if let Some(plug) = self.get_mut(id) {
                plug.plug_of = Some(model);
            }
            added.push(id);
        }
        Ok(added)
    }
}

/// Lays the plugs `made` for model `id` as the core does, keeping what `kept` names of those
/// laid for `wanted`, on the usable `area`; answers how many found no room on it.
pub(super) fn replace(
    scene: &mut Scene,
    id: ObjectId,
    (wanted, kept): (&PlugsLaid, &[Option<usize>]),
    made: &[Mesh],
    area: PlateArea,
) -> Result<usize, ApplyError> {
    let selection = scene.selection().to_vec();
    let laid = lay_plugs(scene, id, (wanted, kept), made, Some(area));
    scene.select_many(&selection);
    laid.map(|laid| laid.crowded)
}
