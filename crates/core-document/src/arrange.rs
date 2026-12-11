//! Spreading the objects of a plate over its area, a model no slide fits turned the least that
//! does (ADR 0418, `docs/design/document.md`).

use std::sync::Arc;

use core_edit::{ObjectId, Room};
use core_geometry::{BoundingVolume, Mesh, Scalar, Transform, Vec2, placed_aabb};
use core_plate::{
    ArrangeSettings, Arranged, Footprint, PlateArea, Rect, arrange, place, turned_onto,
};
use core_volume::Cancel;
use rayon::prelude::*;
use thiserror::Error;

use crate::apply::{Applied, Report};
use crate::document::Document;
use crate::error::ApplyError;
use crate::room::{area_of, packing_of};
use crate::supports::{stand_at, standing_meshes};

/// A model with the supports and raft standing under it, as packing sees them.
#[derive(Debug, Clone)]
pub struct Standing<'a> {
    pub mesh: &'a Mesh,
    pub transform: Transform,
    /// The support and raft meshes, in plate coordinates where they were last built.
    pub supports: Vec<&'a Mesh>,
    /// How the supports moved since: the turn the model was given, which they regrow after.
    pub moved: Transform,
}

/// A model that covers no cell of the plate, so cannot be packed: the index in the slice given.
#[derive(Debug, Error)]
#[error("model {0} has no footprint on the plate")]
pub struct NoFootprint(pub usize);

/// The box across the plate the model stands in with its supports, those moved by `one.moved`.
pub fn standing_rect(one: &Standing<'_>) -> Option<Rect> {
    let supports = one
        .supports
        .iter()
        .filter_map(|mesh| placed_aabb(mesh, one.moved));
    let bounds = placed_aabb(one.mesh, one.transform)
        .into_iter()
        .chain(supports)
        .reduce(|a, b| a.merged(&b))?;
    Some(Rect::under(&bounds))
}

/// How what stood under `one` moves for the least turn about the vertical through its middle
/// that brings it onto `area` where no slide does; `None` if none is needed or none fits.
pub fn turn_to_fit(
    one: &Standing<'_>,
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Option<Transform> {
    let still = Standing {
        moved: Transform::default(),
        ..one.clone()
    };
    turned_onto(standing_rect(&still)?, || outline(&still), area, settings)
}

/// `transform` after the model is turned by `moved`, as [`turn_to_fit`] answers it.
pub fn turned_by(transform: Transform, moved: Transform) -> Transform {
    Transform {
        translation: moved.to_matrix().transform_point3(transform.translation),
        ..transform.turned(moved.rotation)
    }
}

/// Every point of the model and its supports as they stand, seen from above.
fn outline(one: &Standing<'_>) -> Vec<Vec2> {
    let matrix = one.transform.to_matrix();
    let model =
        (one.mesh.vertices.par_iter()).map(|vertex| matrix.transform_point3(*vertex).truncate());
    let supports = (one.supports.par_iter())
        .flat_map(|mesh| mesh.vertices.par_iter().map(|vertex| vertex.truncate()));
    model.chain(supports).collect()
}

/// What packing sees of each of `standing`: the model and its supports, apart.
pub fn footprints_of(
    standing: &[Standing<'_>],
    settings: &ArrangeSettings,
) -> Result<Vec<Footprint>, NoFootprint> {
    (standing.iter().enumerate())
        .map(|(index, one)| footprint_of(one, settings.cell_mm).ok_or(NoFootprint(index)))
        .collect()
}

/// What packing sees of `one` on cells `cell_mm` wide, or `None` where it covers nothing.
pub fn footprint_of(one: &Standing<'_>, cell_mm: Scalar) -> Option<Footprint> {
    let supports: Vec<(&Mesh, Transform)> =
        one.supports.iter().map(|mesh| (*mesh, one.moved)).collect();
    Footprint::standing((one.mesh, one.transform), &supports, cell_mm)
}

/// A plate spread over its area: each model's transform, how many it turned, and the packing.
#[derive(Debug, Clone)]
pub struct Spread {
    pub transforms: Vec<Transform>,
    pub turned: usize,
    pub arranged: Arranged,
}

impl Spread {
    /// How many models it moved across the plate, on it or set aside.
    pub fn moved(&self) -> usize {
        (self.arranged.placed.iter().chain(&self.arranged.aside))
            .filter(|placed| placed.offset_mm != Vec2::ZERO || placed.turn != Transform::default())
            .count()
    }
}

/// Turns each of `standing` no slide fits the least that does, then packs them over `area`
/// and moves each by its offset; `standing` is left as turned.
pub fn spread(
    standing: &mut [Standing<'_>],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Result<Spread, NoFootprint> {
    let every: Vec<usize> = (0..standing.len()).collect();
    let turned = turn_each(standing, &every, area, settings);
    let arranged = arrange(&footprints_of(standing, settings)?, area, settings);
    Ok(spread_by(standing, turned, arranged))
}

/// Moves only `moving` of `standing`, each turned the least where no slide fits, to the free
/// place nearest where it stands; the rest stay, and none of the plate is packed (ADR 0486).
pub fn make_room(
    standing: &mut [Standing<'_>],
    moving: &[usize],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Result<Spread, NoFootprint> {
    let turned = turn_each(standing, moving, area, settings);
    let arranged = place(&footprints_of(standing, settings)?, moving, area, settings);
    Ok(spread_by(standing, turned, arranged))
}

/// Turns each of `only` no slide fits onto `area` the least that does, answering how many.
fn turn_each(
    standing: &mut [Standing<'_>],
    only: &[usize],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> usize {
    let mut turned = 0;
    for &index in only {
        let one = &mut standing[index];
        if let Some(moved) = turn_to_fit(one, area, settings) {
            one.transform = turned_by(one.transform, moved);
            one.moved = moved;
            turned += 1;
        }
    }
    turned
}

/// Each of `standing`'s transforms moved as `arranged` places it.
fn spread_by(standing: &[Standing<'_>], turned: usize, arranged: Arranged) -> Spread {
    let mut transforms: Vec<Transform> = standing.iter().map(|one| one.transform).collect();
    for placed in arranged.placed.iter().chain(&arranged.aside) {
        let transform = &mut transforms[placed.index];
        *transform = turned_by(*transform, placed.turn);
        transform.translation += placed.offset_mm.extend(0.0);
    }
    Spread {
        transforms,
        turned,
        arranged,
    }
}

/// Spreads every printable object of the active plate over the usable area of `room`.
pub(crate) fn apply_arrange(
    document: &mut Document,
    room: &Room,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (area, settings) = (area_of(room), packing_of(room));
    let ids = document.printable();
    let Spread {
        transforms,
        arranged,
        ..
    } = spread_of(document, &ids, area, &settings)?;
    let mut spread_out = document.clone();
    for (id, transform) in ids.iter().zip(transforms) {
        stand_at(&mut spread_out, *id, transform, cancel)?;
    }
    *document = spread_out;
    Ok(Applied {
        removed: Vec::new(),
        added: Vec::new(),
        report: Report::Arranged {
            placed: arranged.placed.len(),
            left_out: arranged.left_out.iter().map(|index| ids[*index]).collect(),
        },
    })
}

/// The objects `ids` spread over `area` as they stand with their supports.
fn spread_of(
    document: &Document,
    ids: &[ObjectId],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Result<Spread, ApplyError> {
    let supports = supports_of(document, ids);
    let mut standing = standing_of(document, ids, &supports)?;
    spread(&mut standing, area, settings).map_err(|NoFootprint(index)| no_footprint(ids, index))
}

/// The supports and raft standing under each of `ids`, built in parallel.
pub(crate) fn supports_of(document: &Document, ids: &[ObjectId]) -> Vec<Vec<Arc<Mesh>>> {
    (ids.par_iter())
        .map(|id| standing_meshes(document, *id))
        .collect()
}

/// Each of `ids` as it stands over `supports`, those [`supports_of`] built for it.
pub(crate) fn standing_of<'a>(
    document: &'a Document,
    ids: &[ObjectId],
    supports: &'a [Vec<Arc<Mesh>>],
) -> Result<Vec<Standing<'a>>, ApplyError> {
    (ids.iter().zip(supports))
        .map(|(id, supports)| {
            let (state, meshes) = document.object(*id).ok_or(ApplyError::NoObject(*id))?;
            Ok(Standing {
                mesh: meshes.printed(),
                transform: state.transform,
                supports: supports.iter().map(|mesh| &**mesh).collect(),
                moved: Transform::default(),
            })
        })
        .collect()
}

/// [`NoFootprint`] for the object at `index` of `ids`.
pub(crate) fn no_footprint(ids: &[ObjectId], index: usize) -> ApplyError {
    ApplyError::NoFootprint(ids[index])
}

#[cfg(test)]
mod tests;
