//! The hierarchies and insides the bodies of a search are asked through, and the faces each
//! pair of them crosses at.

use std::borrow::Cow;
use std::sync::Arc;

use core_geometry::{
    Aabb, BoundingVolume, Bvh, Crossing, FastMap, Mesh, PlacedMesh, Winding, placed_crossings,
};
use rayon::prelude::*;

use super::Body;
use super::overlap::Solid;

/// The hierarchies bodies are asked through. All are built before any pair is looked at: one
/// built by the first pair to need it, on rayon's threads, could wait on itself.
pub(super) struct Asked<'a> {
    bvhs: Vec<Option<Cow<'a, Bvh>>>,
    /// Shared by the bodies standing one mesh, as duplicates do.
    windings: Vec<Option<Arc<Winding>>>,
}

/// The faces each pair of bodies crosses at.
pub(super) type Crossed = FastMap<[usize; 2], Vec<Crossing>>;

impl<'a> Asked<'a> {
    pub(super) fn of(
        bodies: &'a [Body<'a>],
        bounds: &[Option<Aabb>],
        pairs: &[[usize; 2]],
    ) -> Self {
        let (mut meets, mut holds) = (vec![false; bodies.len()], vec![false; bodies.len()]);
        for &[one, other] in pairs {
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
        let mut windings = vec![None; bodies.len()];
        wound(bodies, &holds, &mut windings);
        Self { bvhs, windings }
    }

    /// The faces each of `pairs` crosses at, for the pairs that do.
    pub(super) fn crossed(
        &self,
        bodies: &[Body<'_>],
        bounds: &[Option<Aabb>],
        pairs: &[[usize; 2]],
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
        (pairs.par_iter())
            .filter(|_| !stopped())
            .filter_map(|&[one, other]| {
                let crossed = placed_crossings(&placed(one)?, &placed(other)?);
                (!crossed.is_empty()).then_some(([one, other], crossed))
            })
            .collect()
    }

    /// Reads the insides of the bodies of `crossed` too.
    pub(super) fn wind(&mut self, bodies: &[Body<'_>], crossed: &Crossed) {
        let mut asked = vec![false; bodies.len()];
        for body in crossed.keys().flatten() {
            asked[*body] = true;
        }
        wound(bodies, &asked, &mut self.windings);
    }

    pub(super) fn solid<'b>(&'b self, bodies: &'b [Body<'_>], index: usize) -> Option<Solid<'b>> {
        Solid::new(
            bodies[index].mesh,
            self.bvhs[index].as_deref()?,
            self.windings[index].as_deref()?,
            bodies[index].transform,
        )
    }
}

/// Reads the inside of each body `asked` names that has none yet, each mesh once however many
/// bodies stand it.
fn wound(bodies: &[Body<'_>], asked: &[bool], windings: &mut [Option<Arc<Winding>>]) {
    let mut by_mesh: FastMap<*const Mesh, Vec<usize>> = FastMap::default();
    for (index, body) in bodies.iter().enumerate() {
        if asked[index] && windings[index].is_none() {
            by_mesh
                .entry(std::ptr::from_ref(body.mesh))
                .or_default()
                .push(index);
        }
    }
    let standing: Vec<Vec<usize>> = by_mesh.into_values().collect();
    let built: Vec<(Vec<usize>, Arc<Winding>)> = (standing.into_par_iter())
        .map(|users| {
            let winding = Arc::new(Winding::build(bodies[users[0]].mesh));
            (users, winding)
        })
        .collect();
    for (users, winding) in built {
        for user in users {
            windings[user] = Some(Arc::clone(&winding));
        }
    }
}
