//! The placing edits carried out on a document, by the logic of [`super::placing`].

use std::sync::Arc;

use core_edit::{Axis, Edit, ObjectId};
use core_geometry::{Mesh, Transform, Vec3};
use core_volume::Cancel;

use super::meeting_of;
use super::placing::{Placed, PlacingPlate, place_by};
use crate::apply::{Applied, Report, apply};
use crate::arrange::{Standing, standing_of, supports_of};
use crate::document::Document;
use crate::error::ApplyError;
use crate::piece::Role;
use crate::placement::moved;
use crate::supports::stand_at;

/// A document's plate as the placing edits see it.
struct DocumentPlate<'d, 'c> {
    document: &'d mut Document,
    plate: u32,
    cancel: Cancel<'c>,
}

impl PlacingPlate for DocumentPlate<'_, '_> {
    fn plates(&self) -> u32 {
        self.document.plate_count()
    }

    fn work_on(&mut self, number: u32) {
        self.plate = number;
    }

    fn plate_of(&self, id: ObjectId) -> Option<u32> {
        self.document.object(id).map(|(state, _)| state.plate)
    }

    fn printable(&self) -> Vec<ObjectId> {
        self.document.printable_on(self.plate)
    }

    fn supports(&self, ids: &[ObjectId]) -> Vec<Vec<Arc<Mesh>>> {
        supports_of(self.document, ids)
    }

    fn standing<'a>(
        &'a self,
        ids: &[ObjectId],
        supports: &'a [Vec<Arc<Mesh>>],
    ) -> Result<Vec<Standing<'a>>, ApplyError> {
        standing_of(self.document, ids, supports)
    }

    fn meeting(&self, _: &[ObjectId], standing: &[Standing<'_>]) -> Vec<[usize; 2]> {
        meeting_of(standing)
    }

    fn copy_of(&mut self, id: ObjectId, by_mm: Vec3) -> Result<ObjectId, ApplyError> {
        (self.document)
            .copy_after(id, |state| {
                state.transform = moved(state.transform, by_mm);
                state.plug_of = None;
            })
            .ok_or(ApplyError::NoObject(id))
    }

    fn mirror(&mut self, id: ObjectId, axis: Axis) -> Result<(), ApplyError> {
        let edit = Edit::Mirror { object: id, axis };
        apply(self.document, &edit, self.cancel).map(|_| ())
    }

    fn stand(&mut self, ids: &[ObjectId], transforms: &[Transform]) -> Result<(), ApplyError> {
        for (id, transform) in ids.iter().zip(transforms) {
            stand_at(self.document, *id, *transform, self.cancel)?;
        }
        Ok(())
    }
}

/// Carries out placing `edit` on the active plate of `document`, all or none.
pub(crate) fn apply_placing(
    document: &mut Document,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let mut draft = document.clone();
    let plate = draft.active_plate();
    let mut on = DocumentPlate {
        document: &mut draft,
        plate,
        cancel,
    };
    let placed = place_by(&mut on, edit).ok_or(ApplyError::NoObject(
        edit.object().unwrap_or(ObjectId::UNSET),
    ))??;
    *document = draft;
    Ok(applied(edit, placed))
}

/// What `edit` reports of having `placed` what it did.
fn applied(edit: &Edit, placed: Placed) -> Applied {
    let report = match edit {
        Edit::Arrange { .. } => Report::Arranged {
            placed: placed.placed,
            left_out: placed.left_out,
        },
        _ => Report::MadeRoom {
            moved: placed.moved,
            turned: placed.turned,
            packed: placed.packed,
            left_out: placed.left_out,
        },
    };
    Applied {
        removed: Vec::new(),
        added: (placed.added.into_iter())
            .map(|copy| (copy, Role::Copy))
            .collect(),
        report,
    }
}
