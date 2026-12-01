//! What closes both sides over a cut: the rings it runs along filled on the sheet.

use crate::section::{closed_rings, fill_rings};
use crate::{FastMap, Scalar, Vec2, Vec3, triangulate};

use super::clear::cleared;
use super::contour::{Contours, Sides};
use super::even::evened;
use super::split::Split;
use super::{Over, SeverError};

/// The longest edge inside a cap, in the sheet's cells.
const LONGEST_CELLS: Scalar = 3.0;

/// A cap over the points of a split mesh and `made`, numbered after them, facing up.
pub(super) struct Cap {
    pub made: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
    /// How far it passes through the model's surface, mm.
    pub proud_mm: Scalar,
}

/// The cap over the lines `sides` cuts along.
pub(super) fn cap(
    split: &Split,
    contours: &Contours,
    sides: &Sides,
    over: &Over,
) -> Result<Cap, SeverError> {
    let segments: Vec<(u32, u32)> = (split.segments.iter().zip(&contours.of_segment))
        .filter(|(_, line)| sides.cuts[**line as usize])
        .map(|(segment, _)| (segment.from, segment.to))
        .collect();
    let (rings, open) = closed_rings(&segments);
    if open > 0 {
        return Err(SeverError::Open);
    }
    let frame = &over.looped.frame;
    let count = split.mesh.vertices.len();
    let mut flat: Vec<Vec2> = (split.mesh.vertices.iter())
        .map(|vertex| frame.flat(*vertex))
        .collect();
    let (mut faces, crossing) = filled(&rings, &segments, &flat);
    if faces.is_empty() {
        return Err(SeverError::Missed);
    }
    // The face under the cut walks it with the material on its right, seen from over it.
    for face in &mut faces {
        face.swap(1, 2);
    }
    // Caps over each other would be given the same points inside, which a weld joins.
    if !crossing {
        evened(&mut flat, &mut faces, LONGEST_CELLS * over.sheet.cell_mm);
    }
    let made = (flat[count..].iter())
        .map(|point| over.onto(frame.lift(*point, 0.0)))
        .collect();
    let (made, faces, proud_mm) = cleared((split, over), (made, faces), crossing);
    Ok(Cap {
        made,
        faces,
        proud_mm,
    })
}

/// `rings` filled so that a triangle walks each of `segments`. Rings that cross each other, of
/// a model that crosses itself, are each filled alone: they overlap, but leave no hole. Whether
/// that was so comes with the faces.
fn filled(rings: &[Vec<u32>], segments: &[(u32, u32)], flat: &[Vec2]) -> (Vec<[u32; 3]>, bool) {
    let together = fill_rings(rings.to_vec(), flat);
    if covers(&together, segments) {
        return (together, false);
    }
    let alone = (rings.iter())
        .flat_map(|ring| {
            let alone = triangulate(ring, &[], flat);
            let sides: Vec<(u32, u32)> = (0..ring.len())
                .map(|at| (ring[at], ring[(at + 1) % ring.len()]))
                .collect();
            if covers(&alone, &sides) {
                return alone;
            }
            (1..ring.len() - 1)
                .map(|at| [ring[0], ring[at], ring[at + 1]])
                .collect()
        })
        .collect();
    (alone, true)
}

/// Whether `faces` walk every one of `segments` the way it runs, and leave no other edge open.
fn covers(faces: &[[u32; 3]], segments: &[(u32, u32)]) -> bool {
    let mut walked: FastMap<(u32, u32), i32> = FastMap::default();
    for face in faces {
        for side in 0..3 {
            let (from, to) = (face[side], face[(side + 1) % 3]);
            *walked.entry((from.min(to), from.max(to))).or_default() +=
                if from < to { 1 } else { -1 };
        }
    }
    for &(from, to) in segments {
        *walked.entry((from.min(to), from.max(to))).or_default() -= if from < to { 1 } else { -1 };
    }
    walked.values().all(|left| *left == 0)
}
