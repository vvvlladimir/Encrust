//! A film spanned over a closed loop, carried out flat past the model, and the cutter
//! standing on it; see `docs/design/cutting.md`, "Cut along a line".

use rayon::prelude::*;

use crate::{Aabb, Mesh, Scalar, Vec2, Vec3, extrude, ring_area, ring_contains, triangulate};

use super::subdivide::{Spot, subdivided};
use super::{CutLineError, Cutter, Frame, crosses_itself, margin_mm, shadow, span};

/// Points a loop is thinned to, about: the film's cost does not grow with how finely the
/// loop was walked.
const LOOP_SAMPLES: Scalar = 128.0;

/// Times a side of the film's triangles is cut at most.
const MOST_DIVISIONS: u32 = 8;

/// Under this share of its perimeter squared, a loop encloses no area.
const FLAT_SHARE: Scalar = 1e-4;

/// The cutter on the side of the loop `points` the model reaches less far past: everything
/// beyond the film over the loop, and beyond the flat skirt carrying it out past the model.
pub(super) fn looped(
    points: &[Vec3],
    bulge: Scalar,
    bounds: &Aabb,
) -> Result<Cutter, CutLineError> {
    let (mut loop_points, perimeter) = thinned(points);
    let count = loop_points.len();
    if count < 3 {
        return Err(CutLineError::TooFewPoints {
            needed: 3,
            got: count,
        });
    }
    let centre = loop_points.iter().sum::<Vec3>() / count as Scalar;
    let newell: Vec3 = (0..count)
        .map(|index| (loop_points[index] - centre).cross(loop_points[(index + 1) % count] - centre))
        .sum();
    if newell.length() / 2.0 < FLAT_SHARE * perimeter * perimeter {
        return Err(CutLineError::FlatLoop);
    }
    let mut normal = newell.normalize();
    let (behind, ahead) = span(bounds, centre, normal);
    if ahead > -behind {
        normal = -normal;
        loop_points.reverse();
    }
    let frame = Frame::new(centre, normal);
    let ring: Vec<Vec2> = loop_points.iter().map(|point| frame.flat(*point)).collect();
    let heights: Vec<Scalar> = (loop_points.iter())
        .map(|point| (*point - centre).dot(normal))
        .collect();
    if crosses_itself(&ring) {
        return Err(CutLineError::SelfCrossing);
    }
    let sheet = Sheet::over(&ring, &heights, bounds, &frame, perimeter / LOOP_SAMPLES)?;
    Ok(sheet.cutter(&frame, bulge, bounds))
}

/// `points` as a closed loop thinned to about `LOOP_SAMPLES` points, and its perimeter, mm.
fn thinned(points: &[Vec3]) -> (Vec<Vec3>, Scalar) {
    let perimeter: Scalar = (0..points.len())
        .map(|index| points[index].distance(points[(index + 1) % points.len()]))
        .sum();
    let step_mm = perimeter / LOOP_SAMPLES;
    let mut kept: Vec<Vec3> = Vec::new();
    for point in points {
        if kept
            .last()
            .is_none_or(|last| last.distance(*point) >= step_mm)
        {
            kept.push(*point);
        }
    }
    if kept.len() > 3 && kept[0].distance(kept[kept.len() - 1]) < step_mm {
        kept.pop();
    }
    (kept, perimeter)
}

/// The film and its skirt across the loop's frame: points, their heights along the
/// normal, and triangles, those over the loop first.
struct Sheet {
    points: Vec<Vec2>,
    heights: Vec<Scalar>,
    /// Each point's distance in from the loop, mm; zero on it and past it.
    inward: Vec<Scalar>,
    faces: Vec<[u32; 3]>,
    film_faces: usize,
}

impl Sheet {
    /// The loop `ring` at `heights` spanned by a film, cut fine enough to bend every
    /// `step_mm` or so, and carried out at height zero to a square round the model.
    fn over(
        ring: &[Vec2],
        heights: &[Scalar],
        bounds: &Aabb,
        frame: &Frame,
        step_mm: Scalar,
    ) -> Result<Self, CutLineError> {
        let count = ring.len() as u32;
        let mut points = ring.to_vec();
        points.extend(square_round(ring, bounds, frame));
        let loop_corners: Vec<u32> = (0..count).collect();
        let film = triangulate(&loop_corners, &[], &points);
        let skirt = triangulate(
            &[count, count + 1, count + 2, count + 3],
            &[&loop_corners],
            &points,
        );
        if film.is_empty() || ring_area(ring.iter().copied()) <= 0.0 {
            return Err(CutLineError::FlatLoop);
        }
        let longest = (film.iter())
            .flat_map(|[a, b, c]| [(*a, *b), (*b, *c), (*c, *a)])
            .map(|(a, b)| points[a as usize].distance(points[b as usize]))
            .fold(0.0, Scalar::max);
        let level = ((longest / step_mm).ceil() as u32).clamp(1, MOST_DIVISIONS);
        let film_faces = film.len() * (level * level) as usize;
        let fine = subdivided(&points, &[film, skirt].concat(), level);
        let edge = Edge { ring, heights };
        let (heights, inward): (Vec<Scalar>, Vec<Scalar>) = (fine.points.par_iter())
            .zip(fine.spots.par_iter())
            .map(|(point, spot)| edge.height_and_inward(*point, *spot))
            .unzip();
        Ok(Self {
            points: fine.points,
            heights,
            inward,
            faces: fine.faces,
            film_faces,
        })
    }

    /// The cutter standing on the sheet domed by `bulge`, reaching past the model.
    fn cutter(mut self, frame: &Frame, bulge: Scalar, bounds: &Aabb) -> Cutter {
        let reach = self.inward.iter().copied().fold(0.0, Scalar::max);
        if reach > 0.0 {
            for (height, inward) in self.heights.iter_mut().zip(&self.inward) {
                let share = inward / reach;
                *height += bulge * reach * share * (2.0 - share);
            }
        }
        let (_, ahead) = span(bounds, frame.origin, frame.along);
        let highest = self.heights.iter().copied().fold(ahead, Scalar::max);
        let top = vec![highest + margin_mm(bounds); self.points.len()];
        let lift = |point: Vec2, height: Scalar| frame.lift(point, height);
        let mesh = extrude(&self.points, &self.faces, lift, &self.heights, &top);
        let seam_points = (self.points.iter().zip(&self.heights))
            .map(|(point, height)| lift(*point, *height))
            .collect();
        Cutter {
            mesh,
            seam: Mesh::new(seam_points, self.faces),
            film_faces: self.film_faces,
            toward_part: Some(frame.along),
        }
    }
}

/// The square, anticlockwise, round `ring` and the model's shadow in `frame`.
fn square_round(ring: &[Vec2], bounds: &Aabb, frame: &Frame) -> [Vec2; 4] {
    let (low, high) = shadow(bounds, frame, ring);
    [
        low,
        Vec2::new(high.x, low.y),
        high,
        Vec2::new(low.x, high.y),
    ]
}

/// The loop as the film's edge: where it is and how high each of its points stands.
struct Edge<'a> {
    ring: &'a [Vec2],
    heights: &'a [Scalar],
}

impl Edge<'_> {
    /// The film's height at `point` and how far in from the loop it is: mean value
    /// coordinates inside the loop (Floater 2003), straight between corners elsewhere.
    fn height_and_inward(&self, point: Vec2, spot: Spot) -> (Scalar, Scalar) {
        let count = self.ring.len() as u32;
        // The skirt's square corners come after the loop's, at height zero.
        let height = |corner: u32| self.heights.get(corner as usize).copied().unwrap_or(0.0);
        let along = |from: u32, to: u32, t: Scalar| height(from) + (height(to) - height(from)) * t;
        match spot {
            Spot::Corner(corner) => (height(corner), 0.0),
            Spot::Side { from, to, t }
                if to < count && (to - from == 1 || to - from == count - 1) =>
            {
                (along(from, to, t), 0.0)
            }
            _ if ring_contains(self.ring.iter().copied(), point) => {
                (self.mean_value(point), self.distance(point))
            }
            Spot::Side { from, to, t } => (along(from, to, t), 0.0),
            Spot::Inside { corners, weights } => {
                let blended = (corners.iter().zip(weights))
                    .map(|(corner, weight)| height(*corner) * weight)
                    .sum();
                (blended, 0.0)
            }
        }
    }

    /// The loop's heights blended at `point` inside it by mean value coordinates.
    fn mean_value(&self, point: Vec2) -> Scalar {
        let count = self.ring.len();
        let offsets: Vec<Vec2> = self.ring.iter().map(|corner| *corner - point).collect();
        let lengths: Vec<Scalar> = offsets.iter().map(|offset| offset.length()).collect();
        if let Some(corner) = lengths.iter().position(|length| *length < Scalar::EPSILON) {
            return self.heights[corner];
        }
        // tan of half the angle each side of the loop spans seen from `point`.
        let half_tan: Vec<Scalar> = (0..count)
            .map(|index| {
                let next = (index + 1) % count;
                let (a, b) = (offsets[index], offsets[next]);
                let across = lengths[index] * lengths[next] + a.dot(b);
                if across.abs() < Scalar::EPSILON {
                    0.0
                } else {
                    a.perp_dot(b) / across
                }
            })
            .collect();
        let (weighted, total) = (0..count)
            .map(|index| {
                let weight =
                    (half_tan[(index + count - 1) % count] + half_tan[index]) / lengths[index];
                (weight * self.heights[index], weight)
            })
            .fold((0.0, 0.0), |(sum, all), (part, weight)| {
                (sum + part, all + weight)
            });
        if total.abs() < Scalar::EPSILON {
            0.0
        } else {
            weighted / total
        }
    }

    /// How far `point` is from the nearest side of the loop, mm.
    fn distance(&self, point: Vec2) -> Scalar {
        let count = self.ring.len();
        (0..count)
            .map(|index| {
                let (a, b) = (self.ring[index], self.ring[(index + 1) % count]);
                let along = (point - a).dot(b - a) / (b - a).length_squared().max(Scalar::EPSILON);
                point.distance(a + (b - a) * along.clamp(0.0, 1.0))
            })
            .fold(Scalar::MAX, Scalar::min)
    }
}
