//! Placing a few models on a plate others already hold, those others left where they stand
//! (ADR 0488).

use core_geometry::{FastMap, Scalar, Transform, Vec2};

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
    let left: Vec<(usize, &Footprint)> = (arranged.left_out.iter())
        .map(|&index| (index, moving_ones[index]))
        .collect();
    arranged.aside = set_aside(&standing, &left, area, settings);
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
        grid.paint(&mut plate, footprint, grid.cell_of(footprint.corner_mm));
    }

    let mut order: Vec<usize> = (0..moving.len()).collect();
    order.sort_by_key(|index| std::cmp::Reverse(moving[*index].area_cells()));
    let mut arranged = Arranged::default();
    let mut searched = Searched::default();
    for index in order {
        let footprint = moving[index];
        let Some((at, offset_mm)) = spot_for(&plate, footprint, &grid, &mut searched) else {
            arranged.left_out.push(index);
            continue;
        };
        grid.paint(&mut plate, footprint, at);
        arranged.placed.push(Placed {
            index,
            turn: Transform::default(),
            offset_mm,
        });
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
        let at = grid.cell_of(footprint.corner_mm);
        let clear = !plate.hits(footprint, at.0, at.1);
        if clear {
            grid.paint(&mut plate, footprint, at);
        }
        clear
    })
}

/// What the searches for one shape found taken. The plate only fills up, so a cell a shape could
/// not take stays so, and a grid of copies is searched for as one model, not once a copy.
#[derive(Default)]
struct Searched<'a> {
    shape: Option<&'a Footprint>,
    /// The squared distance, cells, under which nothing is free of the start and margin named.
    taken_within: FastMap<((isize, isize), usize), isize>,
    no_room: bool,
}

impl<'a> Searched<'a> {
    /// Forgets the shape before, unless `part` covers the same cells.
    fn turn_to(&mut self, part: &'a Footprint) {
        if !self.shape.is_some_and(|shape| shape.covers_as(part)) {
            *self = Self {
                shape: Some(part),
                ..Self::default()
            };
        }
    }
}

/// The corner cell `part` takes on `plate`, and how far it moves to get there: where it is if
/// clear, else the free cell nearest, inside the margin where there is one.
fn spot_for<'a>(
    plate: &Occupied,
    part: &'a Footprint,
    grid: &Grid,
    searched: &mut Searched<'a>,
) -> Option<((isize, isize), Vec2)> {
    let wanted = grid.cell_of(part.corner_mm);
    if !plate.hits(part, wanted.0, wanted.1) {
        // Within half a cell of where it is, which the clearance covers: it stays.
        return Some((wanted, Vec2::ZERO));
    }
    searched.turn_to(part);
    if searched.no_room {
        return None;
    }
    let at = (nearest_free(plate, part, grid, (wanted, grid.margin), searched))
        .or_else(|| nearest_free(plate, part, grid, (wanted, 0), searched));
    searched.no_room = at.is_none();
    at.map(|at| (at, grid.corner_of(at) - part.corner_mm))
}

/// The free corner cell for `part` nearest `wanted` brought inside, `margin` cells in from the
/// edge. A ring of Chebyshev radius `r` holds nothing nearer than `r`, so the search stops early.
fn nearest_free(
    plate: &Occupied,
    part: &Footprint,
    grid: &Grid,
    (wanted, margin): ((isize, isize), usize),
    searched: &mut Searched<'_>,
) -> Option<(isize, isize)> {
    let (low, high) = grid.corners_for(part, margin)?;
    let start = (wanted.0.clamp(low.0, high.0), wanted.1.clamp(low.1, high.1));
    let reach = (high.0 - low.0).max(high.1 - low.1);
    let within = (
        (low.0 - start.0, low.1 - start.1),
        (high.0 - start.0, high.1 - start.1),
    );
    let known = searched.taken_within.get(&(start, margin)).copied();
    let taken_within = known.unwrap_or(0);
    let mut best: Option<((isize, isize), isize)> = None;
    for r in first_ring(taken_within, within)..=reach {
        if best.is_some_and(|(_, d2)| d2 <= r * r) {
            break;
        }
        for (dx, dy) in ring(r, within) {
            let d2 = dx * dx + dy * dy;
            let at = (start.0 + dx, start.1 + dy);
            if d2 >= taken_within
                && best.is_none_or(|(_, best_d2)| d2 < best_d2)
                && !plate.hits(part, at.0, at.1)
            {
                best = Some((at, d2));
            }
        }
    }
    let taken_within = best.map_or(isize::MAX, |(_, d2)| d2);
    searched.taken_within.insert((start, margin), taken_within);
    best.map(|(at, _)| at)
}

/// The first ring to hold a cell inside the box `low` to `high` as far as `d2`, squared. Rings
/// past the box's short side `s` keep only cells on its long one, `r^2 + s^2` away at most.
fn first_ring(d2: isize, (low, high): ((isize, isize), (isize, isize))) -> isize {
    let short = (-low.0).max(high.0).min((-low.1).max(high.1));
    let corner = short * short;
    if d2 <= 2 * corner {
        (d2 / 2).isqrt()
    } else {
        (d2 - corner).isqrt()
    }
}

/// The offsets on the square ring of Chebyshev radius `r` about a cell that lie in the box
/// `low` to `high`, which holds the cell itself.
fn ring(
    r: isize,
    (low, high): ((isize, isize), (isize, isize)),
) -> impl Iterator<Item = (isize, isize)> {
    let rows = [-r, r].map(|dy| (low.1..=high.1).contains(&dy));
    let sides = [-r, r].map(|dx| (low.0..=high.0).contains(&dx));
    let along_rows = ((-r).max(low.0)..=r.min(high.0))
        .flat_map(move |dx| [(rows[0], (dx, -r)), (rows[1] && r > 0, (dx, r))]);
    let along_sides = ((1 - r).max(low.1)..=(r - 1).min(high.1))
        .flat_map(move |dy| [(sides[0], (-r, dy)), (sides[1], (r, dy))]);
    (along_rows.chain(along_sides)).filter_map(|(inside, at)| inside.then_some(at))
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
            reach_low = reach_low.min(footprint.corner_mm - pad_mm);
            reach_high = reach_high.max(footprint.corner_mm + footprint.size_mm() + pad_mm);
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

    /// Lays `footprint` on `plate` with its corner at cell `at`, grown by the clearance.
    fn paint(&self, plate: &mut Occupied, footprint: &Footprint, at: (isize, isize)) {
        plate.paint(
            footprint,
            self.gap as usize,
            at.0 - self.gap,
            at.1 - self.gap,
        );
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
