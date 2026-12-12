use crate::aside::set_aside;
use crate::mask::Footprint;
use crate::occupied::Occupied;
use crate::place::all_clear;
use core_geometry::{Quat, Scalar, Transform, Vec2, Vec3};

/// What packing the plate is allowed to assume.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArrangeSettings {
    /// How wide one cell of the packing grid is, millimetres. Packing is exact to this,
    /// and the cost of the search follows its square.
    pub cell_mm: Scalar,
    /// How much room is left between one model and the next, millimetres.
    pub clearance_mm: Scalar,
    /// How far in from the edge of the plate a model has to stay, millimetres.
    pub margin_mm: Scalar,
}

impl Default for ArrangeSettings {
    fn default() -> Self {
        Self {
            cell_mm: 1.0,
            clearance_mm: 3.0,
            margin_mm: 2.0,
        }
    }
}

/// What of the plate models may stand on, millimetres in plate axes: all of it, or what a
/// printer's inset leaves of it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlateArea {
    pub low_mm: Vec2,
    pub high_mm: Vec2,
}

impl PlateArea {
    /// The whole of a plate `plate_mm` wide and deep.
    pub fn whole(plate_mm: Vec2) -> Self {
        Self {
            low_mm: Vec2::ZERO,
            high_mm: plate_mm,
        }
    }
}

/// Where one model ends up.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed {
    /// Which of the footprints given to [`arrange`] this is.
    pub index: usize,
    /// How the model first turns about the vertical, a quarter about the middle of its
    /// footprint or not at all; the identity where it does not.
    pub turn: Transform,
    /// How far the model then moves across the plate, millimetres. Height is not touched.
    pub offset_mm: Vec2,
}

impl Placed {
    /// Footprint `index` left where it stands.
    pub fn still(index: usize) -> Self {
        Self {
            index,
            turn: Transform::default(),
            offset_mm: Vec2::ZERO,
        }
    }
}

/// The plate as packing left it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Arranged {
    pub placed: Vec<Placed>,
    /// Footprints that found no room, in the order they were given.
    pub left_out: Vec<usize>,
    /// Where those of `left_out` go instead: past the plate's right edge, clear of the rest.
    pub aside: Vec<Placed>,
}

/// Footprints are bitmaps so concave models nest without a polygon boolean (ADR 0088); what
/// fits nowhere is set aside past the plate (ADR 0488).
pub fn arrange(footprints: &[Footprint], area: PlateArea, settings: &ArrangeSettings) -> Arranged {
    let mut arranged = best_packing(footprints, area, settings);
    if arranged.left_out.is_empty() {
        return arranged;
    }
    // A plate that holds every model where it stands is not traded for a packing that leaves
    // some out.
    let every: Vec<&Footprint> = footprints.iter().collect();
    if all_clear(&every, area, settings) {
        return Arranged {
            placed: (0..footprints.len()).map(Placed::still).collect(),
            ..Arranged::default()
        };
    }
    let left: Vec<(usize, &Footprint)> = (arranged.left_out.iter())
        .map(|&index| (index, &footprints[index]))
        .collect();
    arranged.aside = set_aside(&[], &left, area, settings);
    arranged
}

/// Of both packings, the one that fits more, then leaves the smaller pile; that one alone is
/// tried again flush with the edge where it left some out.
fn best_packing(footprints: &[Footprint], area: PlateArea, settings: &ArrangeSettings) -> Arranged {
    let rank = |(one, pile): &(Arranged, usize)| (one.left_out.len(), *pile);
    let by_pile = pack(footprints, area, settings, Packing::Pile);
    let by_rows = pack(footprints, area, settings, Packing::Rows);
    let (mut best, packing) = if rank(&by_rows) < rank(&by_pile) {
        (by_rows, Packing::Rows)
    } else {
        (by_pile, Packing::Pile)
    };
    if !best.0.left_out.is_empty() && settings.margin_mm > 0.0 {
        let flush = ArrangeSettings {
            margin_mm: 0.0,
            ..*settings
        };
        let packed = pack(footprints, area, &flush, packing);
        if rank(&packed) < rank(&best) {
            best = packed;
        }
    }
    best.0
}

/// How a part chooses its cell: the one leaving the smallest pile, turned a quarter where that
/// is smaller, or the first free one row by row, as it stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Packing {
    Pile,
    Rows,
}

/// [`arrange`] at the margin `settings` asks and by `packing`, whatever that leaves out, with
/// the cells the pile covers.
fn pack(
    footprints: &[Footprint],
    area: PlateArea,
    settings: &ArrangeSettings,
    packing: Packing,
) -> (Arranged, usize) {
    let cell_mm = settings.cell_mm.max(Scalar::EPSILON);
    let margin = (settings.margin_mm / cell_mm).ceil().max(0.0) as usize;
    let size_mm = area.high_mm - area.low_mm;
    let width = (size_mm.x / cell_mm).floor().max(0.0) as usize;
    let height = (size_mm.y / cell_mm).floor().max(0.0) as usize;
    if width <= 2 * margin || height <= 2 * margin {
        let left_out = (0..footprints.len()).collect();
        return (
            Arranged {
                left_out,
                ..Arranged::default()
            },
            0,
        );
    }

    let inner = (width - 2 * margin, height - 2 * margin);
    let gap = (settings.clearance_mm / cell_mm).ceil().max(0.0) as usize;
    let (packed, mut left_out, pile) = pack_into_corner(footprints, inner, gap, packing);
    let shift = (
        margin + inner.0.saturating_sub(pile.0) / 2,
        margin + inner.1.saturating_sub(pile.1) / 2,
    );
    let corner_of = |(x, y): Cells| {
        area.low_mm + Vec2::new((x + shift.0) as Scalar, (y + shift.1) as Scalar) * cell_mm
    };
    let placed = placed_at(packed, footprints, corner_of);
    left_out.sort_unstable();
    let arranged = Arranged {
        placed,
        left_out,
        aside: Vec::new(),
    };
    (arranged, pile.0 * pile.1)
}

/// Each of `packed` moved from where its footprint stands to the corner `corner_of` gives its
/// cell, turned where it was laid turned, by index.
fn placed_at(
    packed: Vec<Packed>,
    footprints: &[Footprint],
    corner_of: impl Fn(Cells) -> Vec2,
) -> Vec<Placed> {
    let mut placed: Vec<Placed> = (packed.into_iter())
        .map(|one| Placed {
            index: one.index,
            turn: if one.turns {
                quarter_about(footprints[one.index].middle_mm())
            } else {
                Transform::default()
            },
            offset_mm: corner_of(one.at) - one.part.corner_mm,
        })
        .collect();
    placed.sort_by_key(|placed| placed.index);
    placed
}

/// Lays `footprints` largest first into the near left corner of a plate `inner` cells across,
/// `gap` cells apart: what it laid, what found no room, and the cells the pile covers.
fn pack_into_corner(
    footprints: &[Footprint],
    inner: Cells,
    gap: usize,
    packing: Packing,
) -> (Vec<Packed>, Vec<usize>, Cells) {
    // The plate carries a border of `gap` cells so that a clearance painted around a part
    // at the edge has somewhere to land.
    let mut plate = Occupied::empty(inner.0 + 2 * gap, inner.1 + 2 * gap);
    let mut order: Vec<usize> = (0..footprints.len()).collect();
    order.sort_by_key(|index| std::cmp::Reverse(footprints[*index].area_cells()));

    let mut packed: Vec<Packed> = Vec::new();
    let mut left_out = Vec::new();
    let mut pile = (0, 0);
    for index in order {
        let room = (inner, gap);
        let Some((part, turns, (x, y))) = fit(&footprints[index], &plate, room, (pile, packing))
        else {
            left_out.push(index);
            continue;
        };
        plate.paint(&part, gap, x.cast_signed(), y.cast_signed());
        pile = (
            pile.0.max(x + part.mask.width()),
            pile.1.max(y + part.mask.height()),
        );
        packed.push(Packed {
            index,
            turns,
            part,
            at: (x, y),
        });
    }
    (packed, left_out, pile)
}

/// `footprint` as it stands or, piling, turned a quarter where that covers other cells,
/// whichever scores better, with whether it turned and its corner cell.
fn fit(
    footprint: &Footprint,
    plate: &Occupied,
    room: (Cells, usize),
    (pile, packing): (Cells, Packing),
) -> Option<(Footprint, bool, Cells)> {
    let turned = (packing == Packing::Pile)
        .then(|| footprint.quarter_turned())
        .filter(|turned| turned.mask != footprint.mask || turned.supports != footprint.supports);
    let still = best_fit(footprint, plate, room, (pile, packing)).map(|fit| (fit, false));
    let turned_fit = (turned.as_ref())
        .and_then(|part| best_fit(part, plate, room, (pile, packing)))
        .map(|fit| (fit, true));
    let ((at, _), turns) =
        (still.into_iter().chain(turned_fit)).min_by_key(|((_, score), _)| *score)?;
    let part = if turns { turned? } else { footprint.clone() };
    Some((part, turns, at))
}

/// A cell, or a count of cells across and deep.
type Cells = (usize, usize);

/// How a place for a part ranks, least first: the area of the pile it leaves, then its row
/// and column.
type PileScore = (usize, usize, usize);

/// A footprint packing laid down into the corner: which it was, whether turned, and its corner
/// cell. The pile moves to the middle once, as a part laid there first splits the plate.
struct Packed {
    index: usize,
    turns: bool,
    part: Footprint,
    at: (usize, usize),
}

/// Of the leftmost free cell in each row, the one leaving the smallest pile, or by rows the
/// first; rows past the pile's top only grow it (`docs/design/arranging.md`).
fn best_fit(
    part: &Footprint,
    plate: &Occupied,
    (inner, gap): (Cells, usize),
    (pile, packing): (Cells, Packing),
) -> Option<(Cells, PileScore)> {
    let (width, height) = (part.mask.width(), part.mask.height());
    if width > inner.0 || height > inner.1 {
        return None;
    }
    let mut best: Option<(Cells, PileScore)> = None;
    for y in 0..=inner.1 - height {
        if y > pile.1 && best.is_some() {
            break;
        }
        let Some(x) = (0..=inner.0 - width)
            .find(|x| !plate.hits(part, (x + gap).cast_signed(), (y + gap).cast_signed()))
        else {
            continue;
        };
        let grown = ((x + width).max(pile.0), (y + height).max(pile.1));
        let score = (grown.0 * grown.1, y, x);
        if packing == Packing::Rows {
            return Some(((x, y), score));
        }
        if best.is_none_or(|(_, best)| score < best) {
            best = Some(((x, y), score));
        }
    }
    best
}

/// A quarter turn counter-clockwise about the vertical through `middle_mm`.
fn quarter_about(middle_mm: Vec2) -> Transform {
    let rotation = Quat::from_rotation_z(std::f32::consts::FRAC_PI_2);
    let middle = middle_mm.extend(0.0);
    Transform::from_scale_rotation_translation(Vec3::ONE, rotation, middle - rotation * middle)
}

#[cfg(test)]
mod tests;
