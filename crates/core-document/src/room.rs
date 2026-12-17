//! Making room on a plate as the window does, for every front end: what stands astray or meets
//! another, where a copy and a grid of copies go (ADR 0488, 0489, `docs/design/arranging.md`).

use core_edit::Room;
use core_geometry::{Aabb, Scalar, Vec2, Vec3, center_over_area, drop_to_plate};
use core_plate::{ArrangeSettings, Body, BodyKind, PlateArea, crossings, in_the_way};

use crate::arrange::{NoFootprint, Spread, Standing, make_room, spread, standing_rect};

mod edits;
mod placing;

pub(crate) use edits::apply_placing;
pub use placing::{
    Placed, PlacingPlate, arrange_on, array_on, clear_the_way_on, copy_on, make_room_on,
    onto_the_plate, place_by,
};

/// The usable area `room` names.
pub fn area_of(room: &Room) -> PlateArea {
    let low_mm = Vec2::from_array(room.low_mm);
    PlateArea {
        low_mm,
        high_mm: low_mm + Vec2::from_array(room.plate_mm),
    }
}

/// How far `bounds` move to stand on the plate over the middle of `area`: where a model
/// opened lands before it looks for free room, in every front end (ADR 0481, 0489).
pub fn landing_mm(bounds: &Aabb, area: PlateArea) -> Vec3 {
    center_over_area(bounds, area.low_mm, area.high_mm) + drop_to_plate(bounds)
}

/// Packing at `room`'s clearance, the rest as packing assumes.
pub(crate) fn packing_of(room: &Room) -> ArrangeSettings {
    ArrangeSettings {
        clearance_mm: room.clearance_mm,
        ..ArrangeSettings::default()
    }
}

/// The indices of `standing` whose model, supports or raft reach past `area`.
pub(crate) fn astray_of(standing: &[Standing<'_>], area: PlateArea) -> Vec<usize> {
    let past = |one: &Standing<'_>| {
        standing_rect(one).is_some_and(|rect| {
            rect.min.cmplt(area.low_mm).any() || rect.max.cmpgt(area.high_mm).any()
        })
    };
    (standing.iter().enumerate())
        .filter(|(_, one)| past(one))
        .map(|(index, _)| index)
        .collect()
}

/// Each pair of `standing`, by index, whose models meet or where one meets the other's
/// supports; supports meeting supports do not count, as Check reads it.
pub fn meeting_of(standing: &[Standing<'_>]) -> Vec<[usize; 2]> {
    let mut bodies = Vec::new();
    for (owner, one) in standing.iter().enumerate() {
        bodies.push(Body {
            owner,
            kind: BodyKind::Model,
            mesh: one.mesh,
            bvh: None,
            transform: one.transform,
            key: None,
        });
        bodies.extend(one.supports.iter().map(|mesh| Body {
            owner,
            kind: BodyKind::Supports,
            mesh,
            bvh: None,
            transform: one.moved,
            key: None,
        }));
    }
    crossings(&bodies)
        .into_iter()
        .map(|meeting| meeting.owners)
        .collect()
}

/// A plate cleared: where everything stands, and whether that took packing it whole.
#[derive(Debug, Clone)]
pub(crate) struct Cleared {
    pub spread: Spread,
    pub packed: bool,
}

/// Moves every one of `astray` and the smaller of each of `meeting`, to the free place nearest
/// it, the rest left; where one finds no room, packs the plate instead (ADR 0418, 0488).
pub(crate) fn clear_the_way(
    standing: &mut [Standing<'_>],
    (astray, meeting): (&[usize], &[[usize; 2]]),
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Result<Cleared, NoFootprint> {
    let covers: Vec<Scalar> = (standing.iter())
        .map(|one| standing_rect(one).map_or(0.0, |rect| rect.area_mm2()))
        .collect();
    let moving = in_the_way(&covers, astray, meeting);
    let as_it_stands = standing.to_vec();
    let room = make_room(standing, &moving, area, settings)?;
    if room.arranged.left_out.is_empty() {
        return Ok(Cleared {
            spread: room,
            packed: false,
        });
    }
    standing.clone_from_slice(&as_it_stands);
    Ok(Cleared {
        spread: spread(standing, area, settings)?,
        packed: true,
    })
}

/// How far a copy of `one` moves from it to stand beside it on the right, `clearance_mm` apart.
pub(crate) fn beside_mm(one: &Standing<'_>, clearance_mm: Scalar) -> Option<Vec3> {
    let rect = standing_rect(one)?;
    Some(Vec3::new(rect.max.x - rect.min.x + clearance_mm, 0.0, 0.0))
}

/// Where a grid of a model and its copies goes: how far the model moves first, and how far
/// from it each copy stands, row by row.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct ArrayCells {
    pub first_mm: Vec2,
    pub copies_mm: Vec<Vec3>,
}

/// `columns` by `rows` cells of `one`, it in the first: over the middle of `area` when it stands
/// there `alone`, spread evenly where they fit, else `clearance_mm` apart from where it stands.
pub(crate) fn array_cells(
    one: &Standing<'_>,
    (columns, rows): (usize, usize),
    area: PlateArea,
    clearance_mm: Scalar,
    alone: bool,
) -> Option<ArrayCells> {
    let rect = standing_rect(one)?;
    let (columns, rows) = (columns.max(1), rows.max(1));
    let counts = Vec2::new(columns as Scalar, rows as Scalar);
    let size = rect.max - rect.min;
    let room = area.high_mm - area.low_mm;
    let even = (room - counts * size) / (counts + 1.0);
    let gap = Vec2::splat(clearance_mm).max(if alone { even } else { Vec2::ZERO });
    let step = size + gap;
    let span = counts * size + (counts - 1.0) * gap;
    // A grid wider than the plate starts at its near edge, so the cells past it are the last.
    let start = ((area.low_mm + area.high_mm) / 2.0 - span / 2.0).max(area.low_mm);
    let first_mm = if alone { start - rect.min } else { Vec2::ZERO };
    let copies_mm = (0..rows)
        .flat_map(|row| {
            let skip = usize::from(row == 0);
            (0..columns).skip(skip).map(move |column| (column, row))
        })
        .map(|(column, row)| Vec3::new(step.x * column as Scalar, step.y * row as Scalar, 0.0))
        .collect();
    Some(ArrayCells {
        first_mm,
        copies_mm,
    })
}

#[cfg(test)]
mod tests;
