//! The placing edits as the window carries them out: each made at once, through the same core
//! rules the command line applies them by (ADR 0487).

use core_edit::{Edit, ObjectId, Room};
use printer_profiles::PlateInset;

use crate::arrange::{arrange_plate, clear_the_way, copies_of, lay_out_array, make_room_at};
use crate::panels::Window;
use crate::plate::BuildPlate;

/// Carries out an arrange, a clearing, a copy, a grid or a making of room at once, answering
/// `None`; refused where the window's own button ends in an error.
pub(super) fn start_arrange(window: &mut Window, edit: &Edit) -> Result<Option<ObjectId>, String> {
    let room = match *edit {
        Edit::Arrange {
            low_mm,
            plate_mm,
            clearance_mm,
        } => Room {
            low_mm,
            plate_mm,
            clearance_mm,
        },
        Edit::MakeRoom { room, .. }
        | Edit::ClearTheWay { room }
        | Edit::Copy { room, .. }
        | Edit::Array { room, .. } => room,
        _ => return Ok(None),
    };
    let plate = plate_of(window, &room);
    let scene = &mut window.doc.scene;
    let status = match *edit {
        Edit::MakeRoom {
            ref objects,
            ref among,
            ..
        } => {
            make_room_at(
                scene,
                &plate,
                (objects, among.as_deref()),
                room.clearance_mm,
            );
            return Ok(None);
        }
        Edit::ClearTheWay { .. } => {
            let pairs = window.doc.meeting.pairs(scene);
            clear_the_way(scene, &plate, &pairs, room.clearance_mm)
        }
        Edit::Copy { object, mirror, .. } => {
            copies_of(scene, &plate, &[object], (mirror, room.clearance_mm));
            return Ok(None);
        }
        Edit::Array {
            object,
            columns,
            rows,
            ..
        } => {
            lay_out_array(scene, &plate, object, ((columns, rows), room.clearance_mm));
            return Ok(None);
        }
        _ => arrange_plate(scene, &plate, room.clearance_mm),
    };
    let refused = status.is_error().then(|| status.text());
    window.machine.status = status;
    refused.map_or(Ok(None), Err)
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
