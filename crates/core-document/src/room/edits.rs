//! The placing edits carried out on a document by the rules of [`super`].

use core_edit::{Axis, Edit, ObjectId, Room};
use core_geometry::Vec2;
use core_volume::Cancel;

use super::{area_of, array_cells, astray_of, beside_mm, clear_the_way, meeting_of, packing_of};
use crate::apply::{Applied, Report, apply};
use crate::arrange::{NoFootprint, Spread, make_room, no_footprint, standing_of, supports_of};
use crate::document::Document;
use crate::error::ApplyError;
use crate::piece::Role;
use crate::placement::moved;
use crate::supports::stand_at;

/// The printable objects whose model, supports or raft reach past the usable area of `room`:
/// what a printer change brings back onto the plate.
pub fn astray_ids(document: &Document, room: &Room) -> Result<Vec<ObjectId>, ApplyError> {
    let ids = document.printable();
    let supports = supports_of(document, &ids);
    let standing = standing_of(document, &ids, &supports)?;
    let astray = astray_of(&standing, area_of(room));
    Ok(astray.into_iter().map(|index| ids[index]).collect())
}

/// Stands each of `objects` on the free room nearest it, the rest of the plate staying.
pub(crate) fn apply_make_room(
    document: &mut Document,
    (objects, among): (&[ObjectId], Option<&[ObjectId]>),
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let report = made_room(document, (objects, among), room, cancel)?;
    Ok(placed_only(report))
}

/// Moves only what stands past `room` or meets another, else packs the plate.
pub(crate) fn apply_clear_the_way(
    document: &mut Document,
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let ids = document.printable();
    let supports = supports_of(document, &ids);
    let mut standing = standing_of(document, &ids, &supports)?;
    let area = area_of(room);
    let in_the_way = (astray_of(&standing, area), meeting_of(&standing));
    let cleared = clear_the_way(
        &mut standing,
        (&in_the_way.0, &in_the_way.1),
        area,
        &packing_of(room),
    )
    .map_err(|NoFootprint(index)| no_footprint(&ids, index))?;
    drop(standing);
    let report = stood(document, &ids, &cleared.spread, cleared.packed, cancel)?;
    Ok(placed_only(report))
}

/// Puts a copy of `object` beside it, mirrored across `mirror` where asked, then on the free
/// room nearest.
pub(crate) fn apply_copy(
    document: &mut Document,
    object: ObjectId,
    mirror: Option<Axis>,
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let supports = supports_of(document, &[object]);
    let standing = standing_of(document, &[object], &supports)?;
    let by_mm = (standing.first())
        .and_then(|one| beside_mm(one, room.clearance_mm))
        .ok_or(ApplyError::NoSurface(object))?;
    let copy = copied(document, object, by_mm)?;
    if let Some(axis) = mirror {
        apply(document, &Edit::Mirror { object: copy, axis }, cancel)?;
    }
    let report = made_room(document, (&[copy], None), room, cancel)?;
    Ok(Applied {
        removed: Vec::new(),
        added: vec![(copy, Role::Copy)],
        report,
    })
}

/// Lays `columns` by `rows` cells of `object`, it in the first, the copies then on the free
/// room nearest their cells.
pub(crate) fn apply_array(
    document: &mut Document,
    object: ObjectId,
    grid: (usize, usize),
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let alone = document.printable() == [object];
    let supports = supports_of(document, &[object]);
    let standing = standing_of(document, &[object], &supports)?;
    let cells = (standing.first())
        .and_then(|one| array_cells(one, grid, area_of(room), room.clearance_mm, alone))
        .ok_or(ApplyError::NoSurface(object))?;
    let transform = standing.first().map(|one| one.transform);
    drop(standing);
    if let Some(transform) = transform.filter(|_| cells.first_mm != Vec2::ZERO) {
        stand_at(
            document,
            object,
            moved(transform, cells.first_mm.extend(0.0)),
            cancel,
        )?;
    }
    let copies = (cells.copies_mm.iter())
        .map(|by_mm| copied(document, object, *by_mm))
        .collect::<Result<Vec<_>, _>>()?;
    let report = made_room(document, (&copies, None), room, cancel)?;
    Ok(Applied {
        removed: Vec::new(),
        added: copies.into_iter().map(|copy| (copy, Role::Copy)).collect(),
        report,
    })
}

/// A copy of `object` `by_mm` from it, right after it, a plug of nothing.
fn copied(
    document: &mut Document,
    object: ObjectId,
    by_mm: core_geometry::Vec3,
) -> Result<ObjectId, ApplyError> {
    document
        .copy_after(object, |state| {
            state.transform = moved(state.transform, by_mm);
            state.plug_of = None;
        })
        .ok_or(ApplyError::NoObject(object))
}

/// [`apply_make_room`]'s work among `among` and `objects`, every object where `among` is
/// unset, answering what moved.
fn made_room(
    document: &mut Document,
    (objects, among): (&[ObjectId], Option<&[ObjectId]>),
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Report, ApplyError> {
    let on_plate =
        |id: &ObjectId| among.is_none_or(|among| among.contains(id) || objects.contains(id));
    let ids: Vec<ObjectId> = document.printable().into_iter().filter(on_plate).collect();
    let moving: Vec<usize> = (objects.iter())
        .filter_map(|id| ids.iter().position(|one| one == id))
        .collect();
    let supports = supports_of(document, &ids);
    let mut standing = standing_of(document, &ids, &supports)?;
    let spread = make_room(&mut standing, &moving, area_of(room), &packing_of(room))
        .map_err(|NoFootprint(index)| no_footprint(&ids, index))?;
    drop(standing);
    stood(document, &ids, &spread, false, cancel)
}

/// Stands each of `ids` as `spread` places it, all or none, and says what moved.
fn stood(
    document: &mut Document,
    ids: &[ObjectId],
    spread: &Spread,
    packed: bool,
    cancel: Cancel<'_>,
) -> Result<Report, ApplyError> {
    let mut moved_to = document.clone();
    for (id, transform) in ids.iter().zip(&spread.transforms) {
        stand_at(&mut moved_to, *id, *transform, cancel)?;
    }
    *document = moved_to;
    Ok(Report::MadeRoom {
        moved: spread.moved(),
        turned: spread.turned,
        packed,
        left_out: (spread.arranged.left_out.iter())
            .map(|index| ids[*index])
            .collect(),
    })
}

fn placed_only(report: Report) -> Applied {
    Applied {
        removed: Vec::new(),
        added: Vec::new(),
        report,
    }
}
