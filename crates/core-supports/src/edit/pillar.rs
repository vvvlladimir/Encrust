use core_geometry::{Ray, Scalar, Vec3};

use super::{Refused, on_model};
use crate::branch::grown_alone;
use crate::column::{SURFACE_EPSILON_MM, face_normal};
use crate::group::Profiles;
use crate::mesher::{airy, is_small, sound};
use crate::pick::Part;
use crate::placed::Placed;
use crate::space::Space;
use crate::tree::{SupportTree, TreeNode};

mod shape;
use shape::reshaped;

/// Whether `tree` (model space) is a small pillar, whose ends a hand moves apart and which is
/// grown again only where its tip leaves that shape nowhere to stand (ADR 0510).
pub(super) fn is_pillar(tree: &SupportTree, placed: &Placed, profiles: Profiles) -> bool {
    is_small(
        &tree.moved(placed.transform.to_matrix()),
        profiles.of(tree.group()),
    )
}

/// Small pillar `index` of `frozen` (model space) grown again from `contact` (plate) beside the
/// other frozen trees: a small pillar where one stands, else a whole support (ADR 0438, 0439).
pub(super) fn regrown(
    (frozen, index): (&[SupportTree], usize),
    contact: Vec3,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let tree = frozen.get(index).ok_or(Refused::NoHold)?;
    let space = Space::of(placed).ok_or(Refused::NoHold)?;
    let beside: Vec<SupportTree> = (frozen.iter().enumerate())
        .filter(|(other, _)| *other != index)
        .map(|(_, other)| space.plate_tree(other))
        .collect();
    let tip = tree.nodes()[tip_of(tree).ok_or(Refused::NoHold)?];
    let point = tip.point.ok_or(Refused::NoHold)?;
    let group = tip.head.unwrap_or(tree.group());
    let grown =
        grown_alone(contact, point, group, &beside, placed, profiles).ok_or(Refused::NoFooting)?;
    if !stands(&space.plate_tree(tree), &grown, placed, profiles) {
        return Err(Refused::Collides);
    }
    Ok(space.model_tree(&grown))
}

/// Small pillar `index` of `frozen` (model space) with `parts` carried by `step` (plate mm) and the
/// rest left where it stood; its shape failing with the tip in hand, grown again (ADR 0510).
pub(super) fn pillar_carried(
    (frozen, index): (&[SupportTree], usize),
    parts: &[Part],
    step: Vec3,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let space = Space::of(placed).ok_or(Refused::NoHold)?;
    let tree = frozen.get(index).ok_or(Refused::NoHold)?;
    let tip = tip_of(tree).ok_or(Refused::NoHold)?;
    let contact = if moves_tip(tree, tip, parts) {
        let at = space.node(tree, tip) + step;
        Some(held_over(placed, at).ok_or(Refused::NoHold)?)
    } else {
        None
    };
    let kept = reshaped(tree, parts, step, contact, placed, profiles);
    match contact {
        Some(contact) => kept.or_else(|_| regrown((frozen, index), contact, placed, profiles)),
        None => kept,
    }
}

/// Small pillar `index` of `frozen` (model space) with its tip at `contact` (plate) and its foot
/// where it stood, or grown again from there where that shape may not stand (ADR 0510).
pub(super) fn pillar_tip_carried(
    (frozen, index): (&[SupportTree], usize),
    contact: Vec3,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let tree = frozen.get(index).ok_or(Refused::NoHold)?;
    let tip = tip_of(tree).ok_or(Refused::NoHold)?;
    let held = [Part::Node(tip)];
    reshaped(tree, &held, Vec3::ZERO, Some(contact), placed, profiles)
        .or_else(|_| regrown((frozen, index), contact, placed, profiles))
}

fn tip_of(tree: &SupportTree) -> Option<usize> {
    tree.nodes().iter().position(TreeNode::is_leaf)
}

/// Whether carrying `parts` of `tree` carries its tip `tip`: a pillar of one strut is all trunk.
fn moves_tip(tree: &SupportTree, tip: usize, parts: &[Part]) -> bool {
    parts.iter().any(|part| match part {
        Part::Node(node) | Part::Strut(node) => *node == tip,
        Part::Trunk => tip == tree.root_index(),
        Part::Foot => false,
    })
}

/// Whether `now` (plate) stands as growth would let it; one carried from `was`, nearer the model
/// than the least air, may stand as near again.
fn stands(was: &SupportTree, now: &SupportTree, placed: &Placed, profiles: Profiles) -> bool {
    airy(now, profiles, placed) || !airy(was, profiles, placed) && sound(now, profiles, placed)
}

/// The point of a face looking down that a contact carried to `at` (plate) holds: the nearest
/// surface within [`HOLD_REACH_MM`] where it looks down, else the first one straight over `at`.
fn held_over(placed: &Placed, at: Vec3) -> Option<Vec3> {
    face_near(placed, at, Vec3::Z, |normal| normal.z < 0.0)
}

/// The point of a face `takes` likes the normal of that an end carried to `at` (plate) is put on:
/// the nearest surface within [`HOLD_REACH_MM`], else the first met `along` from `at`.
fn face_near(placed: &Placed, at: Vec3, along: Vec3, takes: impl Fn(Vec3) -> bool) -> Option<Vec3> {
    let near = on_model(placed, at).filter(|near| {
        near.distance(at) <= HOLD_REACH_MM && face_normal(placed, *near).is_some_and(&takes)
    });
    near.or_else(|| {
        let ray = Ray::new(at - along * SURFACE_EPSILON_MM, along);
        placed
            .raycast(&ray)
            .filter(|hit| takes(hit.normal) && !placed.blocks_at(hit.point))
            .map(|hit| hit.point)
    })
}

/// How far from where it was carried a contact is put down on the nearest surface, mm: as far
/// as a carried foot looks round for its footing; further is a different support.
const HOLD_REACH_MM: Scalar = 2.0;

#[cfg(test)]
mod tests;
