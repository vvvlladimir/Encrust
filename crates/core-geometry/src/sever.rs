//! A model cut along a closed line by the smooth sheet through it, its own triangles split
//! where the sheet crosses them; see `docs/design/cutting.md`, "A loop".

mod cap;
mod contour;
mod even;
mod halves;
mod refine;
mod split;

use rayon::prelude::*;
use thiserror::Error;

use crate::cut_surface::loop_ring::LoopRing;
use crate::cut_surface::sheet::Sheet;
use crate::{Aabb, Bvh, CutLineError, Mesh, Scalar, Vec3};

/// A model cut in two along a closed line.
#[derive(Debug, Clone, Default)]
pub struct Severed {
    pub part: Mesh,
    /// Its last faces, as many as the seam has, are its cap.
    pub rest: Mesh,
    /// The surface the two sides meet over, facing into the part.
    pub seam: Mesh,
    /// Unit, the way the part comes off the rest.
    pub toward_part: Vec3,
    /// The faces of the model most of whose area the part took, ascending.
    pub part_faces: Vec<usize>,
}

/// Why a closed line cuts nothing off.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SeverError {
    #[error(transparent)]
    Line(#[from] CutLineError),
    /// Nothing of the model is on one side of the sheet where the line runs.
    #[error("the line cuts nothing off")]
    Missed,
    /// The surface has a hole where the sheet crosses it.
    #[error("the model is open where the line cuts it")]
    Open,
}

/// The sheet through a line, read as heights of a model's points over it.
pub(crate) struct Over {
    pub looped: LoopRing,
    pub sheet: Sheet,
}

impl Over {
    /// How far `point` stands over the sheet along the loop's normal, mm.
    fn height(&self, point: Vec3) -> Scalar {
        let frame = &self.looped.frame;
        (point - frame.origin).dot(frame.along) - self.sheet.at(frame.flat(point))
    }

    /// `point` set down on the sheet along the loop's normal.
    fn onto(&self, point: Vec3) -> Vec3 {
        point - self.looped.frame.along * self.height(point)
    }
}

/// `mesh`, welded, cut in two along the closed line through `points`, which lie on it.
///
/// [`SeverError::Line`] where the line encloses nothing or crosses itself,
/// [`SeverError::Missed`] where it parts nothing from the rest and [`SeverError::Open`]
/// where the model has a hole on the cut.
pub fn severed(mesh: &Mesh, points: &[Vec3]) -> Result<Severed, SeverError> {
    let bounds = mesh.aabb().ok_or(SeverError::Missed)?;
    let over = over(mesh, points, &bounds)?;
    let split = split::split(refine::refined(mesh, &over), &over);
    let contours = contour::Contours::of(&split, &over);
    let sides = contours.sides(&split, &over)?;
    let cap = cap::cap(&split, &contours, &sides, &over)?;
    halves::halves(mesh, &split, &sides, &cap, over.looped.frame.along)
}

/// The sheet through `points`, leaving them the way the surface of `mesh` faces there.
fn over(mesh: &Mesh, points: &[Vec3], bounds: &Aabb) -> Result<Over, CutLineError> {
    let looped = LoopRing::of(points, bounds)?;
    let bvh = Bvh::build(mesh);
    let frame = looped.frame;
    let normals: Vec<Vec3> = (looped.ring.par_iter().zip(&looped.heights))
        .map(|(corner, height)| {
            let closest = bvh.closest(frame.lift(*corner, *height))?;
            let [a, b, c] = mesh.faces[closest.face].map(|at| mesh.vertices[at as usize]);
            Some((b - a).cross(c - a).normalize_or_zero())
        })
        .map(Option::unwrap_or_default)
        .collect();
    let sheet = Sheet::over(&looped, &normals);
    Ok(Over { looped, sheet })
}

#[cfg(test)]
mod tests;
