//! What a cut along a drawn line runs along: the closed body a knife or a cut through sweeps
//! along the view, the sheet through a loop; see `docs/design/cutting.md`.

mod knife;
pub(crate) mod loop_ring;
pub(crate) mod sheet;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};
use thiserror::Error;

use rayon::prelude::*;

use crate::{Aabb, Buckets, Bvh, Mesh, Scalar, Vec2, Vec3, axes_across, extrude, triangulate};

/// A line drawn on a model to cut it along, plate millimetres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CutLine {
    pub points: Vec<Vec3>,
    pub shape: LineShape,
}

/// What a line cuts: the side of a sheet, what a loop closes round, or what a loop marks
/// straight through.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(tag = "shape", rename_all = "kebab-case")]
pub enum LineShape {
    /// An open line swept along `toward`, the way it was seen drawn.
    Knife { toward: Vec3 },
    /// A closed loop and the smooth sheet through it.
    Loop,
    /// A closed loop pressed along `toward` through the whole model.
    Through { toward: Vec3 },
}

/// Why a line cannot cut.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CutLineError {
    #[error("the line needs at least {needed} separate points, got {got}")]
    TooFewPoints { needed: usize, got: usize },
    #[error("the line crosses itself")]
    SelfCrossing,
    #[error("the loop encloses no area to cut across")]
    FlatLoop,
    #[error("the direction to cut along has no length")]
    NoDirection,
}

/// The body a line's cut takes out of a model, and how to tell its sides apart.
#[derive(Debug, Clone, Default)]
pub struct Cutter {
    /// Closed and wound outward; what of the model is inside it is the part's side.
    pub mesh: Mesh,
    /// The sheet the cut runs along.
    pub seam: Mesh,
    /// Unit, the way the part comes off the rest; none for a cut through.
    pub toward_part: Option<Vec3>,
}

/// The cutter of a knife drawn through `points`, seen along `toward`, over a model inside
/// `bounds`; see `docs/design/cutting.md`.
///
/// [`CutLineError::TooFewPoints`] where the line has too few points apart,
/// [`CutLineError::SelfCrossing`] where it crosses itself and [`CutLineError::NoDirection`]
/// where `toward` is zero.
pub fn knife_cutter(points: &[Vec3], toward: Vec3, bounds: &Aabb) -> Result<Cutter, CutLineError> {
    knife::knife(points, toward, bounds)
}

/// The cutter of the closed loop of `points` pressed along `toward` through a model inside
/// `bounds`; its errors are [`knife_cutter`]'s, and [`CutLineError::FlatLoop`] where the loop
/// encloses nothing.
pub fn through_cutter(
    points: &[Vec3],
    toward: Vec3,
    bounds: &Aabb,
) -> Result<Cutter, CutLineError> {
    knife::through(points, toward, bounds)
}

/// Nearer than this, mm, a face lies on the surface a cut ran along.
const ON_SEAM_MM: Scalar = 1e-3;

/// Nearer than this, mm, two points of a cut are one: no face is left without area, and
/// points an `f32` apart are not told apart by their order.
pub(crate) const SAME_POINT_MM: Scalar = 1e-3;

/// The face of `surface` each face of `mesh` lies on, by its centroid, or `None`: which
/// faces a cut along `surface` made.
pub fn faces_on(mesh: &Mesh, surface: &Bvh) -> Vec<Option<usize>> {
    mesh.faces
        .par_iter()
        .map(|face| {
            let [a, b, c] = face.map(|corner| mesh.vertices[corner as usize]);
            Some(surface.closest_within((a + b + c) / 3.0, ON_SEAM_MM)?.face)
        })
        .collect()
}

/// How far a cutter reaches past the model and its line on every side, mm: enough that no
/// face of it grazes the model's.
fn margin_mm(bounds: &Aabb) -> Scalar {
    1.0 + 0.05 * (bounds.maxs - bounds.mins).length()
}

/// The eight corners of `bounds`.
fn corners(bounds: &Aabb) -> impl Iterator<Item = Vec3> + '_ {
    (0..8).map(|corner| {
        let pick =
            |bit: u32, low: Scalar, high: Scalar| if corner & (1 << bit) == 0 { low } else { high };
        Vec3::new(
            pick(0, bounds.mins.x, bounds.maxs.x),
            pick(1, bounds.mins.y, bounds.maxs.y),
            pick(2, bounds.mins.z, bounds.maxs.z),
        )
    })
}

/// How far `bounds` reaches along `axis` from `from`: the least and the most.
fn span(bounds: &Aabb, from: Vec3, axis: Vec3) -> (Scalar, Scalar) {
    corners(bounds)
        .map(|corner| (corner - from).dot(axis))
        .fold((Scalar::MAX, Scalar::MIN), |(low, high), along| {
            (low.min(along), high.max(along))
        })
}

/// The box across `frame` round the model's shadow and `line`, a margin out on every side.
fn shadow(bounds: &Aabb, frame: &Frame, line: &[Vec2]) -> (Vec2, Vec2) {
    let (low, high) = (corners(bounds).map(|corner| frame.flat(corner)))
        .chain(line.iter().copied())
        .fold((Vec2::MAX, Vec2::MIN), |(low, high), point| {
            (low.min(point), high.max(point))
        });
    let margin = Vec2::splat(margin_mm(bounds));
    (low - margin, high + margin)
}

/// Square axes across `along`, and the projection of a point onto them from `origin`.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Frame {
    pub origin: Vec3,
    pub u: Vec3,
    pub v: Vec3,
    pub along: Vec3,
}

impl Frame {
    fn new(origin: Vec3, along: Vec3) -> Self {
        let (u, v) = axes_across(along);
        Self {
            origin,
            u,
            v,
            along,
        }
    }

    pub fn flat(&self, point: Vec3) -> Vec2 {
        let offset = point - self.origin;
        Vec2::new(offset.dot(self.u), offset.dot(self.v))
    }

    pub fn lift(&self, point: Vec2, height: Scalar) -> Vec3 {
        self.origin + self.u * point.x + self.v * point.y + self.along * height
    }
}

/// `points` with each run of points nearer than `apart_mm` to the one before kept once, and
/// the last dropped where it closes back on the first.
fn apart(points: impl IntoIterator<Item = Vec2>, apart_mm: Scalar, closed: bool) -> Vec<Vec2> {
    let mut kept: Vec<Vec2> = Vec::new();
    for point in points {
        if kept
            .last()
            .is_none_or(|last| last.distance(point) >= apart_mm)
        {
            kept.push(point);
        }
    }
    if closed && kept.len() > 3 && kept[0].distance(kept[kept.len() - 1]) < apart_mm {
        kept.pop();
    }
    kept
}

/// Whether two sides of the closed `ring` that do not share a corner cross; each side is
/// tried only against those in the buckets it passes through.
fn crosses_itself(ring: &[Vec2]) -> bool {
    let count = ring.len();
    let side = |index: usize| (ring[index], ring[(index + 1) % count]);
    let perimeter_mm: Scalar = (0..count).map(|at| side(at).0.distance(side(at).1)).sum();
    let mut buckets = Buckets::new((perimeter_mm / count.max(1) as Scalar).max(SAME_POINT_MM));
    for at in 0..count {
        let (start, end) = side(at);
        buckets.insert_over(start, end, &at);
    }
    (0..count).any(|first| {
        let (start, end) = side(first);
        (buckets.within(start.min(end), start.max(end)))
            .filter(|&&second| second >= first + 2 && (second + 1) % count != first)
            .any(|&second| crosses(side(first), side(second)))
    })
}

/// Whether the segments `a` and `b` cross at a point inside both.
fn crosses(a: (Vec2, Vec2), b: (Vec2, Vec2)) -> bool {
    let turn = |p: Vec2, q: Vec2, r: Vec2| (q - p).perp_dot(r - p);
    let (d1, d2) = (turn(b.0, b.1, a.0), turn(b.0, b.1, a.1));
    let (d3, d4) = (turn(a.0, a.1, b.0), turn(a.0, a.1, b.1));
    d1 * d2 < 0.0 && d3 * d4 < 0.0
}

/// The anticlockwise `ring` stood up along `frame` from `low` to `high`.
fn stood(ring: &[Vec2], frame: &Frame, low: Scalar, high: Scalar) -> Result<Mesh, CutLineError> {
    let corners: Vec<u32> = (0..ring.len() as u32).collect();
    let cap = triangulate(&corners, &[], ring);
    if cap.is_empty() {
        return Err(CutLineError::FlatLoop);
    }
    let count = ring.len();
    Ok(extrude(
        ring,
        &cap,
        |point, height| frame.lift(point, height),
        &vec![low; count],
        &vec![high; count],
    ))
}
