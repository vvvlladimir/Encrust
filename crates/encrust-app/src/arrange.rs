//! The window's placing buttons: each a core placing edit on the scene, answered as a status
//! (ADR 0418, 0488, 0489).

use core_document::{
    ApplyError, Placed, arrange_on, array_on, clear_the_way_on, copy_on, footprint_of,
    make_room_on, onto_the_plate as bring_back,
};
use core_edit::Room;
use core_geometry::Scalar;
use core_plate::{ArrangeSettings, Footprint};

use crate::i18n::tr;
use crate::plate::BuildPlate;
use crate::scene::{Axis, ObjectId, Scene};
use crate::status::Status;

mod plate;

pub(crate) use plate::ScenePlate;
use plate::standing_of;

/// Spreads everything visible over the plate with its supports and raft as last built, a model
/// no slide fits turned the least that does, and says what would not fit.
pub fn arrange_plate(scene: &mut Scene, plate: &BuildPlate, clearance_mm: Scalar) -> Status {
    if scene.printable(scene.active_plate()).next().is_none() {
        return Status::Info(tr!("arrange-nothing"));
    }
    let placed = arrange_on(
        &mut ScenePlate::active(scene),
        &room_of(plate, clearance_mm),
    );
    placed.map_or_else(refused, |placed| {
        noting_turns(packed_status(&placed), placed.turned)
    })
}

/// Moves only the models past the usable area and one of each pair `meeting`, Check's where it
/// has them, the least it takes; with no room left, packs the plate (ADR 0418, 0488).
pub fn clear_the_way(
    scene: &mut Scene,
    plate: &BuildPlate,
    meeting: Option<Vec<[ObjectId; 2]>>,
    clearance_mm: Scalar,
) -> Status {
    let mut on = ScenePlate::active(scene).meeting_found(meeting);
    // Without a printer named the plate is only a stand-in, so nothing is astray of it.
    let astray_counts = plate.name.is_some();
    let room = room_of(plate, clearance_mm);
    clear_the_way_on(&mut on, &room, astray_counts)
        .map_or_else(refused, |placed| status_of(&placed))
}

/// What a clearing or packing of the plate says: what moved or found no room, and what turned.
pub(crate) fn status_of(placed: &Placed) -> Status {
    let status = match placed.packed {
        false => Status::Info(tr!("arrange-cleared", count = placed.moved)),
        true => packed_status(placed),
    };
    noting_turns(status, placed.turned)
}

/// What a packing of the plate says: how many it placed, or how many found no room.
fn packed_status(placed: &Placed) -> Status {
    match placed.left_out.len() {
        0 => Status::Info(tr!("arrange-done", count = placed.placed)),
        short => Status::Info(tr!("arrange-short", count = short)),
    }
}

/// Stands each of `moving` where it is if clear, else on the free place nearest it, the rest
/// left (ADR 0488); answers a line for what moved and one for what turned, where any did.
pub fn make_room_for(
    scene: &mut Scene,
    plate: &BuildPlate,
    moving: &[ObjectId],
) -> Result<Vec<String>, Status> {
    let room = room_of(plate, clearance_mm());
    let placed = make_room_on(&mut ScenePlate::active(scene), (moving, &[]), &room);
    placed.map(|placed| moved_lines(&placed)).map_err(refused)
}

/// A copy of each of `ids` beside it, mirrored where asked, then on the free room nearest,
/// `clearance_mm` apart: Duplicate and mirrored copy, as `Edit::Copy` makes them (ADR 0489).
pub fn copies_of(
    scene: &mut Scene,
    plate: &BuildPlate,
    ids: &[ObjectId],
    (mirror, clearance_mm): (Option<Axis>, Scalar),
) -> Result<Vec<ObjectId>, Status> {
    let room = room_of(plate, clearance_mm);
    let mut on = ScenePlate::active(scene);
    let mut copies = Vec::new();
    for id in ids {
        let placed = copy_on(&mut on, *id, mirror, &room).map_err(refused)?;
        copies.extend(placed.added);
    }
    Ok(copies)
}

/// Lays `columns` by `rows` cells of model `id` with its supports, the model in the first,
/// `clearance_mm` apart at least, as `Edit::Array` does (ADR 0488, 0489).
pub fn lay_out_array(
    scene: &mut Scene,
    plate: &BuildPlate,
    id: ObjectId,
    (grid, clearance_mm): ((usize, usize), Scalar),
) -> Result<Vec<ObjectId>, Status> {
    let room = room_of(plate, clearance_mm);
    let placed = array_on(&mut ScenePlate::active(scene), id, grid, &room);
    placed.map(|placed| placed.added).map_err(refused)
}

/// Brings what each plate of `scene` stands past `plate` back onto it, each to the free place
/// nearest it, the rest left where they stand (#295); answers as [`make_room_for`] does.
pub fn onto_the_plate(scene: &mut Scene, plate: &BuildPlate) -> Result<Vec<String>, Status> {
    let room = room_of(plate, clearance_mm());
    let placed = bring_back(&mut ScenePlate::active(scene), &room);
    placed.map(|placed| moved_lines(&placed)).map_err(refused)
}

/// A line for how many models moved and one for how many turned, where any did.
fn moved_lines(placed: &Placed) -> Vec<String> {
    let moved = (placed.moved > 0).then(|| tr!("arrange-cleared", count = placed.moved));
    let turned = (placed.turned > 0).then(|| tr!("arrange-turned", count = placed.turned));
    moved.into_iter().chain(turned).collect()
}

/// What the window says of a placing the core refused with `error`.
pub(crate) fn refused(error: ApplyError) -> Status {
    match error {
        ApplyError::NoFootprint(_) | ApplyError::NoSurface(_) => {
            Status::Error(tr!("arrange-no-footprint"))
        }
        error => Status::Error(tr!("arrange-failed", reason = error.to_string())),
    }
}

/// The usable area of `plate`, models `clearance_mm` apart.
pub(crate) fn room_of(plate: &BuildPlate, clearance_mm: Scalar) -> Room {
    let (low_mm, high_mm) = plate.usable_area();
    Room {
        low_mm: low_mm.to_array(),
        plate_mm: (high_mm - low_mm).to_array(),
        clearance_mm,
    }
}

/// What the models on plate `number` cover with their supports and rafts, as packing sees it;
/// a model that covers nothing is left out.
pub(crate) fn footprints_on(scene: &Scene, number: u32) -> Vec<Footprint> {
    let cell_mm = ArrangeSettings::default().cell_mm;
    (scene.printable(number))
        .filter_map(|object| footprint_of(&standing_of(object), cell_mm))
        .collect()
}

/// How far apart the window keeps models it moves or lays out, mm: the command line's too.
pub fn clearance_mm() -> Scalar {
    core_edit::defaults::arrange_clearance_mm()
}

/// `status` with a line saying how many models were turned to fit, where any were.
fn noting_turns(status: Status, turned: usize) -> Status {
    if turned == 0 {
        return status;
    }
    let note = tr!("arrange-turned", count = turned);
    match status {
        Status::Info(said) => Status::Noted(said, vec![note]),
        Status::Noted(said, mut notes) => {
            notes.push(note);
            Status::Noted(said, notes)
        }
        other => other,
    }
}

#[cfg(test)]
mod tests;
