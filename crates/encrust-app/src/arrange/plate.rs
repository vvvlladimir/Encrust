//! The window's scene as the core's placing edits see a plate: only where the models are held
//! and how they move, the rules being `core_document`'s (ADR 0489).

use std::sync::Arc;

use core_document::{ApplyError, PlacingPlate, Standing, meeting_of};
use core_edit::Axis;
use core_geometry::{FastMap, Mesh, Transform, Vec3};

use crate::scene::{ObjectId, Scene, SceneObject};

/// One plate of `scene` at a time, with the meetings Check found where they stand for it.
pub(crate) struct ScenePlate<'s> {
    scene: &'s mut Scene,
    number: u32,
    found: Option<Vec<[ObjectId; 2]>>,
}

impl<'s> ScenePlate<'s> {
    /// The plate of `scene` being edited, its meetings looked for afresh.
    pub(crate) fn active(scene: &'s mut Scene) -> Self {
        let number = scene.active_plate();
        Self::numbered(scene, number)
    }

    /// Plate `number` of `scene`, its meetings looked for afresh.
    pub(crate) fn numbered(scene: &'s mut Scene, number: u32) -> Self {
        Self {
            scene,
            number,
            found: None,
        }
    }

    /// The same plate, taking the pairs Check found as what meets where they stand for it.
    pub(crate) fn meeting_found(self, found: Option<Vec<[ObjectId; 2]>>) -> Self {
        Self { found, ..self }
    }
}

impl PlacingPlate for ScenePlate<'_> {
    fn plates(&self) -> u32 {
        u32::try_from(self.scene.plates().len()).map_or(u32::MAX, |count| count.max(1))
    }

    fn work_on(&mut self, number: u32) {
        self.number = number;
        self.found = None;
    }

    fn plate_of(&self, id: ObjectId) -> Option<u32> {
        self.scene.get(id).map(|object| object.plate)
    }

    fn printable(&self) -> Vec<ObjectId> {
        (self.scene.printable(self.number))
            .map(|object| object.id)
            .collect()
    }

    fn supports(&self, ids: &[ObjectId]) -> Vec<Vec<Arc<Mesh>>> {
        (ids.iter())
            .map(|id| {
                (self.scene.get(*id).into_iter())
                    .flat_map(drawn_supports)
                    .map(Arc::clone)
                    .collect()
            })
            .collect()
    }

    fn standing<'a>(
        &'a self,
        ids: &[ObjectId],
        supports: &'a [Vec<Arc<Mesh>>],
    ) -> Result<Vec<Standing<'a>>, ApplyError> {
        (ids.iter().zip(supports))
            .map(|(id, supports)| {
                let object = self.scene.get(*id).ok_or(ApplyError::NoObject(*id))?;
                Ok(standing_over(object, supports.iter().map(|mesh| &**mesh)))
            })
            .collect()
    }

    fn meeting(&self, ids: &[ObjectId], standing: &[Standing<'_>]) -> Vec<[usize; 2]> {
        let Some(found) = &self.found else {
            return meeting_of(standing);
        };
        let index_of: FastMap<ObjectId, usize> = (ids.iter().enumerate())
            .map(|(index, id)| (*id, index))
            .collect();
        (found.iter())
            .filter_map(|[one, other]| Some([*index_of.get(one)?, *index_of.get(other)?]))
            .collect()
    }

    fn copy_of(&mut self, id: ObjectId, by_mm: Vec3) -> Result<ObjectId, ApplyError> {
        self.scene
            .duplicate(id, by_mm)
            .ok_or(ApplyError::NoObject(id))
    }

    fn mirror(&mut self, id: ObjectId, axis: Axis) -> Result<(), ApplyError> {
        match self.scene.mirror(id, axis) {
            true => Ok(()),
            false => Err(ApplyError::NoObject(id)),
        }
    }

    fn stand(&mut self, ids: &[ObjectId], transforms: &[Transform]) -> Result<(), ApplyError> {
        for (id, transform) in ids.iter().zip(transforms) {
            let object = self.scene.get_mut(*id).ok_or(ApplyError::NoObject(*id))?;
            object.transform = *transform;
        }
        Ok(())
    }
}

/// `object` with its supports and raft as last drawn, as packing sees it.
pub(crate) fn standing_of(object: &SceneObject) -> Standing<'_> {
    standing_over(object, drawn_supports(object).map(|mesh| &**mesh))
}

/// The supports and raft of `object` as last drawn.
fn drawn_supports(object: &SceneObject) -> impl Iterator<Item = &Arc<Mesh>> {
    object.supports.drawn_every().map(|group| &group.mesh)
}

/// `object` as it stands over `supports`.
fn standing_over<'a>(
    object: &'a SceneObject,
    supports: impl Iterator<Item = &'a Mesh>,
) -> Standing<'a> {
    Standing {
        mesh: &object.mesh,
        transform: object.transform,
        supports: supports.collect(),
        moved: Transform::default(),
    }
}
