//! The smooth sheet through a loop, one height over each point of its plane; see
//! `docs/design/cutting.md`, "A loop".

use crate::ring::BandedRing;
use crate::{Scalar, Vec2, Vec3};

use super::loop_ring::LoopRing;

/// Cells across the loop's longest side, and cells of margin past it.
const CELLS: Scalar = 64.0;
const MARGIN: Scalar = 13.0;

/// How hard the sheet is held to the line where it runs, and to the way the surface leans
/// beside it, against one for each neighbouring cell.
const HELD: Scalar = 20.0;
const LEANT: Scalar = 0.5;

/// The steepest the sheet leaves the loop, radians: the surface's own lean past that.
const STEEPEST: Scalar = 0.8;

/// Sweeps of the relaxation at most, its step, the best one for a grid about this wide, and
/// the move, mm, under which a sweep has settled.
const SWEEPS: usize = 400;
const STEP: Scalar = 1.93;
const SETTLED_MM: Scalar = 1e-5;

/// Heights over the cells of a grid across a loop's plane.
#[derive(Debug)]
pub(crate) struct Sheet {
    low: Vec2,
    pub cell_mm: Scalar,
    width: usize,
    height: usize,
    heights: Vec<Scalar>,
}

/// What the sheet is drawn to: a target height a cell, and how hard.
struct Drawn {
    weight: Vec<Scalar>,
    height: Vec<Scalar>,
}

impl Sheet {
    /// The sheet through `looped`, leaving it outward the way the surface's `normals` at its
    /// corners point, `lean` of that way.
    pub fn over(looped: &LoopRing, normals: &[Vec3], lean: Scalar) -> Self {
        let (low, high) = looped.bounds();
        let cell_mm = (high - low).max_element() / CELLS;
        let size = (high - low) / cell_mm + Vec2::splat(2.0 * MARGIN);
        let mut sheet = Self {
            low: low - Vec2::splat(MARGIN * cell_mm),
            cell_mm,
            width: size.x.ceil() as usize + 1,
            height: size.y.ceil() as usize + 1,
            heights: Vec::new(),
        };
        let mut drawn = sheet.held(looped);
        sheet.lean(&mut drawn, looped, &leans(looped, normals, lean));
        sheet.relax(&drawn);
        sheet
    }

    /// The sheet's height at `point`, straight between cells, level past the grid.
    pub fn at(&self, point: Vec2) -> Scalar {
        let last = Vec2::new(self.width as Scalar - 1.001, self.height as Scalar - 1.001);
        let place = ((point - self.low) / self.cell_mm).clamp(Vec2::ZERO, last);
        let (column, row) = (place.x as usize, place.y as usize);
        let part = place - place.floor();
        let at = row * self.width + column;
        let row_at =
            |at: usize| self.heights[at] + (self.heights[at + 1] - self.heights[at]) * part.x;
        let (near, far) = (row_at(at), row_at(at + self.width));
        near + (far - near) * part.y
    }

    /// The cells the line runs through drawn to its heights.
    fn held(&self, looped: &LoopRing) -> Drawn {
        let cells = self.width * self.height;
        let mut sums = vec![(0.0, 0.0); cells];
        let count = looped.ring.len();
        for from in 0..count {
            let to = (from + 1) % count;
            let length = looped.ring[from].distance(looped.ring[to]);
            // Four steps a cell, so no cell the line runs through is missed.
            let steps = ((4.0 * length / self.cell_mm).ceil() as usize).max(1);
            for step in 0..steps {
                let along = step as Scalar / steps as Scalar;
                let point = looped.ring[from].lerp(looped.ring[to], along);
                let height =
                    looped.heights[from] + (looped.heights[to] - looped.heights[from]) * along;
                let place = (point - self.low) / self.cell_mm;
                let part = place - place.floor();
                let at = place.y as usize * self.width + place.x as usize;
                let corners = [
                    (at, (1.0 - part.x) * (1.0 - part.y)),
                    (at + 1, part.x * (1.0 - part.y)),
                    (at + self.width, (1.0 - part.x) * part.y),
                    (at + self.width + 1, part.x * part.y),
                ];
                for (cell, share) in corners {
                    let (weight, sum): &mut (Scalar, Scalar) = &mut sums[cell];
                    *weight += share;
                    *sum += share * height;
                }
            }
        }
        let weight = sums.iter().map(|(weight, _)| HELD * weight.min(1.0));
        let height = sums
            .iter()
            .map(|(weight, sum)| if *weight > 0.0 { sum / weight } else { 0.0 });
        Drawn {
            weight: weight.collect(),
            height: height.collect(),
        }
    }

    /// The cells outside the line drawn to the surface's lean where it is nearest.
    fn lean(&self, drawn: &mut Drawn, looped: &LoopRing, leans: &[Scalar]) {
        let count = looped.ring.len();
        let ring = BandedRing::of(looped.ring.clone());
        for at in 0..drawn.weight.len() {
            let cell = Vec2::new((at % self.width) as Scalar, (at / self.width) as Scalar);
            let point = self.low + cell * self.cell_mm;
            if drawn.weight[at] > 0.0 || ring.contains(point) {
                continue;
            }
            let (off, from, along) = looped.nearest(point);
            let to = (from + 1) % count;
            let between = |values: &[Scalar]| values[from] + (values[to] - values[from]) * along;
            drawn.weight[at] = LEANT;
            drawn.height[at] = between(&looped.heights) + off * between(leans).tan();
        }
    }

    /// Heights as level as `drawn` lets them be, by successive over-relaxation.
    fn relax(&mut self, drawn: &Drawn) {
        let (width, height) = (self.width, self.height);
        let mut heights = vec![0.0; width * height];
        for _ in 0..SWEEPS {
            let mut moved: Scalar = 0.0;
            for row in 0..height {
                for column in 0..width {
                    let at = row * width + column;
                    let mut sum = drawn.weight[at] * drawn.height[at];
                    let mut weight = drawn.weight[at];
                    let mut beside = |there: bool, other: usize| {
                        if there {
                            sum += heights[other];
                            weight += 1.0;
                        }
                    };
                    beside(column > 0, at.wrapping_sub(1));
                    beside(column + 1 < width, at + 1);
                    beside(row > 0, at.wrapping_sub(width));
                    beside(row + 1 < height, at + width);
                    let step = STEP * (sum / weight - heights[at]);
                    heights[at] += step;
                    moved = moved.max(step.abs());
                }
            }
            if moved < SETTLED_MM {
                break;
            }
        }
        self.heights = heights;
    }
}

/// How steeply the surface's `normals` climb out of the loop at each corner, radians, evened
/// out over a sixteenth of the loop either way.
fn leans(looped: &LoopRing, normals: &[Vec3], share: Scalar) -> Vec<Scalar> {
    let count = looped.ring.len();
    let raw: Vec<Scalar> = (0..count)
        .map(|at| {
            let along = looped.ring[(at + 1) % count] - looped.ring[(at + count - 1) % count];
            let out = Vec2::new(along.y, -along.x).normalize_or_zero();
            let normal = normals.get(at).copied().unwrap_or_default();
            let outward = normal.dot(looped.frame.u) * out.x + normal.dot(looped.frame.v) * out.y;
            let climb = normal.dot(looped.frame.along).atan2(outward.max(0.0));
            climb.clamp(-STEEPEST, STEEPEST)
        })
        .collect();
    let reach = (count / 16).max(1).min((count - 1) / 2);
    (0..count)
        .map(|at| {
            let window = (0..=2 * reach).map(|step| raw[(at + count + step - reach) % count]);
            share * window.sum::<Scalar>() / (2 * reach + 1) as Scalar
        })
        .collect()
}
