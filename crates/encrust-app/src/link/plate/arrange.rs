//! The placing edits as the window carries them out: each made at once, by the core call the
//! command line applies them by, on the scene (ADR 0489).

use core_document::place_by;
use core_edit::{Edit, ObjectId};

use crate::arrange::{ScenePlate, refused, status_of};
use crate::panels::Window;

/// Carries out an arrange, a clearing, a copy, a grid or a making of room at once, answering
/// `None`; refused where the command line's edit is.
pub(super) fn start_arrange(window: &mut Window, edit: &Edit) -> Result<Option<ObjectId>, String> {
    let doc = &mut *window.doc;
    let found = doc.meeting.found(&doc.scene);
    let mut on = ScenePlate::active(&mut doc.scene).meeting_found(found);
    let Some(placed) = place_by(&mut on, edit) else {
        return Ok(None);
    };
    match placed {
        Ok(placed) => {
            let says = matches!(
                edit,
                Edit::Arrange { .. } | Edit::ClearTheWay { .. } | Edit::OntoThePlate { .. }
            );
            if says {
                window.machine.status = status_of(&placed);
            }
            Ok(None)
        }
        Err(error) => {
            let said = error.to_string();
            window.machine.status = refused(error);
            Err(said)
        }
    }
}
