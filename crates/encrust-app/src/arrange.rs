use core_document::{Spread, Standing, footprint_of, make_room, spread, standing_rect};
use core_geometry::{Scalar, Transform, Vec2, Vec3};
use core_plate::{ArrangeSettings, Footprint, in_the_way};

use crate::i18n::tr;
use crate::plate::{BuildPlate, astray_now, astray_on};
use crate::scene::{ObjectId, Scene, SceneObject};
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
    for (id, transform) in ids.iter().zip(&spread.transforms) {
        if let Some(object) = scene.get_mut(*id) {
            object.transform = *transform;
        }
    }
    let status = match spread.arranged.left_out.len() {
        0 => Status::Info(tr!("arrange-done", count = spread.arranged.placed.len())),
        short => Status::Info(tr!("arrange-short", count = short)),
    };
    (status, spread.turned)
}

/// Moves only the models past the usable area and one of each pair of `meeting`, the least it
/// takes, turned where no slide fits; with no room left, packs the plate (ADR 0418, 0486).
pub fn clear_the_way(
    scene: &mut Scene,
    plate: &BuildPlate,
    meeting: &[[ObjectId; 2]],
    clearance_mm: Scalar,
) -> Status {
    let settings = settings(clearance_mm);
    let ids = printable(scene);
    let index_of = |id: ObjectId| ids.iter().position(|owner| *owner == id);
    let astray: Vec<usize> = match plate.name {
        Some(_) => (astray_now(scene, plate).iter())
            .filter_map(|one| index_of(one.id))
            .collect(),
        None => Vec::new(),
    };
    let meeting: Vec<[usize; 2]> = meeting
        .iter()
        .filter_map(|&[one, other]| Some([index_of(one)?, index_of(other)?]))
        .collect();
    let covers: Vec<Scalar> = (ids.iter())
        .map(|id| {
            let rect = (scene.get(*id)).and_then(|object| standing_rect(&standing_of(object)));
            rect.map_or(0.0, |rect| rect.area_mm2())
        })
        .collect();
    let moving = in_the_way(&covers, &astray, &meeting);
    let Ok(room) = room_for(scene, &ids, &moving, plate, &settings) else {
        return Status::Error(tr!("arrange-no-footprint"));
    };
    if !room.arranged.left_out.is_empty() {
        let (status, turned) = pack(scene, plate, &settings);
        return noting_turns(status, turned);
    }
    moved_by(scene, &ids, &room);
    noting_turns(
        Status::Info(tr!("arrange-cleared", count = room.arranged.placed.len())),
        room.turned,
    )
}

/// Stands each of `moving` where it is if clear, else on the free place nearest it, the rest
/// left (ADR 0486); answers a line for what moved and one for what turned, where any did.
pub fn make_room_for(scene: &mut Scene, plate: &BuildPlate, moving: &[ObjectId]) -> Vec<String> {
    let moved = make_room_on(scene, plate, scene.active_plate(), moving);
    moved_lines(moved)
}

/// A copy of each of `ids` one footprint to its right, the clearance apart, not yet made room
/// for: [`make_room_for`] does that once the copies are as they will stand.
pub fn copies_beside(scene: &mut Scene, ids: &[ObjectId]) -> Vec<ObjectId> {
    (ids.iter())
        .filter_map(|id| {
            let bounds = scene.get(*id)?.world_bounds()?;
            let width_mm = bounds.maxs.x - bounds.mins.x;
            scene.duplicate(*id, Vec3::new(width_mm + clearance_mm(), 0.0, 0.0))
        })
        .collect()
}

/// Brings what each plate of `scene` stands past `plate` back onto it, each to the free place
/// nearest it, the rest left where they stand (#295); answers as [`make_room_for`] does.
pub fn onto_the_plate(scene: &mut Scene, plate: &BuildPlate) -> Vec<String> {
    let mut moved = (0, 0);
    for number in 0..scene.plates().len() as u32 {
        let astray: Vec<ObjectId> = (astray_on(scene, plate, number).iter())
            .map(|one| one.id)
            .collect();
        if !astray.is_empty() {
            let (slid, turned) = make_room_on(scene, plate, number, &astray);
            moved = (moved.0 + slid, moved.1 + turned);
        }
    }
    moved_lines(moved)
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
    plate: &BuildPlate,
    number: u32,
    moving: &[ObjectId],
) -> (usize, usize) {
    let ids: Vec<ObjectId> = scene.printable(number).map(|object| object.id).collect();
    let moving: Vec<usize> = (moving.iter())
        .filter_map(|id| ids.iter().position(|owner| owner == id))
        .collect();
    let Ok(room) = room_for(scene, &ids, &moving, plate, &settings(clearance_mm())) else {
        return (0, 0);
    };
    moved_by(scene, &ids, &room);
    let moved = (room.arranged.placed.iter())
        .filter(|placed| placed.offset_mm != Vec2::ZERO)
        .count();
    (moved, room.turned)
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
) -> Result<Spread, core_document::NoFootprint> {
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

/// Moves each of `ids` as `room` placed it, on the plate or set aside past it.
fn moved_by(scene: &mut Scene, ids: &[ObjectId], room: &Spread) {
    for placed in room.arranged.placed.iter().chain(&room.arranged.aside) {
        if let Some(object) = scene.get_mut(ids[placed.index]) {
            object.transform = room.transforms[placed.index];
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
