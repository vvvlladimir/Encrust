//! What a cut along a line would leave on each side, read without cutting, so it can be shown
//! while the line is drawn (`docs/design/cutting.md`, "Preview").

use core_geometry::{
    CutLine, DEFAULT_WELD_TOLERANCE, LineShape, Mesh, Vec3, Welded, Winding, in_canonical_order,
    weld,
};
use rayon::prelude::*;

use crate::cancel::Cancel;
use crate::error::VolumeError;

use super::{cut_round, swept};

/// What a cut along a line would make of a model, read before it is made.
#[derive(Debug, Clone, Default)]
pub struct LinePreview {
    /// The faces of the model the part would take, ascending indices into the mesh given.
    pub part_faces: Vec<usize>,
    /// The seam a loop cuts along; empty for a knife or a cut through.
    pub film: Mesh,
    /// The line as the cut runs: a loop walked over the surface, any other line as drawn.
    pub line: Vec<Vec3>,
}

/// What [`super::cut_along`] would give the part of `mesh` along `line`: a loop's cut itself,
/// any other line's by whether a face's centre lies inside its cutter.
///
/// [`VolumeError::CutLine`] where the line cannot cut, [`VolumeError::EmptyMesh`] for no
/// faces, [`VolumeError::CutMissed`] where a loop cuts nothing off, [`VolumeError::CutOpen`]
/// where the model is open on it and [`VolumeError::Cancelled`] when `cancel` gives up.
pub fn preview_along(
    mesh: &Mesh,
    line: &CutLine,
    cancel: Cancel<'_>,
) -> Result<LinePreview, VolumeError> {
    // Ordered as `cut_along` orders it, so a loop breaks ties as the cut will.
    let (ordered, was) = in_canonical_order(mesh);
    let welded = weld(&ordered, DEFAULT_WELD_TOLERANCE);
    if welded.mesh.faces.is_empty() {
        return Err(VolumeError::EmptyMesh);
    }
    let (part, film, line) = if line.shape == LineShape::Loop {
        let (cut, walked) = cut_round(&welded.mesh, &line.points, cancel)?;
        let mut part = vec![false; welded.mesh.faces.len()];
        for face in cut.part_faces {
            part[face] = true;
        }
        (part, cut.seam, walked)
    } else {
        let part = inside_cutter(&welded, line, cancel)?;
        (part, Mesh::default(), line.points.clone())
    };
    let mut part_faces: Vec<usize> = (original_faces(ordered.faces.len(), &welded.dropped, &part))
        .into_iter()
        .map(|face| was[face] as usize)
        .collect();
    part_faces.sort_unstable();
    Ok(LinePreview {
        part_faces,
        film,
        line,
    })
}

/// Whether the centre of each face lies inside the cutter of `line`.
fn inside_cutter(
    welded: &Welded,
    line: &CutLine,
    cancel: Cancel<'_>,
) -> Result<Vec<bool>, VolumeError> {
    let bounds = welded.mesh.aabb().ok_or(VolumeError::EmptyMesh)?;
    let cutter = swept(line, &bounds)?;
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let winding = Winding::build(&cutter.mesh);
    Ok((0..welded.mesh.faces.len())
        .into_par_iter()
        .map(|face| winding.is_inside(&cutter.mesh, centre(&welded.mesh, face)))
        .collect())
}

fn corners(mesh: &Mesh, face: usize) -> [Vec3; 3] {
    mesh.faces[face].map(|corner| mesh.vertices[corner as usize])
}

fn centre(mesh: &Mesh, face: usize) -> Vec3 {
    let [a, b, c] = corners(mesh, face);
    (a + b + c) / 3.0
}

/// The faces of the mesh before welding that `part` marks, by the faces welding dropped.
fn original_faces(count: usize, dropped: &[u32], part: &[bool]) -> Vec<usize> {
    let mut dropped = dropped.iter().map(|face| *face as usize).peekable();
    let kept = (0..count).filter(|face| {
        let is_dropped = dropped.peek() == Some(face);
        if is_dropped {
            dropped.next();
        }
        !is_dropped
    });
    kept.zip(part)
        .filter_map(|(face, in_part)| in_part.then_some(face))
        .collect()
}
