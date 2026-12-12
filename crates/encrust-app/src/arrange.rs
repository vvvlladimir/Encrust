use core_document::{
    NoFootprint, Spread, Standing, astray_of, beside_mm, clear_the_way as core_clear, footprint_of,
    make_room, spread,
};
use core_geometry::{Scalar, Transform};
use core_plate::{ArrangeSettings, Footprint};

use crate::i18n::tr;
use crate::plate::BuildPlate;
use crate::scene::{Axis, ObjectId, Scene, SceneObject};
use crate::status::Status;

mod array;

pub use array::lay_out_array;

/// Spreads everything visible over the plate with its supports and raft as last built, a model
/// no slide fits turned the least that does, and says what would not fit.
pub fn arrange_plate(scene: &mut Scene, plate: &BuildPlate, clearance_mm: Scalar) -> Status {
    let (status, turned) = pack(scene, plate, &settings(clearance_mm));
    noting_turns(status, turned)
}

/// Packs every visible model over the plate and says how many it turned.
fn pack(scene: &mut Scene, plate: &BuildPlate, settings: &ArrangeSettings) -> (Status, usize) {
    let ids = printable(scene);
    if ids.is_empty() {
        return (Status::Info(tr!("arrange-nothing")), 0);
    }
    let mut standing: Vec<_> = (ids.iter())
        .filter_map(|id| scene.get(*id))
        .map(standing_of)
        .collect();
    let Ok(spread) = spread(&mut standing, plate.plate_area(), settings) else {
        return (Status::Error(tr!("arrange-no-footprint")), 0);
    };
    drop(standing);
    moved_by(scene, &ids, &spread);
    (packed_status(&spread), spread.turned)
}

/// What a packing of the plate says: how many it placed, or how many found no room.
fn packed_status(spread: &Spread) -> Status {
    match spread.arranged.left_out.len() {
        0 => Status::Info(tr!("arrange-done", count = spread.arranged.placed.len())),
        short => Status::Info(tr!("arrange-short", count = short)),
    }
}

/// Moves only the models past the usable area and one of each pair of `meeting`, the least it
/// takes, turned where no slide fits; with no room left, packs the plate (ADR 0418, 0488).
pub fn clear_the_way(
    scene: &mut Scene,
    plate: &BuildPlate,
    meeting: &[[ObjectId; 2]],
    clearance_mm: Scalar,
) -> Status {
    // Without a printer named the plate is only a stand-in, so nothing is astray of it.
    clear_the_way_in(scene, plate, meeting, (clearance_mm, plate.name.is_some()))
}

/// [`clear_the_way`] moving what stands past `plate` only where `astray_counts`, as
/// `Edit::ClearTheWay` always does in the room it names.
pub fn clear_the_way_in(
    scene: &mut Scene,
    plate: &BuildPlate,
    meeting: &[[ObjectId; 2]],
    (clearance_mm, astray_counts): (Scalar, bool),
) -> Status {
    let ids = printable(scene);
    let index_of = |id: ObjectId| ids.iter().position(|owner| *owner == id);
    let meeting: Vec<[usize; 2]> = meeting
        .iter()
        .filter_map(|&[one, other]| Some([index_of(one)?, index_of(other)?]))
        .collect();
    let mut standing: Vec<_> = (ids.iter())
        .filter_map(|id| scene.get(*id))
        .map(standing_of)
        .collect();
    let area = plate.plate_area();
    let astray = match astray_counts {
        true => astray_of(&standing, area),
        false => Vec::new(),
    };
    let settings = settings(clearance_mm);
    let Ok(cleared) = core_clear(&mut standing, (&astray, &meeting), area, &settings) else {
        return Status::Error(tr!("arrange-no-footprint"));
    };
    drop(standing);
    moved_by(scene, &ids, &cleared.spread);
    let status = match cleared.packed {
        false => Status::Info(tr!("arrange-cleared", count = cleared.spread.moved())),
        true => packed_status(&cleared.spread),
    };
    noting_turns(status, cleared.spread.turned)
}

/// Stands each of `moving` where it is if clear, else on the free place nearest it, the rest
/// left (ADR 0488); answers a line for what moved and one for what turned, where any did.
pub fn make_room_for(scene: &mut Scene, plate: &BuildPlate, moving: &[ObjectId]) -> Vec<String> {
    make_room_at(scene, plate, (moving, None), clearance_mm()).unwrap_or_default()
}

/// [`make_room_for`] keeping `clearance_mm` apart, among `among` alone where given, as
/// `Edit::MakeRoom` asks; refused where a model covers nothing.
pub fn make_room_at(
    scene: &mut Scene,
    plate: &BuildPlate,
    moving: (&[ObjectId], Option<&[ObjectId]>),
    clearance_mm: Scalar,
) -> Result<Vec<String>, NoFootprint> {
    let moved = make_room_on(scene, (plate, scene.active_plate()), moving, clearance_mm)?;
    Ok(moved_lines(moved))
}

/// A copy of each of `ids` beside it, mirrored where asked, then on the free room nearest,
/// `clearance_mm` apart: Duplicate and mirrored copy, as `Edit::Copy` makes them (ADR 0489).
pub fn copies_of(
    scene: &mut Scene,
    plate: &BuildPlate,
    ids: &[ObjectId],
    (mirror, clearance_mm): (Option<Axis>, Scalar),
) -> Vec<ObjectId> {
    let copies: Vec<ObjectId> = (ids.iter())
        .filter_map(|id| {
            let by_mm = beside_mm(&standing_of(scene.get(*id)?), clearance_mm)?;
            scene.duplicate(*id, by_mm)
        })
        .collect();
    if let Some(axis) = mirror {
        for copy in &copies {
            scene.mirror(*copy, axis);
        }
    }
    let _ = make_room_at(scene, plate, (&copies, None), clearance_mm);
    copies
}

/// Brings what each plate of `scene` stands past `plate` back onto it, each to the free place
/// nearest it, the rest left where they stand (#295); answers as [`make_room_for`] does.
pub fn onto_the_plate(scene: &mut Scene, plate: &BuildPlate) -> Vec<String> {
    let mut moved = (0, 0);
    for number in 0..scene.plates().len() as u32 {
        let astray = astray_ids(scene, plate, number);
        if !astray.is_empty() {
            let moving = (&astray[..], None);
            let made = make_room_on(scene, (plate, number), moving, clearance_mm());
            let (slid, turned) = made.unwrap_or_default();
            moved = (moved.0 + slid, moved.1 + turned);
        }
    }
    moved_lines(moved)
}

/// The models of plate `number` whose model, supports or raft reach past the usable area of
/// `plate`, as `core_document::astray_ids` finds them for the command line.
fn astray_ids(scene: &Scene, plate: &BuildPlate, number: u32) -> Vec<ObjectId> {
    let objects: Vec<&SceneObject> = scene.printable(number).collect();
    let standing: Vec<_> = objects.iter().map(|object| standing_of(object)).collect();
    (astray_of(&standing, plate.plate_area()).into_iter())
        .map(|index| objects[index].id)
        .collect()
}

/// A line for how many models moved and one for how many turned, where any did.
fn moved_lines((moved, turned): (usize, usize)) -> Vec<String> {
    let moved = (moved > 0).then(|| tr!("arrange-cleared", count = moved));
    let turned = (turned > 0).then(|| tr!("arrange-turned", count = turned));
    moved.into_iter().chain(turned).collect()
}

/// [`make_room_for`] among the models of plate `number`: how many moved, how many turned.
fn make_room_on(
    scene: &mut Scene,
    (plate, number): (&BuildPlate, u32),
    (moving, among): (&[ObjectId], Option<&[ObjectId]>),
    clearance_mm: Scalar,
) -> Result<(usize, usize), NoFootprint> {
    let on_plate =
        |id: &ObjectId| among.is_none_or(|among| among.contains(id) || moving.contains(id));
    let ids: Vec<ObjectId> = (scene.printable(number))
        .map(|object| object.id)
        .filter(on_plate)
        .collect();
    let moving: Vec<usize> = (moving.iter())
        .filter_map(|id| ids.iter().position(|owner| owner == id))
        .collect();
    let room = room_for(scene, &ids, &moving, plate, &settings(clearance_mm))?;
    moved_by(scene, &ids, &room);
    Ok((room.moved(), room.turned))
}

/// Every printable object of the active plate.
fn printable(scene: &Scene) -> Vec<ObjectId> {
    (scene.printable(scene.active_plate()))
        .map(|object| object.id)
        .collect()
}

/// Where `moving`, indices into `ids`, go with the rest of `ids` left standing.
fn room_for(
    scene: &Scene,
    ids: &[ObjectId],
    moving: &[usize],
    plate: &BuildPlate,
    settings: &ArrangeSettings,
) -> Result<Spread, NoFootprint> {
    let mut standing: Vec<_> = (ids.iter())
        .filter_map(|id| scene.get(*id))
        .map(standing_of)
        .collect();
    make_room(&mut standing, moving, plate.plate_area(), settings)
}

/// What the models on plate `number` cover with their supports and rafts, as packing sees it;
/// a model that covers nothing is left out.
pub(crate) fn footprints_on(scene: &Scene, number: u32) -> Vec<Footprint> {
    let cell_mm = ArrangeSettings::default().cell_mm;
    (scene.printable(number))
        .filter_map(|object| footprint_of(&standing_of(object), cell_mm))
        .collect()
}

/// `object` with its supports and raft as last drawn.
fn standing_of(object: &SceneObject) -> Standing<'_> {
    Standing {
        mesh: &object.mesh,
        transform: object.transform,
        supports: (object.supports.drawn_every())
            .map(|group| &*group.mesh)
            .collect(),
        moved: Transform::default(),
    }
}

/// Stands each of `ids` where `room` puts it, on the plate or set aside past it.
fn moved_by(scene: &mut Scene, ids: &[ObjectId], room: &Spread) {
    for (id, transform) in ids.iter().zip(&room.transforms) {
        if let Some(object) = scene.get_mut(*id) {
            object.transform = *transform;
        }
    }
}

/// How far apart the window keeps models it moves or lays out, mm: the command line's too.
pub fn clearance_mm() -> Scalar {
    core_edit::defaults::arrange_clearance_mm()
}

fn settings(clearance_mm: Scalar) -> ArrangeSettings {
    ArrangeSettings {
        clearance_mm,
        ..ArrangeSettings::default()
    }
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
