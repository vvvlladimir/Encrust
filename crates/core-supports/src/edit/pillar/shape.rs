use core_geometry::{Scalar, Vec3};

use super::{face_near, stands};
use crate::Landing;
use crate::branch::{is_square_bend, squared};
use crate::column::{LAST_RESORT_SLOPE_DEG, MAX_LEAN_PER_DROP, face_normal};
use crate::edit::{LEAN_SLACK_MM, Refused};
use crate::group::Profiles;
use crate::mesher::{ground_normal, is_small};
use crate::pick::Part;
use crate::placed::Placed;
use crate::space::Space;
use crate::tree::{SupportTree, TreeNode};

/// Small pillar `tree` (model space) with `parts` carried by `step` (plate mm), its tip to
/// `contact` when there is one; every end and bend not held stays (ADR 0510).
pub(super) fn reshaped(
    tree: &SupportTree,
    parts: &[Part],
    step: Vec3,
    contact: Option<Vec3>,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let space = Space::of(placed).ok_or(Refused::NoHold)?;
    let was = space.plate_tree(tree);
    let mut now = was.clone();
    for (index, node) in was.nodes().iter().enumerate() {
        if !node.is_leaf() && holds(&was, parts, index) {
            now.move_node(index, node.position + step);
        }
    }
    let foot = parts
        .iter()
        .any(|part| matches!(part, Part::Foot | Part::Trunk));
    let base = if foot {
        let at = was.landing().base + step;
        // A foot keeps its height, as a column's does; it climbs only where it finds none there.
        let level = at.with_z(was.landing().base.z);
        let stood = stood_at(placed, level).or_else(|| stood_at(placed, at));
        Some(stood.ok_or(Refused::NoFooting)?)
    } else {
        None
    };
    if contact.is_none() && base.is_none() {
        return judged(&was, now, placed, profiles).map(|now| space.model_tree(&now));
    }
    let in_hand: Vec<Vec3> = (was.nodes().iter().enumerate())
        .filter(|(index, _)| parts.contains(&Part::Node(*index)))
        .map(|(_, node)| node.position)
        .collect();
    let put = |bends: Bends| {
        let put = ends_put(
            (&was, &now),
            &in_hand,
            (contact, base),
            bends,
            placed,
            profiles,
        );
        squared(&put, placed, profiles.of(tree.group()))
            .ok_or(Refused::Leans)
            .and_then(|put| judged(&was, put, placed, profiles))
    };
    // Straight from end to end only where the bends it has leave it nowhere to stand.
    put(Bends::Kept)
        .or_else(|why| put(Bends::Straightened).map_err(|_| why))
        .map(|now| space.model_tree(&now))
}

/// What becomes of the bends between two ends one of which is carried.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Bends {
    Kept,
    Straightened,
}

/// `now`, carried from `was` (both plate), where it may stand as a small pillar, else why not.
fn judged(
    was: &SupportTree,
    now: SupportTree,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let profile = profiles.of(was.group());
    if !is_small(&now, profile) {
        return Err(Refused::TooLong);
    }
    if !leans_within(&now, profile.small_pillar.diameter_mm) {
        return Err(Refused::Leans);
    }
    if !stands(was, &now, placed, profiles) {
        return Err(Refused::Collides);
    }
    Ok(now)
}

/// Whether carrying `parts` of `tree` carries its joint `index`.
fn holds(tree: &SupportTree, parts: &[Part], index: usize) -> bool {
    parts.iter().any(|part| match part {
        Part::Node(node) => *node == index,
        Part::Strut(child) => {
            *child == index || tree.nodes().get(*child).and_then(|node| node.parent) == Some(index)
        }
        Part::Trunk => index == tree.root_index(),
        Part::Foot => false,
    })
}

/// `now` with its tip at `contact` and its foot at `base` (plate), each when given, and the bend
/// that squared such an end off the face it left in `was` taken out, to be made anew. A joint
/// that stood at one of `in_hand` is a bend however straight it stood.
fn ends_put(
    (was, now): (&SupportTree, &SupportTree),
    in_hand: &[Vec3],
    (contact, base): (Option<Vec3>, Option<Vec3>),
    bends: Bends,
    placed: &Placed,
    profiles: Profiles,
) -> SupportTree {
    let profile = profiles.of(was.group());
    let stood = down_from_tip(was);
    let landing = was.landing();
    let mut chain = down_from_tip(now);
    let squares = |bend: usize, end: Vec3, normal: Option<Vec3>| {
        normal.is_some_and(|normal| is_square_bend(stood[bend].position, end, normal, profile))
    };
    let (left, last) = (stood[0].position, stood.len() - 1);
    let mut index = 0;
    chain.retain(|_| {
        let at = index;
        index += 1;
        let remade = contact.is_some() && at == 1 && squares(at, left, face_normal(placed, left))
            || base.is_some()
                && at == last
                && squares(at, landing.base, ground_normal(placed, landing));
        let bent = || in_hand.contains(&stood[at].position) || turns_at(&stood, at, landing.base);
        at == 0 || bends == Bends::Kept && !remade && bent()
    });
    if let Some(contact) = contact {
        chain[0].position = contact;
    }
    let root = chain.len() - 1;
    for (index, node) in chain.iter_mut().enumerate() {
        node.parent = (index < root).then_some(index + 1);
    }
    let mut put = SupportTree::new(chain, root, base.map_or(landing, Landing::on_part));
    put.settle(was.group());
    put
}

/// Whether the path down `stood` to `base` bends at node `at`, or only passes through it, as at
/// the neck growth leaves in a straight pillar.
fn turns_at(stood: &[TreeNode], at: usize, base: Vec3) -> bool {
    let under = stood.get(at + 1).map_or(base, |node| node.position);
    let (into, out) = (
        stood[at].position - stood[at - 1].position,
        under - stood[at].position,
    );
    into.normalize_or_zero().dot(out.normalize_or_zero()) < STRAIGHT_COS
}

/// The cosine of the least turn taken for a bend, 2 degrees: less is nobody's doing.
const STRAIGHT_COS: Scalar = 0.9994;

/// The nodes of a support of one tip from that tip down to its root.
fn down_from_tip(tree: &SupportTree) -> Vec<TreeNode> {
    let mut at = tree.nodes().iter().find(|node| node.is_leaf());
    let mut chain = Vec::with_capacity(tree.nodes().len());
    // No longer than the tree is deep; the count guards a file with a loop in it.
    for _ in 0..tree.nodes().len() {
        let Some(node) = at else {
            break;
        };
        chain.push(*node);
        at = node.parent.map(|parent| &tree.nodes()[parent]);
    }
    chain
}

/// Whether every run of `tree` (plate) goes down within 45 degrees, the first and the last apart
/// where they are the `square_mm` an end leaves its face square by.
fn leans_within(tree: &SupportTree, square_mm: Scalar) -> bool {
    let mut path: Vec<Vec3> = (down_from_tip(tree).iter().map(|node| node.position)).collect();
    path.push(tree.landing().base);
    let last = path.len() - 2;
    path.windows(2).enumerate().all(|(index, run)| {
        let lean = run[0] - run[1];
        let is_end = last > 0 && (index == 0 || index == last);
        is_end && lean.length() <= square_mm + LEAN_SLACK_MM
            || lean.z > 0.0
                && lean.truncate().length() <= lean.z * MAX_LEAN_PER_DROP + LEAN_SLACK_MM
    })
}

/// Where a small pillar's foot carried to `at` (plate) stands: the nearest surface in reach that
/// looks up enough, else the first such face straight under `at`.
fn stood_at(placed: &Placed, at: Vec3) -> Option<Vec3> {
    let steepest_cos = LAST_RESORT_SLOPE_DEG.to_radians().cos();
    face_near(placed, at, -Vec3::Z, |normal| normal.z >= steepest_cos)
}
