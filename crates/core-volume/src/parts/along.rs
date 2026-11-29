//! A model cut along a line drawn on it: a knife, a loop or a loop pressed through; see
//! `docs/design/cutting.md`, "Cut along a line".

mod preview;

use std::ops::ControlFlow;

use core_geometry::{
    Adjacency, Bvh, CutLine, Cutter, DEFAULT_WELD_TOLERANCE, LineShape, Mat4, Mesh, Scalar,
    SurfacePathError, SurfacePoint, Vec3, cutter, faces_on, surface_path, weld,
};
use rayon::prelude::*;

use crate::cancel::Cancel;
use crate::error::VolumeError;

use super::cutter::{PartedOff, cut_sorted, parted, solid_of, split_by};

pub use preview::{LinePreview, preview_along};

/// A model cut in two along a line, and the way its part comes off.
#[derive(Debug, Clone, Default)]
pub struct LineCut {
    pub parted: PartedOff,
    /// Unit, from the rest across the seam into the part; none for a cut through.
    pub toward_part: Option<Vec3>,
    /// The surface the cut ran along, carried out past the model.
    pub seam: Mesh,
}

/// Cuts `mesh` along `line`, in the coordinates `mesh` is in, a loop walked over its surface
/// from point to point first.
///
/// [`VolumeError::CutLine`] where the line cannot cut, [`VolumeError::CutMissed`] where it
/// leaves nothing on one side, [`VolumeError::Csg`] where the exact cut cannot read the model
/// and [`VolumeError::Cancelled`] when `cancel` gives up.
pub fn cut_along(mesh: &Mesh, line: &CutLine, cancel: Cancel<'_>) -> Result<LineCut, VolumeError> {
    let welded = weld(mesh, DEFAULT_WELD_TOLERANCE).mesh;
    let bounds = welded.aabb().ok_or(VolumeError::EmptyMesh)?;
    let (body, cutter) = rayon::join(
        || solid_of(&welded),
        || -> Result<Cutter, VolumeError> {
            let adjacency =
                matches!(line.shape, LineShape::Loop { .. }).then(|| Adjacency::of(&welded));
            let points = cut_points(&welded, adjacency.as_ref(), line, cancel)?;
            Ok(cutter(
                &CutLine {
                    points,
                    shape: line.shape,
                },
                &bounds,
            )?)
        },
    );
    let (body, cutter) = (body?, cutter?);
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let parted = if cutter.film_faces == 0 {
        let (part, rest) = split_by(&body, &solid_of(&cutter.mesh)?)?;
        parted(part, rest, &VolumeError::CutMissed)?
    } else {
        let seam = Bvh::build(&cutter.seam);
        let is_part =
            |piece: &Mesh, in_cutter: bool| in_cutter && on_film(piece, &seam, cutter.film_faces);
        cut_sorted(&body, &cutter.mesh, is_part, &VolumeError::CutMissed)?
    };
    Ok(LineCut {
        parted,
        toward_part: cutter.toward_part,
        seam: cutter.seam,
    })
}

/// Whether more of `piece`'s surface on the seam lies on the film over the loop than on the
/// skirt round it: a piece the skirt alone cut off the rest belongs to the rest.
fn on_film(piece: &Mesh, seam: &Bvh, film_faces: usize) -> bool {
    let (on_film, on_skirt) = (faces_on(piece, seam).par_iter().zip(&piece.faces))
        .filter_map(|(on, face)| {
            let [a, b, c] = face.map(|corner| piece.vertices[corner as usize]);
            Some((on.as_ref()? < &film_faces, (b - a).cross(c - a).length()))
        })
        .map(|(film, area)| if film { (area, 0.0) } else { (0.0, area) })
        .reduce(|| (0.0, 0.0), |a, b| (a.0 + b.0, a.1 + b.1));
    on_film > on_skirt
}

/// The points a cut along `line` runs through: a loop walked over `mesh` by `adjacency`, its
/// faces' neighbours, and any other line as drawn.
fn cut_points(
    mesh: &Mesh,
    adjacency: Option<&Adjacency>,
    line: &CutLine,
    cancel: Cancel<'_>,
) -> Result<Vec<Vec3>, VolumeError> {
    match (line.shape, adjacency) {
        (LineShape::Loop { .. }, Some(adjacency)) => {
            walked_round(mesh, adjacency, &line.points, cancel)
        }
        _ => Ok(line.points.clone()),
    }
}

/// The closed loop through `points` walked over `mesh`'s surface from each to the next; a
/// step between surfaces no edge joins is taken straight.
fn walked_round(
    mesh: &Mesh,
    adjacency: &Adjacency,
    points: &[Vec3],
    cancel: Cancel<'_>,
) -> Result<Vec<Vec3>, VolumeError> {
    let bvh = Bvh::build(mesh);
    let on_surface: Vec<SurfacePoint> = points
        .iter()
        .filter_map(|point| bvh.closest(*point))
        .map(|closest| SurfacePoint {
            face: closest.face,
            point: closest.point,
        })
        .collect();
    let count = on_surface.len();
    let mut walked = Vec::new();
    for (index, from) in on_surface.iter().enumerate() {
        let to = on_surface[(index + 1) % count];
        let mut watch = |_: Scalar| {
            if cancel.asked() {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        match surface_path(mesh, adjacency, Mat4::IDENTITY, *from, to, &mut watch) {
            Ok(path) => walked.extend(&path.points[..path.points.len().saturating_sub(1)]),
            Err(SurfacePathError::Stopped) => return Err(VolumeError::Cancelled),
            Err(SurfacePathError::Unreachable { .. } | SurfacePathError::FaceOutOfRange { .. }) => {
                walked.push(from.point);
            }
        }
    }
    Ok(walked)
}
