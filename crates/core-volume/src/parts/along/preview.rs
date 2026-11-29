//! What a cut along a line would leave on each side, read without cutting, so it can be shown
//! while the line is drawn (`docs/design/cutting.md`, "Preview").

use core_geometry::{
    Adjacency, Bvh, Components, CutLine, DEFAULT_WELD_TOLERANCE, LineShape, Mesh, Scalar, Vec3,
    Winding, cutter, weld,
};
use rayon::prelude::*;

use crate::cancel::Cancel;
use crate::error::VolumeError;

use super::cut_points;

/// What a cut along a line would make of a model, read before it is made.
#[derive(Debug, Clone, Default)]
pub struct LinePreview {
    /// The faces of the model the part would take, ascending indices into the mesh given.
    pub part_faces: Vec<usize>,
    /// The film a loop spans, no further than the loop; empty for a knife or a cut through.
    pub film: Mesh,
    /// The line as the cut runs: a loop walked over the surface, any other line as drawn.
    pub line: Vec<Vec3>,
}

/// What [`super::cut_along`] would give the part of `mesh` along `line`, by the same cutter:
/// each face by whether its centre lies inside it, a loop's pieces by whether the film or the
/// skirt round it bounds them.
///
/// [`VolumeError::CutLine`] where the line cannot cut, [`VolumeError::EmptyMesh`] for no
/// faces and [`VolumeError::Cancelled`] when `cancel` gives up.
pub fn preview_along(
    mesh: &Mesh,
    line: &CutLine,
    cancel: Cancel<'_>,
) -> Result<LinePreview, VolumeError> {
    let welded = weld(mesh, DEFAULT_WELD_TOLERANCE);
    let bounds = welded.mesh.aabb().ok_or(VolumeError::EmptyMesh)?;
    let adjacency =
        matches!(line.shape, LineShape::Loop { .. }).then(|| Adjacency::of(&welded.mesh));
    let points = cut_points(&welded.mesh, adjacency.as_ref(), line, cancel)?;
    let cutter = cutter(
        &CutLine {
            points: points.clone(),
            shape: line.shape,
        },
        &bounds,
    )?;
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    let winding = Winding::build(&cutter.mesh);
    let inside: Vec<bool> = (0..welded.mesh.faces.len())
        .into_par_iter()
        .map(|face| winding.is_inside(&cutter.mesh, centre(&welded.mesh, face)))
        .collect();
    let part = match adjacency {
        Some(adjacency) if cutter.film_faces > 0 => {
            let seam = Seam {
                bvh: Bvh::build(&cutter.seam),
                film_faces: cutter.film_faces,
            };
            film_side(&welded.mesh, &adjacency, inside, &seam)
        }
        _ => inside,
    };
    let film = Mesh::new(
        cutter.seam.vertices.clone(),
        cutter.seam.faces[..cutter.film_faces].to_vec(),
    );
    Ok(LinePreview {
        part_faces: original_faces(mesh.faces.len(), &welded.dropped, &part),
        film,
        line: points,
    })
}

/// The surface a loop's cut runs along: its first `film_faces` faces span the loop.
struct Seam {
    bvh: Bvh,
    film_faces: usize,
}

/// `inside` with each piece of it kept only where more of its rim lies on the film than on
/// the skirt, as the cut sorts its pieces: a piece the skirt or the walls alone cut belongs to
/// the rest.
fn film_side(mesh: &Mesh, adjacency: &Adjacency, mut inside: Vec<bool>, seam: &Seam) -> Vec<bool> {
    let mut pieces = Components::new(mesh.faces.len());
    let mut rim = Vec::new();
    for face in (0..mesh.faces.len()).filter(|face| inside[*face]) {
        for next in adjacency.neighbours(face) {
            if inside[*next as usize] {
                pieces.union(face as u32, *next);
            } else {
                rim.push(face);
            }
        }
    }
    let (labels, count) = pieces.labels();
    let mut film_area: Vec<(Scalar, Scalar)> = vec![(0.0, 0.0); count];
    rim.dedup();
    for face in rim {
        let Some(on_film) = seam_side(mesh, face, seam) else {
            continue;
        };
        let area = mesh.triangle(face).map_or(0.0, |triangle| triangle.area());
        let sums = &mut film_area[labels[face] as usize];
        if on_film {
            sums.0 += area;
        } else {
            sums.1 += area;
        }
    }
    for (face, kept) in inside.iter_mut().enumerate() {
        let (film, skirt) = film_area[labels[face] as usize];
        *kept &= film > skirt;
    }
    inside
}

/// Whether the seam crosses `face` on the film rather than the skirt; `None` where the seam
/// passes further from its centre than its longest side, so a wall of the cutter crosses it.
fn seam_side(mesh: &Mesh, face: usize, seam: &Seam) -> Option<bool> {
    let [a, b, c] = corners(mesh, face);
    let reach = a.distance(b).max(b.distance(c)).max(c.distance(a));
    let closest = seam.bvh.closest_within(centre(mesh, face), reach)?;
    Some(closest.face < seam.film_faces)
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
