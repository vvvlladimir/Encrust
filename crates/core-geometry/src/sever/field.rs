//! A field inside the model round a loop, one on the part's surface and nought on the rest's,
//! harmonic between; see `docs/design/cutting.md`, "The cap's field".

use rayon::prelude::*;

use crate::{Aabb, Bvh, FastMap, Mesh, Scalar, Vec3, Winding};

/// Cells along the longest side of the box at most.
const CELLS: Scalar = 64.0;

/// Sweeps of over-relaxation at most, and the change under which it has settled.
const SWEEPS: usize = 400;
const OMEGA: Scalar = 1.85;
const SETTLED: Scalar = 1e-4;

/// Rounds a value is carried out into the cells outside the model, so a point a little off it
/// still reads one.
const CARRIED: usize = 3;

/// How far past the loop the box reaches, of the loop's own size, and in cells at least.
const MARGIN_SHARE: Scalar = 0.35;
const MARGIN_CELLS: Scalar = 3.0;

/// The field on a grid of cells, their centres from `origin` a cell apart.
pub(super) struct Field {
    origin: Vec3,
    pub cell_mm: Scalar,
    size: [usize; 3],
    /// Per cell; NaN where the field does not reach.
    values: Vec<Scalar>,
    /// Per cell, the nearest over the grid the field reaches.
    nearest: Vec<u32>,
}

/// What a cell is when the field is solved.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    /// On the surface, held at its side's value.
    Held(Scalar),
    Free,
    Outside,
}

impl Field {
    /// The field over `around`, the points of a cap, on `mesh` split so each face is wholly on
    /// one side, `is_part` saying which; none where the box holds no cell of each side.
    pub fn of(
        (mesh, is_part): (&Mesh, &[bool]),
        (model, winding): (&Mesh, &Winding),
        around: &[Vec3],
    ) -> Option<Self> {
        let (origin, cell_mm, size) = grid(around)?;
        let mut field = Self {
            origin,
            cell_mm,
            size,
            values: Vec::new(),
            nearest: Vec::new(),
        };
        let near = Near::of(mesh, is_part, &field.bounds(2.0 * cell_mm));
        let cells: Vec<Cell> = (0..field.count())
            .into_par_iter()
            .map(|at| {
                let centre = field.centre(at);
                match near.side_within(centre, 0.75 * cell_mm) {
                    Some(value) => Cell::Held(value),
                    None if winding.is_inside(model, centre) => Cell::Free,
                    None => Cell::Outside,
                }
            })
            .collect();
        let held = |value: Scalar| cells.contains(&Cell::Held(value));
        if !held(0.0) || !held(1.0) {
            return None;
        }
        field.values = field.solved(&cells);
        field.carry_out(&cells);
        field.nearest = field.nearest_reached();
        Some(field)
    }

    /// The field at `point`, read between the eight cells round it; none off the grid or
    /// where a cell of them has no value.
    pub fn at(&self, point: Vec3) -> Option<Scalar> {
        let at = (point - self.origin) / self.cell_mm;
        let low = at.floor();
        let share = at - low;
        let mut total = 0.0;
        for corner in 0..8 {
            let step = [corner & 1, (corner >> 1) & 1, (corner >> 2) & 1];
            let index =
                self.index([0, 1, 2].map(|axis| low[axis] as isize + step[axis] as isize))?;
            let value = self.values[index];
            if value.is_nan() {
                return None;
            }
            let weight: Scalar = (0..3)
                .map(|axis| {
                    if step[axis] == 1 {
                        share[axis]
                    } else {
                        1.0 - share[axis]
                    }
                })
                .product();
            total += weight * value;
        }
        Some(total)
    }

    /// The middle of the cell nearest `point` the field reaches, where it does not reach
    /// `point`'s own; none off the grid.
    pub fn reached_from(&self, point: Vec3) -> Option<Vec3> {
        let cell = ((point - self.origin) / self.cell_mm).round();
        let at = self.index(cell.to_array().map(|step| step as isize))?;
        Some(self.centre(self.nearest[at] as usize))
    }

    /// The way the field rises at `point`, per mm.
    pub fn rise(&self, point: Vec3) -> Option<Vec3> {
        let half = 0.5 * self.cell_mm;
        let along = |axis: Vec3| -> Option<Scalar> {
            Some((self.at(point + axis * half)? - self.at(point - axis * half)?) / self.cell_mm)
        };
        Some(Vec3::new(along(Vec3::X)?, along(Vec3::Y)?, along(Vec3::Z)?))
    }

    fn count(&self) -> usize {
        self.size.iter().product()
    }

    fn bounds(&self, room_mm: Scalar) -> Aabb {
        let far =
            self.origin + Vec3::from(self.size.map(|cells| (cells - 1) as Scalar)) * self.cell_mm;
        Aabb::new(
            self.origin - Vec3::splat(room_mm),
            far + Vec3::splat(room_mm),
        )
    }

    fn centre(&self, at: usize) -> Vec3 {
        let [x, y, _] = self.size;
        let cell = [at % x, (at / x) % y, at / (x * y)];
        self.origin + Vec3::from(cell.map(|step| step as Scalar)) * self.cell_mm
    }

    fn index(&self, cell: [isize; 3]) -> Option<usize> {
        let [x, y, z] = self.size.map(usize::cast_signed);
        let inside = (0..3).all(|axis| (0..[x, y, z][axis]).contains(&cell[axis]));
        inside.then(|| (cell[0] + x * (cell[1] + y * cell[2])) as usize)
    }

    /// The six cells beside `at` that are on the grid.
    fn beside(&self, at: usize) -> impl Iterator<Item = usize> + '_ {
        let [x, y, _] = self.size;
        let cell = [at % x, (at / x) % y, at / (x * y)].map(usize::cast_signed);
        (0..6).filter_map(move |side| {
            let mut next = cell;
            next[side / 2] += if side % 2 == 0 { 1 } else { -1 };
            self.index(next)
        })
    }

    /// The values over `cells`: held ones as they are, free ones harmonic between, starting
    /// from the nearest held value; NaN outside.
    fn solved(&self, cells: &[Cell]) -> Vec<Scalar> {
        let mut values = self.nearest_held(cells);
        let (free, starts, beside) = self.free_cells(cells);
        for _ in 0..SWEEPS {
            let mut moved: Scalar = 0.0;
            for (at, range) in free.iter().zip(starts.windows(2)) {
                let around = &beside[range[0] as usize..range[1] as usize];
                let sum = around
                    .iter()
                    .fold(0.0, |sum, next| sum + values[*next as usize]);
                let step = OMEGA * (sum / around.len() as Scalar - values[*at as usize]);
                values[*at as usize] += step;
                moved = moved.max(step.abs());
            }
            if moved < SETTLED {
                break;
            }
        }
        values
    }

    /// The free cells with a cell inside beside them, in order, and those cells: those of the
    /// `n`th run from `starts[n]` to `starts[n + 1]`.
    fn free_cells(&self, cells: &[Cell]) -> (Vec<u32>, Vec<u32>, Vec<u32>) {
        let (mut free, mut starts, mut beside) = (Vec::new(), vec![0], Vec::new());
        for at in (0..cells.len()).filter(|at| cells[*at] == Cell::Free) {
            let before = beside.len();
            let inside = self.beside(at).filter(|next| cells[*next] != Cell::Outside);
            beside.extend(inside.map(|next| next as u32));
            if beside.len() > before {
                free.push(at as u32);
                starts.push(beside.len() as u32);
            }
        }
        (free, starts, beside)
    }

    /// Each cell inside given the value of the held cell nearest it over the grid, by a walk
    /// out from the held cells; NaN outside.
    fn nearest_held(&self, cells: &[Cell]) -> Vec<Scalar> {
        let mut values: Vec<Scalar> = (cells.iter())
            .map(|cell| match cell {
                Cell::Held(value) => *value,
                _ => Scalar::NAN,
            })
            .collect();
        let mut front: Vec<usize> = (0..cells.len())
            .filter(|at| matches!(cells[*at], Cell::Held(_)))
            .collect();
        while !front.is_empty() {
            let mut next = Vec::new();
            for at in front {
                for beside in self.beside(at).collect::<Vec<_>>() {
                    if cells[beside] == Cell::Free && values[beside].is_nan() {
                        values[beside] = values[at];
                        next.push(beside);
                    }
                }
            }
            front = next;
        }
        values
    }

    /// For each cell, the nearest cell with a value, by a walk out over the grid from those.
    fn nearest_reached(&self) -> Vec<u32> {
        let mut nearest = vec![u32::MAX; self.values.len()];
        let mut front: Vec<usize> = (0..self.values.len())
            .filter(|at| !self.values[*at].is_nan())
            .collect();
        for at in &front {
            nearest[*at] = *at as u32;
        }
        while !front.is_empty() {
            let mut next = Vec::new();
            for at in front {
                for beside in self.beside(at).collect::<Vec<_>>() {
                    if nearest[beside] == u32::MAX {
                        nearest[beside] = nearest[at];
                        next.push(beside);
                    }
                }
            }
            front = next;
        }
        nearest
    }

    /// Carries the values a few cells out past the model, each the mean of those beside it.
    fn carry_out(&mut self, cells: &[Cell]) {
        for _ in 0..CARRIED {
            let reached: Vec<(usize, Scalar)> = (0..cells.len())
                .filter(|at| cells[*at] == Cell::Outside && self.values[*at].is_nan())
                .filter_map(|at| {
                    let known: Vec<Scalar> = (self.beside(at))
                        .map(|next| self.values[next])
                        .filter(|value| !value.is_nan())
                        .collect();
                    let mean = known.iter().sum::<Scalar>() / known.len() as Scalar;
                    (!known.is_empty()).then_some((at, mean))
                })
                .collect();
            for (at, value) in reached {
                self.values[at] = value;
            }
        }
    }
}

/// The origin, cell size and cells across of a grid round `points` with room past them.
fn grid(points: &[Vec3]) -> Option<(Vec3, Scalar, [usize; 3])> {
    let first = *points.first()?;
    let (low, high) = (points.iter()).fold((first, first), |(low, high), at| {
        (low.min(*at), high.max(*at))
    });
    let longest = (high - low).max_element();
    if longest <= Scalar::EPSILON {
        return None;
    }
    let cell_mm = longest * (1.0 + 2.0 * MARGIN_SHARE) / CELLS;
    let room = Vec3::splat((MARGIN_SHARE * longest).max(MARGIN_CELLS * cell_mm));
    let (low, high) = (low - room, high + room);
    let size = ((high - low) / cell_mm)
        .ceil()
        .to_array()
        .map(|cells| cells as usize + 1);
    Some((low, cell_mm, size))
}

/// The surface near the grid, each face with its side's value.
struct Near {
    mesh: Mesh,
    value: Vec<Scalar>,
    bvh: Bvh,
}

impl Near {
    fn of(mesh: &Mesh, is_part: &[bool], bounds: &Aabb) -> Self {
        let mut landed: FastMap<u32, u32> = FastMap::default();
        let mut near = Mesh::default();
        let mut value = Vec::new();
        for (face, corners) in mesh.faces.iter().enumerate() {
            let at = corners.map(|corner| mesh.vertices[corner as usize]);
            let (low, high) = (at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]));
            if low.cmpgt(bounds.maxs).any() || high.cmplt(bounds.mins).any() {
                continue;
            }
            let ids = corners.map(|corner| {
                *landed.entry(corner).or_insert_with(|| {
                    near.vertices.push(mesh.vertices[corner as usize]);
                    (near.vertices.len() - 1) as u32
                })
            });
            near.faces.push(ids);
            value.push(if is_part[face] { 1.0 } else { 0.0 });
        }
        let bvh = Bvh::build(&near);
        Self {
            mesh: near,
            value,
            bvh,
        }
    }

    /// The value of the side whose surface lies within `reach_mm` of `point`.
    fn side_within(&self, point: Vec3, reach_mm: Scalar) -> Option<Scalar> {
        if self.mesh.faces.is_empty() {
            return None;
        }
        let closest = self.bvh.closest_within(point, reach_mm)?;
        Some(self.value[closest.face])
    }
}
