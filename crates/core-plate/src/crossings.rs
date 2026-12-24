//! Which models on the plate meet another: a face of one, or of its supports, crosses a face
//! of the other, or one stands inside it. See `docs/decisions/0392-models-meeting-on-the-plate.md`.

use std::sync::Arc;

use core_geometry::{
    Aabb, BoundingVolume, Buckets, Bvh, Crossing, FastMap, FastSet, Mesh, Scalar, Transform, Vec3,
    placed_aabb,
};
use rayon::prelude::*;

use crate::error::PlateError;
use asked::Asked;
pub use known::Known;
use known::Met;
use overlap::sharing;
use places::places;

mod asked;
mod known;
mod overlap;
mod places;

/// How wide a bucket of the search for neighbours is, millimetres: about a small model, so
/// one meets few buckets and a bucket holds few bodies.
const BUCKET_MM: Scalar = 10.0;

/// The most buckets one body's box is put in along a side: past any plate, so only a body
/// kilometres across, from a slip in its unit, makes the buckets wider.
const MOST_BUCKETS_ACROSS: Scalar = 256.0;

/// What a body on the plate is: a model, or the supports and raft standing under one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BodyKind {
    Model,
    Supports,
}

/// One body standing on the plate, as [`crossings`] reads it.
#[derive(Debug, Clone, Copy)]
pub struct Body<'a> {
    /// Which model it is or stands under; the bodies of one model never meet each other.
    pub owner: usize,
    pub kind: BodyKind,
    pub mesh: &'a Mesh,
    /// The hierarchy of `mesh`'s faces where the caller holds one; built when asked otherwise.
    pub bvh: Option<&'a Bvh>,
    pub transform: Transform,
    /// Names this mesh standing where it stands, for [`Known`] to recognise it in the next
    /// search; `None` is never kept.
    pub key: Option<u64>,
}

/// Two models that meet, and where.
#[derive(Debug, Clone, PartialEq)]
pub struct Meeting {
    /// The two models, lower first.
    pub owners: [usize; 2],
    /// Each place they meet, plate mm: round one run of the seam their faces cut, round
    /// faces lying on each other, or the body standing inside the other.
    pub places_mm: Vec<Aabb>,
    /// The segments their crossing faces cut each other along, plate mm, in no set order.
    pub seam_mm: Vec<[Vec3; 2]>,
}

/// The models that share room, lower owner first, ascending; those that only touch do not meet,
/// as the parts of a cut model lie against each other. Supports meeting supports are not a
/// meeting: they print as one and come off together.
pub fn crossings(bodies: &[Body<'_>]) -> Vec<Meeting> {
    crossings_until(bodies, &Known::default(), &|| false)
        .map_or_else(|_| Vec::new(), |(met, _)| met)
}

/// [`crossings`], asking again only the pairs of bodies `known` does not hold by their keys,
/// and given up between pairs once `stopped` answers true; with what it found, to hand the
/// next search (ADR 0502).
///
/// # Errors
/// [`PlateError::Cancelled`] once `stopped` answers true.
pub fn crossings_until(
    bodies: &[Body<'_>],
    known: &Known,
    stopped: &(dyn Fn() -> bool + Sync),
) -> Result<(Vec<Meeting>, Known), PlateError> {
    let bounds: Vec<Option<Aabb>> = bodies
        .par_iter()
        .map(|body| placed_aabb(body.mesh, body.transform))
        .collect();
    let candidates = candidates(bodies, &bounds);
    let fresh: Vec<[usize; 2]> = (candidates.values().flatten())
        .filter(|&&pair| known.get(bodies, pair).is_none())
        .copied()
        .collect();
    let found = asked_again(bodies, &bounds, &fresh, stopped)?;
    let met_by = |pair: [usize; 2]| match found.get(&pair) {
        Some(met) => Arc::clone(met),
        None => known.get(bodies, pair).unwrap_or_default(),
    };
    let next = Known::of(bodies, candidates.values().flatten().copied(), met_by);
    let mut met = gathered(candidates, met_by);
    met.sort_unstable_by_key(|meeting| meeting.owners);
    Ok((met, next))
}

/// What each of `fresh`, the pairs of bodies nothing is known of, meets at.
fn asked_again(
    bodies: &[Body<'_>],
    bounds: &[Option<Aabb>],
    fresh: &[[usize; 2]],
    stopped: &(dyn Fn() -> bool + Sync),
) -> Result<FastMap<[usize; 2], Arc<Met>>, PlateError> {
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    let mut asked = Asked::of(bodies, bounds, fresh);
    let crossed = asked.crossed(bodies, bounds, fresh, stopped);
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    asked.wind(bodies, &crossed);
    let found = (fresh.par_iter())
        .filter(|_| !stopped())
        .map(|&pair| {
            let met = meet(bodies, bounds, &asked, (pair, crossed.get(&pair)));
            (pair, Arc::new(met.unwrap_or_default()))
        })
        .collect();
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    Ok(found)
}

/// The meeting of each pair of models whose bodies meet, from what `met_by` says each pair of
/// their bodies does.
fn gathered(
    candidates: FastMap<[usize; 2], Vec<[usize; 2]>>,
    met_by: impl Fn([usize; 2]) -> Arc<Met> + Sync,
) -> Vec<Meeting> {
    candidates
        .into_par_iter()
        .filter_map(|(owners, pairs)| {
            let (mut places_mm, mut seam_mm) = (Vec::new(), Vec::new());
            for met in pairs.into_iter().map(&met_by) {
                places_mm.extend_from_slice(&met.0);
                seam_mm.extend_from_slice(&met.1);
            }
            places_mm.extend(places(&seam_mm));
            (!places_mm.is_empty()).then_some(Meeting {
                owners,
                places_mm,
                seam_mm,
            })
        })
        .collect()
}

/// The pairs of bodies whose boxes meet, grouped by the two models they belong to.
fn candidates(
    bodies: &[Body<'_>],
    bounds: &[Option<Aabb>],
) -> FastMap<[usize; 2], Vec<[usize; 2]>> {
    let widest_mm = (bounds.iter().flatten())
        .map(|found| (found.maxs - found.mins).truncate().max_element())
        .fold(0.0, Scalar::max);
    let mut buckets = Buckets::new(BUCKET_MM.max(widest_mm / MOST_BUCKETS_ACROSS));
    for (index, found) in bounds.iter().enumerate() {
        if let Some(found) = found {
            buckets.insert_over(found.mins.truncate(), found.maxs.truncate(), &index);
        }
    }
    let mut seen = FastSet::default();
    let mut grouped: FastMap<[usize; 2], Vec<[usize; 2]>> = FastMap::default();
    for (one, found) in bounds.iter().enumerate() {
        let Some(found) = found else { continue };
        for &other in buckets.within(found.mins.truncate(), found.maxs.truncate()) {
            let (a, b) = (&bodies[one], &bodies[other]);
            let apart = a.owner == b.owner
                || (a.kind == BodyKind::Supports && b.kind == BodyKind::Supports)
                || !bounds[other].is_some_and(|box_b| found.intersects(&box_b));
            if apart || other <= one || !seen.insert([one, other]) {
                continue;
            }
            let owners = [a.owner.min(b.owner), a.owner.max(b.owner)];
            grouped.entry(owners).or_default().push([one, other]);
        }
    }
    grouped
}

/// The seam two bodies' faces cut, or where they meet cutting none: round faces lying on
/// each other, or the box of one standing wholly inside.
fn meet(
    bodies: &[Body<'_>],
    bounds: &[Option<Aabb>],
    asked: &Asked<'_>,
    ([one, other], crossed): ([usize; 2], Option<&Vec<Crossing>>),
) -> Option<Met> {
    let (box_one, box_other) = (bounds[one]?, bounds[other]?);
    let crossed: Vec<Crossing> = match crossed {
        Some(crossed) => {
            let solids = [asked.solid(bodies, one)?, asked.solid(bodies, other)?];
            sharing(&solids[0], &solids[1], crossed)
        }
        None => Vec::new(),
    };
    let seam: Vec<[Vec3; 2]> = crossed
        .iter()
        .filter_map(|crossing| crossing.seam_mm)
        .collect();
    if !seam.is_empty() {
        return Some((Vec::new(), seam));
    }
    let faces: Vec<(usize, u32)> = crossed
        .iter()
        .flat_map(|crossing| [(one, crossing.faces[0]), (other, crossing.faces[1])])
        .collect();
    if let Some(lying) = faces_box(bodies, &faces) {
        return Some((vec![lying], Vec::new()));
    }
    if inside(bodies, asked, (one, &box_one), (other, &box_other)) {
        return Some((vec![box_one], Vec::new()));
    }
    inside(bodies, asked, (other, &box_other), (one, &box_one))
        .then(|| (vec![box_other], Vec::new()))
}

/// The box `faces` stand in, plate mm, or `None` for none.
fn faces_box(bodies: &[Body<'_>], faces: &[(usize, u32)]) -> Option<Aabb> {
    let corners = faces.iter().flat_map(|&(body, face)| {
        let Body {
            mesh, transform, ..
        } = bodies[body];
        let matrix = transform.to_matrix();
        mesh.faces[face as usize]
            .map(|corner| matrix.transform_point3(mesh.vertices[corner as usize]))
    });
    corners
        .map(|corner| Aabb::new(corner, corner))
        .reduce(|one, other| one.merged(&other))
}

/// Whether `inner`, crossing none of `outer`'s faces, stands inside it: then any one of its
/// vertices does, and only a box inside the other's can.
fn inside(
    bodies: &[Body<'_>],
    asked: &Asked<'_>,
    inner: (usize, &Aabb),
    outer: (usize, &Aabb),
) -> bool {
    let ((inner, inner_box), (outer, outer_box)) = (inner, outer);
    let contained = outer_box.contains(inner_box);
    let body = &bodies[inner];
    let (true, Some(vertex)) = (contained, body.mesh.vertices.first()) else {
        return false;
    };
    let at = body.transform.to_matrix().transform_point3(*vertex);
    match asked.solid(bodies, outer) {
        // A vertex on a surface the two share is in or out by rounding alone.
        Some(solid) => solid.holds(at),
        None => false,
    }
}

#[cfg(test)]
mod tests;
