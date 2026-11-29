//! Flat triangles each cut into a finer grid of triangles, so a film over them can bend.

use crate::{FastMap, Scalar, Vec2};

/// Where a new point of a finer grid lies on the triangles it was cut from.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum Spot {
    /// One of the points the grid was cut from.
    Corner(u32),
    /// `t` of the way along the side from corner `from` to corner `to`, `from < to`.
    Side { from: u32, to: u32, t: Scalar },
    /// Inside a triangle, by its weights at the triangle's corners.
    Inside {
        corners: [u32; 3],
        weights: [Scalar; 3],
    },
}

/// The finer grid: its points, where each came from, and its triangles.
#[derive(Debug, Default)]
pub(super) struct Fine {
    pub points: Vec<Vec2>,
    pub spots: Vec<Spot>,
    pub faces: Vec<[u32; 3]>,
}

/// Each of `faces` over `points` cut into `level`² triangles wound as it is, the first
/// points being `points` themselves and every point a side shares made once.
pub(super) fn subdivided(points: &[Vec2], faces: &[[u32; 3]], level: u32) -> Fine {
    let mut fine = Fine {
        points: points.to_vec(),
        spots: (0..points.len() as u32).map(Spot::Corner).collect(),
        faces: Vec::with_capacity(faces.len() * (level * level) as usize),
    };
    let mut on_sides: FastMap<(u32, u32, u32), u32> = FastMap::default();
    for corners in faces {
        let mut grid: Vec<u32> = Vec::with_capacity(((level + 1) * (level + 2) / 2) as usize);
        for to_b in 0..=level {
            for to_c in 0..=level - to_b {
                grid.push(fine.grid_point(&mut on_sides, *corners, (to_b, to_c), level));
            }
        }
        // Row `to_b` of the grid starts after the rows before it, each one shorter.
        let at = |to_b: u32, to_c: u32| grid[(to_b * (2 * level + 3 - to_b) / 2 + to_c) as usize];
        for to_b in 0..level {
            for to_c in 0..level - to_b {
                fine.faces
                    .push([at(to_b, to_c), at(to_b + 1, to_c), at(to_b, to_c + 1)]);
                if to_b + to_c + 1 < level {
                    fine.faces.push([
                        at(to_b + 1, to_c),
                        at(to_b + 1, to_c + 1),
                        at(to_b, to_c + 1),
                    ]);
                }
            }
        }
    }
    fine
}

impl Fine {
    /// The point `steps` of `level` toward the second and third of `corners` from the first.
    fn grid_point(
        &mut self,
        made: &mut FastMap<(u32, u32, u32), u32>,
        corners: [u32; 3],
        (to_b, to_c): (u32, u32),
        level: u32,
    ) -> u32 {
        let [a, b, c] = corners;
        match (to_b, to_c) {
            (0, 0) => a,
            (_, 0) if to_b == level => b,
            (0, _) if to_c == level => c,
            (_, 0) => self.side(made, (a, b, to_b), level),
            (0, _) => self.side(made, (a, c, to_c), level),
            _ if to_b + to_c == level => self.side(made, (b, c, to_c), level),
            _ => {
                let weights = [level - to_b - to_c, to_b, to_c]
                    .map(|weight| weight as Scalar / level as Scalar);
                let point = corners
                    .iter()
                    .zip(weights)
                    .map(|(corner, weight)| self.points[*corner as usize] * weight)
                    .sum();
                self.add(point, Spot::Inside { corners, weights })
            }
        }
    }

    fn add(&mut self, point: Vec2, spot: Spot) -> u32 {
        self.points.push(point);
        self.spots.push(spot);
        self.points.len() as u32 - 1
    }

    /// The point `step` of `level` steps from `from` to `to`, made once for both triangles
    /// on that side, from its lower corner so both see it at the same place.
    fn side(
        &mut self,
        made: &mut FastMap<(u32, u32, u32), u32>,
        (from, to, step): (u32, u32, u32),
        level: u32,
    ) -> u32 {
        let (from, to, step) = if from < to {
            (from, to, step)
        } else {
            (to, from, level - step)
        };
        if let Some(index) = made.get(&(from, to, step)) {
            return *index;
        }
        let t = step as Scalar / level as Scalar;
        let point = self.points[from as usize].lerp(self.points[to as usize], t);
        let index = self.add(point, Spot::Side { from, to, t });
        made.insert((from, to, step), index);
        index
    }
}
