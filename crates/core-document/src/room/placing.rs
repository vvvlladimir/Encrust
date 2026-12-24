//! The placing edits carried out by one logic on any plate that holds models: the document's
//! for the command line and the agents, the scene's for the window (ADR 0489).

use std::sync::Arc;

use core_edit::{Axis, Edit, ObjectId, Room, ranges};
use core_geometry::{FastMap, FastSet, Mesh, Transform, Vec2, Vec3};
use core_plate::PlateArea;

use super::{area_of, array_cells, astray_of, beside_mm, clear_the_way, packing_of};
use crate::arrange::{
    NoFootprint, Spread, Standing, make_room, no_footprint, spread, standing_rect,
};
use crate::error::ApplyError;
use crate::placement::moved;

/// A plate the placing edits work on, one of its plates at a time: what holds the models and
/// carries out the moves, never the rules, which are this module's.
pub trait PlacingPlate {
    /// How many plates it holds, one at least.
    fn plates(&self) -> u32;
    /// Makes plate `number` the one what follows works on.
    fn work_on(&mut self, number: u32);
    /// The plate `id` stands on, `None` where it is not held.
    fn plate_of(&self, id: ObjectId) -> Option<u32>;
    /// The printable objects of the plate worked on, in plate order.
    fn printable(&self) -> Vec<ObjectId>;
    /// The supports and raft standing under each of `ids`, as last built.
    fn supports(&self, ids: &[ObjectId]) -> Vec<Vec<Arc<Mesh>>>;
    /// Each of `ids` as it stands over `supports`, those [`Self::supports`] gave.
    fn standing<'a>(
        &'a self,
        ids: &[ObjectId],
        supports: &'a [Vec<Arc<Mesh>>],
    ) -> Result<Vec<Standing<'a>>, ApplyError>;
    /// Each pair of `standing`, by index, that meets as Check reads it.
    fn meeting(&self, ids: &[ObjectId], standing: &[Standing<'_>]) -> Vec<[usize; 2]>;
    /// A copy of `id` moved `by_mm` from it, a plug of nothing.
    fn copy_of(&mut self, id: ObjectId, by_mm: Vec3) -> Result<ObjectId, ApplyError>;
    /// Mirrors `id` across `axis` of its own, where it stands.
    fn mirror(&mut self, id: ObjectId, axis: Axis) -> Result<(), ApplyError>;
    /// Stands each of `ids` at the transform `transforms` gives it, its supports with it.
    fn stand(&mut self, ids: &[ObjectId], transforms: &[Transform]) -> Result<(), ApplyError>;
}

/// What a placing edit did: how many it moved and turned, whether it packed the plate whole,
/// how many packing placed, what found no room, and the copies it made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Placed {
    pub moved: usize,
    pub turned: usize,
    pub packed: bool,
    pub placed: usize,
    pub left_out: Vec<ObjectId>,
    pub added: Vec<ObjectId>,
}

impl Placed {
    fn and(mut self, more: Placed) -> Placed {
        self.moved += more.moved;
        self.turned += more.turned;
        self.packed |= more.packed;
        self.placed += more.placed;
        self.left_out.extend(more.left_out);
        self.added.extend(more.added);
        self
    }
}

/// Carries out placing `edit` on `plate`; `None` for an edit that does not place.
pub fn place_by<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    edit: &Edit,
) -> Option<Result<Placed, ApplyError>> {
    let room = edit.room()?;
    if let Some(object) = edit.object() {
        match plate.plate_of(object) {
            Some(number) => plate.work_on(number),
            None => return Some(Err(ApplyError::NoObject(object))),
        }
    }
    Some(match *edit {
        Edit::MakeRoom {
            ref objects,
            ref unplaced,
            ..
        } => make_room_on(plate, (objects, unplaced), &room),
        Edit::ClearTheWay { .. } => clear_the_way_on(plate, &room),
        Edit::OntoThePlate { .. } => onto_the_plate(plate, &room),
        Edit::Copy { object, mirror, .. } => copy_on(plate, object, mirror, &room),
        Edit::Array {
            object,
            columns,
            rows,
            ..
        } => array_on(plate, object, (columns, rows), &room),
        Edit::Arrange { .. } => arrange_on(plate, &room),
        _ => return None,
    })
}

/// Spreads every printable object over the usable area of `room`, packing it whole.
pub fn arrange_on<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    room: &Room,
) -> Result<Placed, ApplyError> {
    let ids = plate.printable();
    let spread = spread_with(plate, &ids, |standing| {
        spread(standing, area_of(room), &packing_of(room))
    })?;
    stood(plate, &ids, &spread, true)
}

/// Stands each of `objects` on the free room nearest it, the rest staying; what `unplaced`
/// names is not on the plate yet, so neither moves nor stands in the way.
pub fn make_room_on<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    (objects, unplaced): (&[ObjectId], &[ObjectId]),
    room: &Room,
) -> Result<Placed, ApplyError> {
    let named: FastSet<ObjectId> = objects.iter().copied().collect();
    let unplaced: FastSet<ObjectId> = unplaced.iter().copied().collect();
    let ids: Vec<ObjectId> = (plate.printable().into_iter())
        .filter(|id| named.contains(id) || !unplaced.contains(id))
        .collect();
    let index_of: FastMap<ObjectId, usize> = (ids.iter().enumerate())
        .map(|(index, id)| (*id, index))
        .collect();
    let moving: Vec<usize> = (objects.iter())
        .filter_map(|id| index_of.get(id).copied())
        .collect();
    let spread = spread_with(plate, &ids, |standing| {
        let area = area_for(standing, &moving, room);
        make_room(standing, &moving, area, &packing_of(room))
    })?;
    stood(plate, &ids, &spread, false)
}

/// The usable area of `room`; a stand-in, which bounds nothing, reaches as far as each of
/// `moving` stands, so none is turned or set aside for a plate nobody named.
fn area_for(standing: &[Standing<'_>], moving: &[usize], room: &Room) -> PlateArea {
    let area = area_of(room);
    if !room.stand_in {
        return area;
    }
    let cell_mm = packing_of(room).cell_mm;
    (moving.iter())
        .filter_map(|&index| standing_rect(&standing[index]))
        .filter(|rect| {
            (rect.max - rect.min)
                .cmpgt(area.high_mm - area.low_mm)
                .any()
        })
        .fold(area, |area, rect| PlateArea {
            low_mm: area.low_mm.min(rect.min - cell_mm),
            high_mm: area.high_mm.max(rect.max + cell_mm),
        })
}

/// Moves only what meets another or stands past `room`, the least it takes; where one finds no
/// room, packs the plate instead.
pub fn clear_the_way_on<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    room: &Room,
) -> Result<Placed, ApplyError> {
    let ids = plate.printable();
    let supports = plate.supports(&ids);
    let mut standing = plate.standing(&ids, &supports)?;
    let area = area_of(room);
    let astray = astray_in(&standing, room);
    let meeting = plate.meeting(&ids, &standing);
    let cleared = clear_the_way(&mut standing, (&astray, &meeting), area, &packing_of(room))
        .map_err(|NoFootprint(index)| no_footprint(&ids, index))?;
    drop(standing);
    stood(plate, &ids, &cleared.spread, cleared.packed)
}

/// The printable objects of the plate worked on whose model, supports or raft reach past the
/// usable area of `room`.
pub(crate) fn astray_on<P: PlacingPlate + ?Sized>(
    plate: &P,
    room: &Room,
) -> Result<Vec<ObjectId>, ApplyError> {
    let ids = plate.printable();
    let supports = plate.supports(&ids);
    let standing = plate.standing(&ids, &supports)?;
    let astray = astray_in(&standing, room);
    Ok(astray.into_iter().map(|index| ids[index]).collect())
}

/// What of `standing` reaches past `room`: nothing, where the plate is a stand-in.
fn astray_in(standing: &[Standing<'_>], room: &Room) -> Vec<usize> {
    if room.stand_in {
        return Vec::new();
    }
    astray_of(standing, area_of(room))
}

/// Brings what each plate stands past `room` back onto it, each to the free place nearest it,
/// the rest staying: what a change of printer does.
pub fn onto_the_plate<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    room: &Room,
) -> Result<Placed, ApplyError> {
    let mut placed = Placed::default();
    for number in 0..plate.plates() {
        plate.work_on(number);
        let astray = astray_on(plate, room)?;
        if !astray.is_empty() {
            placed = placed.and(make_room_on(plate, (&astray, &[]), room)?);
        }
    }
    Ok(placed)
}

/// Puts a copy of `object` beside it, mirrored across `mirror` where asked, then on the free
/// room nearest.
pub fn copy_on<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    object: ObjectId,
    mirror: Option<Axis>,
    room: &Room,
) -> Result<Placed, ApplyError> {
    let by_mm = {
        let supports = plate.supports(&[object]);
        let standing = plate.standing(&[object], &supports)?;
        (standing.first())
            .and_then(|one| beside_mm(one, room.clearance_mm))
            .ok_or(ApplyError::NoSurface(object))?
    };
    let copy = plate.copy_of(object, by_mm)?;
    if let Some(axis) = mirror {
        plate.mirror(copy, axis)?;
    }
    let placed = make_room_on(plate, (&[copy], &[]), room)?;
    Ok(Placed {
        added: vec![copy],
        ..placed
    })
}

/// Lays `columns` by `rows` cells of `object`, it in the first, the copies then on the free
/// room nearest their cells.
pub fn array_on<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    object: ObjectId,
    grid: (usize, usize),
    room: &Room,
) -> Result<Placed, ApplyError> {
    let (columns, rows) = grid;
    if columns.max(rows) > *ranges::ARRAY_SIDE.end() as usize {
        return Err(ApplyError::GridTooLarge { columns, rows });
    }
    let alone = plate.printable() == [object];
    let (cells, transform) = {
        let supports = plate.supports(&[object]);
        let standing = plate.standing(&[object], &supports)?;
        let one = standing.first().ok_or(ApplyError::NoObject(object))?;
        let cells = array_cells(one, grid, area_of(room), room.clearance_mm, alone)
            .ok_or(ApplyError::NoSurface(object))?;
        (cells, one.transform)
    };
    if cells.first_mm != Vec2::ZERO {
        let first = moved(transform, cells.first_mm.extend(0.0));
        plate.stand(&[object], &[first])?;
    }
    let copies = (cells.copies_mm.iter())
        .map(|by_mm| plate.copy_of(object, *by_mm))
        .collect::<Result<Vec<_>, _>>()?;
    let placed = make_room_on(plate, (&copies, &[]), room)?;
    Ok(Placed {
        added: copies,
        ..placed
    })
}

/// What `how` makes of `ids` as they stand with their supports.
fn spread_with<P: PlacingPlate + ?Sized>(
    plate: &P,
    ids: &[ObjectId],
    how: impl FnOnce(&mut [Standing<'_>]) -> Result<Spread, NoFootprint>,
) -> Result<Spread, ApplyError> {
    let supports = plate.supports(ids);
    let mut standing = plate.standing(ids, &supports)?;
    how(&mut standing).map_err(|NoFootprint(index)| no_footprint(ids, index))
}

/// Stands each of `ids` as `spread` places it and says what moved.
fn stood<P: PlacingPlate + ?Sized>(
    plate: &mut P,
    ids: &[ObjectId],
    spread: &Spread,
    packed: bool,
) -> Result<Placed, ApplyError> {
    plate.stand(ids, &spread.transforms)?;
    Ok(Placed {
        moved: spread.moved(),
        turned: spread.turned,
        packed,
        placed: spread.arranged.placed.len(),
        left_out: (spread.arranged.left_out.iter())
            .map(|index| ids[*index])
            .collect(),
        added: Vec::new(),
    })
}
