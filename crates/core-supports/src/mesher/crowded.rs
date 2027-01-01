use super::drawn;
use super::head::ground_normal;
use super::sound::{Body, GRAZE_MM, bodies};
use crate::air::{Meets, has_air};
use crate::column::face_normal;
use crate::group::Profiles;
use crate::placed::Placed;
use crate::tree::SupportTree;
use core_geometry::{Scalar, Vec3};
use rayon::prelude::*;

/// The contacts, plate mm, of the supports of `trees` (plate) nearer the model beside them than
/// their profile's clearance: by their own tip, or by what all the tips of a tree stand on.
pub fn crowded(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> Vec<Vec3> {
    trees
        .par_iter()
        .flat_map_iter(|tree| crowded_of(tree, placed, profiles))
        .collect()
}

fn crowded_of(tree: &SupportTree, placed: &Placed, profiles: Profiles) -> Vec<Vec3> {
    // Growth sweeps with a ring of rays, which a facet may pass by less than a graze.
    let air_of = |group: u16| profiles.of(group).clearance_mm - GRAZE_MM;
    let shown = drawn(tree, profiles.of(tree.group()));
    let ground = ground_met(&shown, placed);
    let mut near = Vec::new();
    for body in bodies(tree, profiles, placed) {
        let meets: Vec<Meets> = held_at(&shown, body.node, placed).chain(ground).collect();
        if body_has_air(placed, &body, &meets, air_of(body.group)) {
            continue;
        }
        if body.point.is_none() {
            return tree.contacts().collect();
        }
        near.push(shown.nodes()[body.node].position);
    }
    near
}

/// The surface `tree` stands on, where that is the model.
fn ground_met(tree: &SupportTree, placed: &Placed) -> Option<Meets> {
    let landing = tree.landing();
    ground_normal(placed, landing).map(|normal| Meets {
        at: landing.base,
        normal,
    })
}

/// The faces held by the tip of `tree` at node `node` or by the tips right over it.
fn held_at(tree: &SupportTree, node: usize, placed: &Placed) -> impl Iterator<Item = Meets> {
    (tree.nodes().iter().enumerate())
        .filter(move |(index, tip)| tip.is_leaf() && (*index == node || tip.parent == Some(node)))
        .filter_map(|(_, tip)| {
            Some(Meets {
                at: tip.position,
                normal: face_normal(placed, tip.position)?,
            })
        })
}

/// Whether each stretch of `body` between the rings it is drawn with keeps `air_mm`.
fn body_has_air(placed: &Placed, body: &Body, meets: &[Meets], air_mm: Scalar) -> bool {
    body.tube.rings.last().is_none_or(|last| {
        body.stretches(0.0, body.end_mm(*last))
            .all(|stretch| has_air(placed, &stretch, meets, air_mm))
    })
}

#[cfg(test)]
mod tests;
