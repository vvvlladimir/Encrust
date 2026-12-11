use core_geometry::{Scalar, Vec2};

use crate::arrange::{ArrangeSettings, PlateArea};
use crate::mask::Footprint;
use crate::place::place_within;

/// Where each of `aside`, which found no room on `area`, stands past its right edge instead,
/// clear of `standing` and of one another; `None` for one even that strip cannot hold.
pub(crate) fn set_aside(
    standing: &[&Footprint],
    aside: &[&Footprint],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Vec<Option<Vec2>> {
    if aside.is_empty() {
        return Vec::new();
    }
    let gap = settings.clearance_mm.max(0.0);
    let size = |footprint: &Footprint| {
        let cells = Vec2::new(
            footprint.mask.width() as Scalar,
            footprint.mask.height() as Scalar,
        );
        cells * footprint.cell_mm
    };
    let low = Vec2::new(area.high_mm.x + gap, area.low_mm.y);
    // What stands past the plate already, as aside before, widens the strip by as much.
    let taken = (standing.iter())
        .map(|footprint| footprint.corner_mm.x + size(footprint).x)
        .fold(low.x, Scalar::max);
    let width: Scalar = aside.iter().map(|footprint| size(footprint).x + gap).sum();
    let depth = (aside.iter())
        .map(|footprint| size(footprint).y + settings.cell_mm)
        .fold(area.high_mm.y - area.low_mm.y, Scalar::max);
    let strip = PlateArea {
        low_mm: low,
        high_mm: Vec2::new(taken + width + gap, low.y + depth),
    };
    let flush = ArrangeSettings {
        margin_mm: 0.0,
        ..*settings
    };
    let placed = place_within(standing, aside, strip, &flush);
    let mut offsets = vec![None; aside.len()];
    for one in placed.placed {
        offsets[one.index] = Some(one.offset_mm);
    }
    offsets
}
