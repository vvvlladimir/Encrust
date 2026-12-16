//! Which models on the plate meet another: a face of one, or of its supports, crosses a face
//! of the other, or one stands inside it. See `docs/decisions/0392-models-meeting-on-the-plate.md`.

use std::borrow::Cow;

use core_geometry::{
    Aabb, BoundingVolume, Buckets, Bvh, Crossing, FastMap, FastSet, Mesh, PlacedMesh, Scalar,
    Transform, Vec3, Winding, placed_aabb, placed_crossings,
};
use rayon::prelude::*;

use crate::error::PlateError;
use overlap::{Solid, overlap};
use places::places;

mod overlap;
mod places;

/// How wide a bucket of the search for neighbours is, millimetres: about a small model, so
/// one meets few buckets and a bucket holds few bodies.
const BUCKET_MM: Scalar = 10.0;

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
    crossings_until(bodies, &|| false).unwrap_or_default()
}

/// [`crossings`], given up between pairs once `stopped` answers true, as a search for a plate
/// moved since is.
///
/// # Errors
/// [`PlateError::Cancelled`] once `stopped` answers true.
pub fn crossings_until(
    bodies: &[Body<'_>],
    stopped: &(dyn Fn() -> bool + Sync),
) -> Result<Vec<Meeting>, PlateError> {
    let bounds: Vec<Option<Aabb>> = bodies
        .par_iter()
        .map(|body| placed_aabb(body.mesh, body.transform))
        .collect();
    let candidates = candidates(bodies, &bounds);
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    let mut asked = Asked::of(bodies, &bounds, &candidates);
    let crossed = asked.crossed(bodies, &bounds, &candidates, stopped);
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    asked.wind(bodies, &crossed);
    let mut met = gathered(bodies, &bounds, (&asked, &crossed), candidates, stopped);
    if stopped() {
        return Err(PlateError::Cancelled);
    }
    met.sort_unstable_by_key(|meeting| meeting.owners);
    Ok(met)
}

/// The meeting of each pair of models whose bodies meet, from the faces their bodies cross.
fn gathered(
    bodies: &[Body<'_>],
    bounds: &[Option<Aabb>],
    (asked, crossed): (&Asked<'_>, &Crossed),
    candidates: FastMap<[usize; 2], Vec<[usize; 2]>>,
    stopped: &(dyn Fn() -> bool + Sync),
) -> Vec<Meeting> {
    candidates
        .into_par_iter()
        .filter(|_| !stopped())
        .filter_map(|(owners, pairs)| {
            let (mut places_mm, mut seam_mm) = (Vec::new(), Vec::new());
            for &[one, other] in &pairs {
                let pair = ([one, other], crossed.get(&[one, other]));
                if let Some((places, seam)) = meet(bodies, bounds, asked, pair) {
                    places_mm.extend(places);
                    seam_mm.extend(seam);
                }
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
    let mut buckets = Buckets::new(BUCKET_MM);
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

/// The hierarchies bodies are asked through. All are built before any pair is looked at: one
/// built by the first pair to need it, on rayon's threads, could wait on itself.
struct Asked<'a> {
    bvhs: Vec<Option<Cow<'a, Bvh>>>,
    windings: Vec<Option<Winding>>,
}

/// The faces each pair of bodies crosses at.
type Crossed = FastMap<[usize; 2], Vec<Crossing>>;

impl<'a> Asked<'a> {
    fn of(
        bodies: &'a [Body<'a>],
        bounds: &[Option<Aabb>],
        candidates: &FastMap<[usize; 2], Vec<[usize; 2]>>,
    ) -> Self {
        let (mut meets, mut holds) = (vec![false; bodies.len()], vec![false; bodies.len()]);
        for &[one, other] in candidates.values().flatten() {
            for (outer, inner) in [(one, other), (other, one)] {
                meets[outer] = true;
                holds[outer] |= (bounds[outer].zip(bounds[inner]))
                    .is_some_and(|(outer, inner)| outer.contains(&inner));
            }
        }
        let bvhs = (bodies.par_iter().zip(&meets))
            .map(|(body, meets)| {
                meets.then(|| match body.bvh {
                    Some(bvh) => Cow::Borrowed(bvh),
                    None => Cow::Owned(Bvh::build(body.mesh)),
                })
            })
            .collect();
        let windings = (bodies.par_iter().zip(&holds))
            .map(|(body, holds)| holds.then(|| Winding::build(body.mesh)))
            .collect();
        Self { bvhs, windings }
    }

    /// The faces each pair of `candidates` crosses at, for the pairs that do.
    fn crossed(
        &self,
        bodies: &[Body<'_>],
        bounds: &[Option<Aabb>],
        candidates: &FastMap<[usize; 2], Vec<[usize; 2]>>,
        stopped: &(dyn Fn() -> bool + Sync),
    ) -> Crossed {
        let placed = |index: usize| {
            let body = &bodies[index];
            Some(PlacedMesh {
                mesh: body.mesh,
                bvh: self.bvhs[index].as_deref()?,
                transform: body.transform,
                bounds_mm: bounds[index]?,
            })
        };
        let pairs: Vec<[usize; 2]> = candidates.values().flatten().copied().collect();
        (pairs.into_par_iter())
            .filter(|_| !stopped())
            .filter_map(|[one, other]| {
                let crossed = placed_crossings(&placed(one)?, &placed(other)?);
                (!crossed.is_empty()).then_some(([one, other], crossed))
            })
            .collect()
    }

    /// Reads the insides of the bodies of `crossed` too.
    fn wind(&mut self, bodies: &[Body<'_>], crossed: &Crossed) {
        let mut asked = vec![false; bodies.len()];
        for body in crossed.keys().flatten() {
            asked[*body] = true;
        }
        (self.windings.par_iter_mut().zip(bodies).zip(&asked))
            .filter(|((winding, _), asked)| **asked && winding.is_none())
            .for_each(|((winding, body), _)| *winding = Some(Winding::build(body.mesh)));
    }

    fn solid<'b>(&'b self, bodies: &'b [Body<'_>], index: usize) -> Option<Solid<'b>> {
        Solid::new(
            bodies[index].mesh,
            self.bvhs[index].as_deref()?,
            self.windings[index].as_ref()?,
            bodies[index].transform,
        )
    }
}

/// The seam two bodies' faces cut, or where they meet cutting none: round faces lying on
/// each other, or the box of one standing wholly inside.
fn meet(
    bodies: &[Body<'_>],
    bounds: &[Option<Aabb>],
    asked: &Asked<'_>,
    ([one, other], crossed): ([usize; 2], Option<&Vec<Crossing>>),
) -> Option<(Vec<Aabb>, Vec<[Vec3; 2]>)> {
    let (box_one, box_other) = (bounds[one]?, bounds[other]?);
    let crossed: Vec<Crossing> = match crossed {
        Some(crossed) => {
            let solids = [asked.solid(bodies, one)?, asked.solid(bodies, other)?];
            (crossed.par_iter().copied())
                .filter(|crossing| overlap(&solids[0], &solids[1], crossing))
                .collect()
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
