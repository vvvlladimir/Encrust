//! The placing edits as the window carries them out: each made at once, through the same core
//! rules the command line applies them by (ADR 0489).

use core_edit::{Edit, ObjectId, Room};
use printer_profiles::PlateInset;

use crate::arrange::{arrange_plate, clear_the_way_in, copies_of, lay_out_array, make_room_at};
use crate::i18n::tr;
use crate::panels::Window;
use crate::plate::BuildPlate;
use crate::status::Status;

/// Carries out an arrange, a clearing, a copy, a grid or a making of room at once, answering
/// `None`; refused where the command line's edit would be.
pub(super) fn start_arrange(window: &mut Window, edit: &Edit) -> Result<Option<ObjectId>, String> {
    let Some(room) = edit.room() else {
        return Ok(None);
    };
    let plate = plate_of(window, &room);
    let Some(status) = placed(window, &plate, edit, &room) else {
        return Ok(None);
    };
    let refused = status.is_error().then(|| status.text());
    window.machine.status = status;
    refused.map_or(Ok(None), Err)
}

/// What `edit` makes of the window's scene on `plate`: the status to show, if any.
fn placed(window: &mut Window, plate: &BuildPlate, edit: &Edit, room: &Room) -> Option<Status> {
    let scene = &mut window.doc.scene;
    let covers_nothing = || Status::Error(tr!("arrange-no-footprint"));
    match *edit {
        Edit::MakeRoom {
            ref objects,
            ref among,
            ..
        } => make_room_at(scene, plate, (objects, among.as_deref()), room.clearance_mm)
            .err()
            .map(|_| covers_nothing()),
        Edit::ClearTheWay { .. } => {
            let pairs = window.doc.meeting.pairs(scene);
            Some(clear_the_way_in(
                scene,
                plate,
                &pairs,
                (room.clearance_mm, true),
            ))
        }
        Edit::Copy { object, mirror, .. } => {
            let copies = copies_of(scene, plate, &[object], (mirror, room.clearance_mm));
            copies.is_empty().then(covers_nothing)
        }
        Edit::Array {
            object,
            columns,
            rows,
            ..
        } => {
            let grid = ((columns, rows), room.clearance_mm);
            let copies = lay_out_array(scene, plate, object, grid);
            (copies.is_empty() && columns * rows > 1).then(covers_nothing)
        }
        _ => Some(arrange_plate(scene, plate, room.clearance_mm)),
    }
}

/// The window's plate with the usable area `room` names.
fn plate_of(window: &Window, room: &Room) -> BuildPlate {
    BuildPlate {
        x_mm: room.low_mm[0] + room.plate_mm[0],
        y_mm: room.low_mm[1] + room.plate_mm[1],
        inset: PlateInset {
            min_x_mm: room.low_mm[0],
            min_y_mm: room.low_mm[1],
            ..PlateInset::default()
        },
        ..window.doc.plate.clone()
    }
}
