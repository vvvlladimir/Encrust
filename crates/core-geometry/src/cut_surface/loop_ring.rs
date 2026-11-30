//! A closed line as a ring across its own plane; see `docs/design/cutting.md`, "A loop".

use crate::{Aabb, Scalar, Vec2, Vec3, ring_area};

use super::{CutLineError, Frame, crosses, span};

/// Points a loop is thinned to, about: a sheet's cost does not grow with how finely the loop
/// was walked.
const LOOP_SAMPLES: Scalar = 128.0;

/// Under this share of its perimeter squared, a loop encloses no area.
const FLAT_SHARE: Scalar = 1e-4;

/// A knot up to this share of the ring's perimeter is cut out of it: a walk over a crease
/// doubles back on itself a little where the plane looks along the surface.
const KNOT_SHARE: Scalar = 0.1;

/// Rounds a loop is evened out by before it is looked at again: kinks a few of its points
/// long go, its shape stays.
const SMOOTHINGS: [usize; 3] = [4, 8, 16];

/// A loop seen along its normal: its corners anticlockwise and how high each stands.
#[derive(Debug, Clone)]
pub(crate) struct LoopRing {
    pub frame: Frame,
    pub ring: Vec<Vec2>,
    pub heights: Vec<Scalar>,
}

impl LoopRing {
    /// The loop through `points`, its normal to the side a model inside `bounds` reaches less
    /// far past.
    ///
    /// A loop that crosses itself seen so is evened out a little and looked at again.
    pub fn of(points: &[Vec3], bounds: &Aabb) -> Result<Self, CutLineError> {
        let (mut corners, perimeter) = thinned(points);
        let mut found = Self::through(&corners, perimeter, bounds);
        for rounds in SMOOTHINGS {
            // A loop of few points would lose its shape with its kinks.
            if !matches!(found, Err(CutLineError::SelfCrossing)) || 4 * rounds > corners.len() {
                break;
            }
            for _ in 0..rounds {
                corners = evened_out(&corners);
            }
            found = Self::through(&corners, perimeter, bounds);
        }
        found
    }

    fn through(corners: &[Vec3], perimeter: Scalar, bounds: &Aabb) -> Result<Self, CutLineError> {
        let mut corners = corners.to_vec();
        let count = corners.len();
        if count < 3 {
            return Err(CutLineError::TooFewPoints {
                needed: 3,
                got: count,
            });
        }
        let centre = corners.iter().sum::<Vec3>() / count as Scalar;
        let newell: Vec3 = (0..count)
            .map(|at| (corners[at] - centre).cross(corners[(at + 1) % count] - centre))
            .sum();
        if newell.length() / 2.0 < FLAT_SHARE * perimeter * perimeter {
            return Err(CutLineError::FlatLoop);
        }
        let mut normal = newell.normalize();
        let (behind, ahead) = span(bounds, centre, normal);
        if ahead > -behind {
            normal = -normal;
            corners.reverse();
        }
        let frame = Frame::new(centre, normal);
        let mut looped = Self {
            frame,
            ring: corners.iter().map(|point| frame.flat(*point)).collect(),
            heights: (corners.iter())
                .map(|point| (*point - centre).dot(normal))
                .collect(),
        };
        looped.unknot(KNOT_SHARE * perimeter)?;
        if ring_area(looped.ring.iter().copied()) <= 0.0 {
            return Err(CutLineError::FlatLoop);
        }
        Ok(looped)
    }

    /// Cuts out each knot of the ring at most `longest_mm` round; a longer one is refused.
    fn unknot(&mut self, longest_mm: Scalar) -> Result<(), CutLineError> {
        // Each turn takes a corner out, so the loop ends within the ring's count.
        while let Some((first, second)) = self.crossing() {
            let length: Scalar = (first + 1..second)
                .map(|at| self.ring[at].distance(self.ring[at + 1]))
                .sum();
            let around = self.perimeter_mm();
            if length <= longest_mm {
                self.ring.drain(first + 1..=second);
                self.heights.drain(first + 1..=second);
            } else if around - length <= longest_mm {
                self.ring = self.ring[first + 1..=second].to_vec();
                self.heights = self.heights[first + 1..=second].to_vec();
            } else {
                return Err(CutLineError::SelfCrossing);
            }
            if self.ring.len() < 3 {
                return Err(CutLineError::SelfCrossing);
            }
        }
        Ok(())
    }

    /// The first two sides of the ring that cross, by the corners they start at.
    fn crossing(&self) -> Option<(usize, usize)> {
        let count = self.ring.len();
        let side = |at: usize| (self.ring[at], self.ring[(at + 1) % count]);
        (0..count).find_map(|first| {
            (first + 2..count)
                .filter(|second| (second + 1) % count != first)
                .find(|second| crosses(side(first), side(*second)))
                .map(|second| (first, second))
        })
    }

    /// Distance from `point` to the ring, mm, and the side and the share along it nearest.
    pub fn nearest(&self, point: Vec2) -> (Scalar, usize, Scalar) {
        let count = self.ring.len();
        (0..count)
            .map(|side| {
                let (a, b) = (self.ring[side], self.ring[(side + 1) % count]);
                let along = (point - a).dot(b - a) / (b - a).length_squared().max(Scalar::EPSILON);
                let along = along.clamp(0.0, 1.0);
                (point.distance(a.lerp(b, along)), side, along)
            })
            .fold((Scalar::MAX, 0, 0.0), |best, next| {
                if next.0 < best.0 { next } else { best }
            })
    }

    /// The length round the ring across its plane, mm.
    pub fn perimeter_mm(&self) -> Scalar {
        let count = self.ring.len();
        (0..count)
            .map(|at| self.ring[at].distance(self.ring[(at + 1) % count]))
            .sum()
    }

    pub fn bounds(&self) -> (Vec2, Vec2) {
        (self.ring.iter()).fold((Vec2::MAX, Vec2::MIN), |(low, high), point| {
            (low.min(*point), high.max(*point))
        })
    }
}

/// Each corner of a closed loop moved halfway to the middle of its neighbours.
fn evened_out(corners: &[Vec3]) -> Vec<Vec3> {
    let count = corners.len();
    (0..count)
        .map(|at| {
            let (before, after) = (corners[(at + count - 1) % count], corners[(at + 1) % count]);
            corners[at].midpoint(before.midpoint(after))
        })
        .collect()
}

/// `points` as a closed loop thinned to about `LOOP_SAMPLES` points, and its perimeter, mm.
fn thinned(points: &[Vec3]) -> (Vec<Vec3>, Scalar) {
    let perimeter: Scalar = (0..points.len())
        .map(|at| points[at].distance(points[(at + 1) % points.len()]))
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
