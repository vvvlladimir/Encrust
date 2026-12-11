use core_geometry::{Scalar, Transform, Vec2};

use crate::arrange::{ArrangeSettings, Placed, PlateArea};
use crate::mask::Footprint;
use crate::place::place_within;

/// Where each of `aside`, by the index it is given with, which found no room on `area`, stands
/// past its right edge instead, clear of `standing` and of one another; one even that strip
/// cannot hold is missing.
pub(crate) fn set_aside(
    standing: &[&Footprint],
    aside: &[(usize, &Footprint)],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Vec<Placed> {
    if aside.is_empty() {
        return Vec::new();
    }
    let gap = settings.clearance_mm.max(0.0);
    let low = Vec2::new(area.high_mm.x + gap, area.low_mm.y);
    // What stands past the plate already, as aside before, widens the strip by as much.
    let taken = (standing.iter())
        .map(|footprint| footprint.corner_mm.x + footprint.size_mm().x)
        .fold(low.x, Scalar::max);
    let width: Scalar = (aside.iter())
        .map(|(_, footprint)| footprint.size_mm().x + gap)
        .sum();
    let depth = (aside.iter())
        .map(|(_, footprint)| footprint.size_mm().y + settings.cell_mm)
        .fold(area.high_mm.y - area.low_mm.y, Scalar::max);
    let strip = PlateArea {
        low_mm: low,
        high_mm: Vec2::new(taken + width + gap, low.y + depth),
    };
    let flush = ArrangeSettings {
        margin_mm: 0.0,
        ..*settings
    };
    let footprints: Vec<&Footprint> = aside.iter().map(|(_, footprint)| *footprint).collect();
    let placed = place_within(standing, &footprints, strip, &flush);
    (placed.placed.into_iter())
        .map(|one| Placed {
            index: aside[one.index].0,
            turn: Transform::default(),
            offset_mm: one.offset_mm,
        })
        .collect()
}
