//! The plugs laid for an object's drain holes, kept as objects of their own (ADR 0313, 0490).

use std::sync::Arc;

use core_edit::ObjectId;
use core_engine::project::{ModelMeshes, PieceRole, PlugsLaid};

use super::{Added, Document, new_object};
use crate::piece::Piece;

impl Document {
    /// Adds `plugs` (plate coordinates) as new objects on `id`'s plate beside those it keeps,
    /// all of them cut for `laid`; answers their ids, or `None` if `id` is not on the plate.
    pub(crate) fn add_plugs(
        &mut self,
        id: ObjectId,
        plugs: Vec<Piece>,
        laid: PlugsLaid,
    ) -> Option<Added> {
        let index = self.index_of(id)?;
        self.project.manifest.objects[index].plugs_laid = Some(laid);
        let old = self.project.manifest.objects[index].clone();
        let mut added = Vec::with_capacity(plugs.len());
        for piece in plugs {
            let plug = ObjectId(self.next_id);
            self.next_id += 1;
            added.push((plug, piece.role));
            let mut state = new_object(plug, &old, &piece);
            state.plug_of = u32::try_from(index).ok();
            let meshes = ModelMeshes {
                source: Arc::new(piece.mesh),
                shell: None,
            };
            let end = self.project.manifest.objects.len();
            self.put_at(end, state, meshes);
        }
        Some(added)
    }

    /// Each plug laid for object `id` by the number of the hole it answers.
    pub(crate) fn plugs_of(&self, id: ObjectId) -> Vec<(usize, ObjectId)> {
        let named = self
            .index_of(id)
            .and_then(|index| u32::try_from(index).ok());
        (self.project.manifest.objects.iter())
            .filter(|object| object.plug_of.is_some() && object.plug_of == named)
            .filter_map(|object| match object.roles.last() {
                Some(PieceRole::Plug(number)) => Some((*number, object.id)),
                _ => None,
            })
            .collect()
    }

    /// Names plug `id` after hole `number`.
    pub(crate) fn renumber_plug(&mut self, id: ObjectId, number: usize) {
        if let Some(index) = self.index_of(id)
            && let Some(last) = self.project.manifest.objects[index].roles.last_mut()
        {
            *last = PieceRole::Plug(number);
        }
    }

    /// Takes the plugs laid for object `id` off the plate, answering their ids.
    pub(crate) fn take_plugs_of(&mut self, id: ObjectId) -> Vec<ObjectId> {
        let named = self
            .index_of(id)
            .and_then(|index| u32::try_from(index).ok());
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
