//! What closes both sides over a cut: the rings it runs along filled on the sheet.

use crate::section::{closed_rings, fill_rings};
use crate::{FastMap, Mesh, Scalar, Vec2, Vec3, Winding, triangulate};

use super::clear::cleared;
use super::contour::{Contours, Sides};
use super::disc::disc;
use super::even::evened;
use super::field::Field;
use super::fit::{fitted, smoothed};
use super::membrane::{faired, lifts, tucked};
use super::split::Split;
use super::{Over, SeverError};

/// A cap standing off the sheet by more than this anywhere, mm, has a rim off it: one along
/// the line walked, faired to keep inside the model.
const OFF_SHEET_MM: Scalar = 1e-3;

/// Rings this flat, of their longest side, are capped on their plane: a walk dips between its
/// points by tens of µm, while the field's half level sags off the plane by mm on a ball.
const FLAT_SHARE: Scalar = 2e-3;

/// The longest edge inside a cap, in the sheet's cells, and in the field's.
const LONGEST_CELLS: Scalar = 3.0;
const FIELD_CELLS: Scalar = 2.0;

/// Rounds of halving a cap on the field and setting it on the field again, at most.
const REFITS: usize = 4;

/// A cap over the points of a split mesh and `made`, numbered after them, facing up.
pub(super) struct Cap {
    pub made: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
    /// How far it passes through the model's surface, mm.
    pub proud_mm: Scalar,
}

/// The cap over the lines `sides` cuts along; where `model` is read for what is inside it and
/// the cut is one ring, a disc set on the field between the sides.
pub(super) fn cap(
    split: &Split,
    (contours, sides): (&Contours, &Sides),
    over: &Over,
    model: Option<(&Mesh, &Winding)>,
) -> Result<Cap, SeverError> {
    let segments: Vec<(u32, u32)> = (split.segments.iter().zip(&contours.of_segment))
        .filter(|(_, line)| sides.cuts[**line as usize])
        .map(|(segment, _)| (segment.from, segment.to))
        .collect();
    let (rings, open) = closed_rings(&segments);
    if open > 0 {
        return Err(SeverError::Open);
    }
    // Flat rings are capped on their plane exactly; the field's grid would bend them by a cell.
    let level = flat_level(split, over, &rings);
    if let (Some(model), [ring], None) = (model, rings.as_slice(), level)
        && let Some(cap) = on_field(split, (ring, &segments), (sides, over, model))
    {
        return Ok(cap);
    }
    on_sheet(split, (&rings, &segments), over, level)
}

/// The cap over `rings` filled on the sheet, or on their plane at `level` where they are flat.
fn on_sheet(
    split: &Split,
    (rings, segments): (&[Vec<u32>], &[(u32, u32)]),
    over: &Over,
    level: Option<Scalar>,
) -> Result<Cap, SeverError> {
    let frame = &over.looped.frame;
    let count = split.mesh.vertices.len();
    let mut flat: Vec<Vec2> = (split.mesh.vertices.iter())
        .map(|vertex| frame.flat(*vertex))
        .collect();
    let (mut faces, crossing) = filled(rings, segments, &flat);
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
    let (made, rim_normals) = match level {
        Some(height) => {
            let on_plane = flat[count..].iter().map(|point| frame.lift(*point, height));
            (on_plane.collect(), None)
        }
        None => inner_points((split, over), &flat[count..], &faces),
    };
    let (made, faces, proud_mm) = cleared(
        (split, over),
        (made, faces),
        (crossing, rim_normals.as_ref()),
    );
    Ok(Cap {
        made,
        faces,
        proud_mm,
    })
}

/// The height along the loop's normal `rings` stand at, mm, where they stand within
/// [`FLAT_SHARE`] of their longest side of it; none otherwise.
fn flat_level(split: &Split, over: &Over, rings: &[Vec<u32>]) -> Option<Scalar> {
    let frame = &over.looped.frame;
    let points = rings
        .iter()
        .flatten()
        .map(|at| split.mesh.vertices[*at as usize]);
    let (mut low, mut high) = (Vec3::splat(Scalar::MAX), Vec3::splat(Scalar::MIN));
    for point in points {
        let at = frame
            .flat(point)
            .extend((point - frame.origin).dot(frame.along));
        (low, high) = (low.min(at), high.max(at));
    }
    let longest_mm = (high.x - low.x).max(high.y - low.y);
    (high.z - low.z <= FLAT_SHARE * longest_mm).then_some(Scalar::midpoint(low.z, high.z))
}

/// The points a cap's `faces` make over `flat`, numbered after those of `split`: on the sheet,
/// or where the rim is off it, faired to it and kept under the surface beside it, with the way
/// the surface faces at each rim point.
fn inner_points(
    (split, over): (&Split, &Over),
    flat: &[Vec2],
    faces: &[[u32; 3]],
) -> (Vec<Vec3>, Option<FastMap<u32, Vec3>>) {
    let frame = &over.looped.frame;
    let on_sheet = flat.iter().map(|point| over.onto(frame.lift(*point, 0.0)));
    let first = split.mesh.vertices.len() as u32;
    let rim = |at: u32| split.mesh.vertices[at as usize];
    let lifts = lifts(faces, (first, flat.len()), |at| over.height(rim(at)));
    if lifts.iter().all(|lift_mm| lift_mm.abs() <= OFF_SHEET_MM) {
        return (on_sheet.collect(), None);
    }
    let mut made: Vec<Vec3> = (on_sheet.zip(lifts))
        .map(|(point, lift_mm)| point + frame.along * lift_mm)
        .collect();
    faired(faces, (first, &mut made), rim);
    let normals = split.normals_at(faces, first);
    let normal_at = |at: u32| normals.get(&at).copied().unwrap_or_default();
    tucked(faces, (first, &mut made), (rim, normal_at));
    (made, Some(normals))
}

/// The cap over `ring`, the one ring a cut along the line makes, a disc set on the field between
/// the sides; none where the field cannot be read there.
fn on_field(
    split: &Split,
    (ring, segments): (&[u32], &[(u32, u32)]),
    (sides, over, model): (&Sides, &Over, (&Mesh, &Winding)),
) -> Option<Cap> {
    let mut points: Vec<Vec3> = (ring.iter())
        .map(|at| split.mesh.vertices[*at as usize])
        .collect();
    let field = Field::of((&split.mesh, &sides.is_part), model, &points)?;
    let local = disc_on_field(&mut points, ring.len(), &field);
    let first = split.mesh.vertices.len() as u32;
    let faces = facing_down(&local, (ring, first), segments)?;
    let mut made = points.split_off(ring.len());
    let rim = |at: u32| split.mesh.vertices[at as usize];
    let normals = split.normals_at(&faces, first);
    let normal_at = |at: u32| normals.get(&at).copied().unwrap_or_default();
    tucked(&faces, (first, &mut made), (rim, normal_at));
    let (made, faces, proud_mm) = cleared((split, over), (made, faces), (false, Some(&normals)));
    Some(Cap {
        made,
        faces,
        proud_mm,
    })
}

/// A disc over `points`, its first `rim_count` the rim, set on `field`'s half level: halved
/// and set again until evening adds no point, [`REFITS`] rounds at most, then smoothed.
fn disc_on_field(points: &mut Vec<Vec3>, rim_count: usize, field: &Field) -> Vec<[u32; 3]> {
    let corners: Vec<u32> = (0..rim_count as u32).collect();
    let mut local = disc(&corners, points);
    let longest_mm = FIELD_CELLS * field.cell_mm;
    for _ in 0..REFITS {
        let before = local.len();
        evened(points, &mut local, longest_mm);
        if before == local.len() && points.len() > rim_count {
            break;
        }
        let (rim, made) = points.split_at_mut(rim_count);
        fitted(
            &local,
            (rim_count as u32, made),
            |at| rim[at as usize],
            field,
        );
    }
    let (rim, made) = points.split_at_mut(rim_count);
    smoothed(&local, (rim_count as u32, made), |at| rim[at as usize]);
    local
}

/// The disc's `local` faces numbered on the split mesh, its rim the points of `ring` and its
/// inner points from `first`, walking `segments` from under the cut; none where they do not.
fn facing_down(
    local: &[[u32; 3]],
    (ring, first): (&[u32], u32),
    segments: &[(u32, u32)],
) -> Option<Vec<[u32; 3]>> {
    let rim_count = ring.len() as u32;
    let global = |at: u32| {
        (at.checked_sub(rim_count)).map_or_else(|| ring[at as usize], |made| first + made)
    };
    let mut faces: Vec<[u32; 3]> = local.iter().map(|face| face.map(global)).collect();
    if !covers(&faces, segments) {
        for face in &mut faces {
            face.swap(1, 2);
        }
    }
    if !covers(&faces, segments) {
        return None;
    }
    // The face under the cut walks it with the material on its right, seen from over it.
    for face in &mut faces {
        face.swap(1, 2);
    }
    Some(faces)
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
