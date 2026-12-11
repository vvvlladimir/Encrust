//! Placing a few models on a plate others already hold, those others left where they stand
//! (ADR 0486).

use core_geometry::{Scalar, Transform, Vec2};

use crate::arrange::{ArrangeSettings, Arranged, Placed, PlateArea};
use crate::aside::set_aside;
use crate::mask::Footprint;
use crate::occupied::Occupied;

/// Where each of `footprints` named in `moving` goes, the rest staying: where it is if clear,
/// else the free place nearest it, else nowhere (`docs/design/arranging.md`).
pub fn place(
    footprints: &[Footprint],
    moving: &[usize],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Arranged {
    let mut moves = vec![false; footprints.len()];
    for &index in moving {
        moves[index] = true;
    }
    let standing: Vec<&Footprint> = (footprints.iter().enumerate())
        .filter(|(index, _)| !moves[*index])
        .map(|(_, footprint)| footprint)
        .collect();
    let moving_ones: Vec<&Footprint> = moving.iter().map(|&index| &footprints[index]).collect();
    let mut arranged = place_within(&standing, &moving_ones, area, settings);
    let left: Vec<&Footprint> = arranged.left_out.iter().map(|&i| moving_ones[i]).collect();
    let aside = set_aside(&standing, &left, area, settings);
    arranged.aside = (aside.into_iter().zip(&arranged.left_out))
        .filter_map(|(offset_mm, &index)| {
            Some(Placed {
                index,
                turn: Transform::default(),
                offset_mm: offset_mm?,
            })
        })
        .collect();
    for placed in arranged.placed.iter_mut().chain(&mut arranged.aside) {
        placed.index = moving[placed.index];
    }
    for index in &mut arranged.left_out {
        *index = moving[*index];
    }
    arranged
}

/// Which of the models covering `covers` (mm², by index) move: every one of `astray`, and
/// the smaller of each of `meeting` whose other stays.
pub fn in_the_way(covers: &[Scalar], astray: &[usize], meeting: &[[usize; 2]]) -> Vec<usize> {
    let mut moves = vec![false; covers.len()];
    for &index in astray {
        moves[index] = true;
    }
    for &[one, other] in meeting {
        if !moves[one] && !moves[other] {
            moves[if covers[one] <= covers[other] {
                one
            } else {
                other
            }] = true;
        }
    }
    (0..covers.len()).filter(|&index| moves[index]).collect()
}

/// [`place`] with the standing and the moving apart; indices name `moving`. A model clear
/// where it stands stays, in the margin or not; one that moves keeps the margin where it can.
pub(crate) fn place_within(
    standing: &[&Footprint],
    moving: &[&Footprint],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> Arranged {
    let Some(grid) = Grid::over(standing, area, settings) else {
        return Arranged {
            left_out: (0..moving.len()).collect(),
            ..Arranged::default()
        };
    };
    let mut plate = grid.occupied();
    for footprint in standing {
        let (x, y) = grid.cell_of(footprint.corner_mm);
        plate.paint(footprint, grid.gap as usize, x - grid.gap, y - grid.gap);
    }

    let mut order: Vec<usize> = (0..moving.len()).collect();
    order.sort_by_key(|index| std::cmp::Reverse(moving[*index].area_cells()));
    let mut arranged = Arranged::default();
    for index in order {
        let footprint = moving[index];
        let wanted = grid.cell_of(footprint.corner_mm);
        let offset_mm = if plate.hits(footprint, wanted.0, wanted.1) {
            (nearest_free(&plate, footprint, &grid, wanted, grid.margin))
                .or_else(|| nearest_free(&plate, footprint, &grid, wanted, 0))
                .map(|at| (at, grid.corner_of(at) - footprint.corner_mm))
        } else {
            // Within half a cell of where it is, which the clearance covers: it stays.
            Some((wanted, Vec2::ZERO))
        };
        match offset_mm {
            Some(((x, y), offset_mm)) => {
                plate.paint(footprint, grid.gap as usize, x - grid.gap, y - grid.gap);
                arranged.placed.push(Placed {
                    index,
                    turn: Transform::default(),
                    offset_mm,
                });
            }
            None => arranged.left_out.push(index),
        }
    }
    arranged.placed.sort_by_key(|placed| placed.index);
    arranged.left_out.sort_unstable();
    arranged
}

/// Whether each of `footprints` stands on `area` where it is, clear of the others, read one by
/// one and given up at the first that is not: no search.
pub(crate) fn all_clear(
    footprints: &[&Footprint],
    area: PlateArea,
    settings: &ArrangeSettings,
) -> bool {
    let Some(grid) = Grid::over(&[], area, settings) else {
        return footprints.is_empty();
    };
    let mut plate = grid.occupied();
    footprints.iter().all(|footprint| {
        let (x, y) = grid.cell_of(footprint.corner_mm);
        let clear = !plate.hits(footprint, x, y);
        if clear {
            plate.paint(footprint, grid.gap as usize, x - grid.gap, y - grid.gap);
        }
        clear
    })
}

/// The free corner cell for `part` nearest `wanted`, `margin` cells in from the edge. A ring of
/// Chebyshev radius `r` holds nothing nearer than `r`, so the search stops past the best found.
fn nearest_free(
    plate: &Occupied,
    part: &Footprint,
    grid: &Grid,
    wanted: (isize, isize),
    margin: usize,
) -> Option<(isize, isize)> {
    let (low, high) = grid.corners_for(part, margin)?;
    let start = (wanted.0.clamp(low.0, high.0), wanted.1.clamp(low.1, high.1));
    let reach = (high.0 - low.0).max(high.1 - low.1);
    let mut best: Option<((isize, isize), isize)> = None;
    for r in 0..=reach {
        if best.is_some_and(|(_, d2)| d2 <= r * r) {
            break;
        }
        for (dx, dy) in ring(r) {
            let at = (start.0 + dx, start.1 + dy);
            let inside = (low.0..=high.0).contains(&at.0) && (low.1..=high.1).contains(&at.1);
            let d2 = (at.0 - wanted.0).pow(2) + (at.1 - wanted.1).pow(2);
            if inside
                && best.is_none_or(|(_, best_d2)| d2 < best_d2)
                && !plate.hits(part, at.0, at.1)
            {
                best = Some((at, d2));
            }
        }
    }
    best.map(|(at, _)| at)
}

/// The offsets on the square ring of Chebyshev radius `r` about a cell.
fn ring(r: isize) -> Box<dyn Iterator<Item = (isize, isize)>> {
    if r == 0 {
        return Box::new(std::iter::once((0, 0)));
    }
    let rows = (-r..=r).flat_map(move |dx| [(dx, -r), (dx, r)]);
    let sides = (-r + 1..r).flat_map(move |dy| [(-r, dy), (r, dy)]);
    Box::new(rows.chain(sides))
}

/// The cells placing works in: the usable area, with a border of blocked cells round it wide
/// enough to paint every standing footprint grown by the clearance.
struct Grid {
    origin_mm: Vec2,
    cell_mm: Scalar,
    size: (usize, usize),
    /// The usable cells, low corner inclusive, high exclusive.
    usable: ((usize, usize), (usize, usize)),
    /// How far in from the edge a model that moves stands, in cells.
    margin: usize,
    /// The clearance, in cells.
    gap: isize,
}

impl Grid {
    fn over(standing: &[&Footprint], area: PlateArea, settings: &ArrangeSettings) -> Option<Self> {
        let cell_mm = settings.cell_mm.max(Scalar::EPSILON);
        let cells = ((area.high_mm - area.low_mm) / cell_mm).floor();
        if cells.cmple(Vec2::ZERO).any() {
            return None;
        }
        let gap = (settings.clearance_mm / cell_mm).ceil().max(0.0) as isize;
        let pad_mm = (gap + 1) as Scalar * cell_mm;
        let (mut reach_low, mut reach_high) = (area.low_mm - pad_mm, area.high_mm + pad_mm);
        for footprint in standing {
            let size_mm = footprint.cell_mm
                * Vec2::new(
                    footprint.mask.width() as Scalar,
                    footprint.mask.height() as Scalar,
                );
            reach_low = reach_low.min(footprint.corner_mm - pad_mm);
            reach_high = reach_high.max(footprint.corner_mm + size_mm + pad_mm);
        }
        let before = ((area.low_mm - reach_low) / cell_mm).ceil();
        let after = ((reach_high - area.high_mm) / cell_mm).ceil();
        let total = before + cells + after;
        let low = (before.x as usize, before.y as usize);
        Some(Self {
            origin_mm: area.low_mm - before * cell_mm,
            cell_mm,
            size: (total.x as usize, total.y as usize),
            usable: (low, (low.0 + cells.x as usize, low.1 + cells.y as usize)),
            margin: (settings.margin_mm / cell_mm).ceil().max(0.0) as usize,
            gap,
        })
    }

    /// An empty plate on these cells, everything outside the usable cells blocked.
    fn occupied(&self) -> Occupied {
        let mut plate = Occupied::empty(self.size.0, self.size.1);
        let ((x0, y0), (x1, y1)) = self.usable;
        for y in 0..self.size.1 {
            for x in 0..self.size.0 {
                if !((x0..x1).contains(&x) && (y0..y1).contains(&y)) {
                    plate.block(x, y);
                }
            }
        }
        plate
    }

    /// The cell a footprint cornered at `corner_mm` starts in, the nearest.
    fn cell_of(&self, corner_mm: Vec2) -> (isize, isize) {
        let at = ((corner_mm - self.origin_mm) / self.cell_mm).round();
        (at.x as isize, at.y as isize)
    }

    fn corner_of(&self, (x, y): (isize, isize)) -> Vec2 {
        self.origin_mm + Vec2::new(x as Scalar, y as Scalar) * self.cell_mm
    }

    /// The lowest and highest corner cells `part` may take `margin` cells inside the usable
    /// ones, or `None` where it is wider than they leave.
    fn corners_for(
        &self,
        part: &Footprint,
        margin: usize,
    ) -> Option<((isize, isize), (isize, isize))> {
        let ((x0, y0), (x1, y1)) = self.usable;
        let (x0, y0, x1, y1) = (
            x0 + margin,
            y0 + margin,
            x1.checked_sub(margin)?,
            y1.checked_sub(margin)?,
        );
        let (width, height) = (part.mask.width(), part.mask.height());
        if x1 < x0 + width || y1 < y0 + height {
            return None;
        }
        Some((
            (x0.cast_signed(), y0.cast_signed()),
            ((x1 - width).cast_signed(), (y1 - height).cast_signed()),
        ))
    }
}

#[cfg(test)]
mod tests;
