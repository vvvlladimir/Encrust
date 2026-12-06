//! A model cut along a closed line by the smooth sheet through it, its own triangles split
//! where the sheet crosses them; see `docs/design/cutting.md`, "A loop".

mod cap;
mod clear;
mod contour;
mod disc;
mod even;
mod field;
mod fit;
mod halves;
mod membrane;
mod on_line;
mod refine;
mod region;
mod split;

use rayon::prelude::*;
use thiserror::Error;

use crate::cut_surface::loop_ring::LoopRing;
use crate::cut_surface::sheet::Sheet;
use crate::{Bvh, CutLineError, Mesh, Scalar, Vec3, Winding, diagnose, ring_area};

/// How far a cap may pass through the surface and still be clean, mm.
const CLEAN_MM: Scalar = 2e-3;

/// How far the sheet goes the way the surface faces at the line, tried in turn until the cap
/// keeps inside the model: along a surface that turns sharply one lean grazes it, another not.
const LEANS: [Scalar; 3] = [1.0, 0.5, 0.0];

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
    /// How far the cap passes through the model's surface at most, mm: the sides overlap there.
    pub proud_mm: Scalar,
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

/// `mesh`, welded, cut in two along the closed line through `points`, which lie on it; `bvh`
/// is its hierarchy. `crossed` is the edge of `mesh` each point lies on where a walk over it
/// crossed one, lower corner first, by index; empty where none is known.
///
/// [`SeverError::Line`] where the line encloses nothing or crosses itself,
/// [`SeverError::Missed`] where it parts nothing from the rest and [`SeverError::Open`]
/// where the model has a hole on the cut.
pub fn severed(
    mesh: &Mesh,
    bvh: &Bvh,
    points: &[Vec3],
    crossed: &[Option<[u32; 2]>],
) -> Result<Severed, SeverError> {
    let line = Line { points, crossed };
    if let Some(cut) = region::on_region(mesh, bvh, line) {
        return Ok(cut);
    }
    severed_with(mesh, bvh, line, None, &Ok)
}

/// A closed line on a mesh: its points, and the edge each lies on where a walk crossed one.
#[derive(Clone, Copy)]
struct Line<'a> {
    points: &'a [Vec3],
    /// By index, as many as the points or none.
    crossed: &'a [Option<[u32; 2]>],
}

impl Line<'_> {
    /// The edge point `at` lies on, where known.
    fn crossed_at(&self, at: usize) -> Option<[u32; 2]> {
        self.crossed.get(at).copied().flatten()
    }
}

/// [`severed`] with `model` read for what is inside it, `mesh` being a region cut out of it,
/// or `mesh` alone where none; each cut `finish`ed before it is judged.
fn severed_with(
    mesh: &Mesh,
    bvh: &Bvh,
    line: Line<'_>,
    model: Option<(&Mesh, &Winding)>,
    finish: &dyn Fn(Severed) -> Result<Severed, SeverError>,
) -> Result<Severed, SeverError> {
    let whole = model.map_or(mesh, |(model, _)| model);
    let bounds = whole.aabb().ok_or(SeverError::Missed)?;
    let looped = LoopRing::of(line.points, &bounds)?;
    let normals = normals(mesh, bvh, &looped);
    let (points, crossed) = clockwise(line, &looped);
    let line = Line {
        points: &points,
        crossed: &crossed,
    };
    let bordered = model.is_some();
    let on_line = on_line::split_along(mesh, bvh, (line, &looped), bordered);
    let over = |lean: Scalar| Over {
        sheet: Sheet::over(&looped, &normals, lean),
        looped: looped.clone(),
    };
    let winding = (on_line.as_ref()).and_then(|_| model.is_none().then(|| Winding::build(mesh)));
    let read = model.or_else(|| winding.as_ref().map(|winding| (mesh, winding)));
    if let Some(cut) =
        (on_line.as_ref()).and_then(|split| on_own_line((mesh, split), &over, read, finish))
    {
        return Ok(cut);
    }
    // The sheet splits faces wherever it crosses them: a region's border among them.
    if bordered {
        return Err(SeverError::Missed);
    }
    leaned(|lean| {
        let over = over(lean);
        let split = split::split(refine::refined(mesh, &over), &over);
        finish(severed_by(mesh, &split, &over, None)?)
    })
}

/// `mesh` cut where the line's own `split` parts it, at the first lean leaving both sides
/// sound; `model` read for what is inside it.
fn on_own_line(
    (mesh, split): (&Mesh, &split::Split),
    over: &dyn Fn(Scalar) -> Over,
    model: Option<(&Mesh, &Winding)>,
    finish: &dyn Fn(Severed) -> Result<Severed, SeverError>,
) -> Option<Severed> {
    // A loop over a flat face caps onto that face itself: the sheet's cut is taken instead.
    let sound = |cut: &Severed| diagnose(&cut.part).is_sound() && diagnose(&cut.rest).is_sound();
    leaned(|lean| {
        let cut = finish(severed_by(mesh, split, &over(lean), model)?)?;
        if sound(&cut) {
            Ok(cut)
        } else {
            Err(SeverError::Missed)
        }
    })
    .ok()
}

/// The cut `cut` makes leaning as [`LEANS`] says, the first cleanly, or else the cleanest;
/// the first lean's error where no lean cuts.
fn leaned(cut: impl Fn(Scalar) -> Result<Severed, SeverError>) -> Result<Severed, SeverError> {
    let mut best = cut(LEANS[0]);
    for lean in &LEANS[1..] {
        if best.as_ref().is_ok_and(|best| best.proud_mm <= CLEAN_MM) {
            break;
        }
        if let Ok(cut) = cut(*lean)
            && !best
                .as_ref()
                .is_ok_and(|best| best.proud_mm <= cut.proud_mm)
        {
            best = Ok(cut);
        }
    }
    best
}

/// `line` running clockwise seen from over the sheet, as a cut round material does: its points
/// and the edge each lies on.
fn clockwise(line: Line<'_>, looped: &LoopRing) -> (Vec<Vec3>, Vec<Option<[u32; 2]>>) {
    let mut points = line.points.to_vec();
    let mut crossed: Vec<_> = (0..points.len()).map(|at| line.crossed_at(at)).collect();
    if ring_area(points.iter().map(|point| looped.frame.flat(*point))) > 0.0 {
        points.reverse();
        crossed.reverse();
    }
    (points, crossed)
}

/// `mesh` cut where `split` parts it, capped on the sheet, or on the field between the sides
/// where `model` is `mesh` read for what is inside it.
fn severed_by(
    mesh: &Mesh,
    split: &split::Split,
    over: &Over,
    model: Option<(&Mesh, &Winding)>,
) -> Result<Severed, SeverError> {
    let contours = contour::Contours::of(split, over);
    let sides = contours.sides(split, over)?;
    let cap = cap::cap(split, (&contours, &sides), over, model)?;
    halves::halves(mesh, split, &sides, &cap, over.looped.frame.along)
}

/// The way the surface of `mesh` faces at each corner of `looped`.
fn normals(mesh: &Mesh, bvh: &Bvh, looped: &LoopRing) -> Vec<Vec3> {
    (looped.ring.par_iter().zip(&looped.heights))
        .map(|(corner, height)| {
            let closest = bvh.closest(looped.frame.lift(*corner, *height))?;
            let [a, b, c] = mesh.faces[closest.face].map(|at| mesh.vertices[at as usize]);
            Some((b - a).cross(c - a).normalize_or_zero())
        })
        .map(Option::unwrap_or_default)
        .collect()
}

#[cfg(test)]
mod tests;
