use core_geometry::Vec3;
use printer_profiles::SupportProfile;

use super::column::{KNEE_OVER_FOOT_MM, lower_root, lowest_top_mm};
use super::footing::footing_under;
use super::joint::settle;
use super::pillar::{is_pillar, pillar_tip_carried};
use super::{Refused, by_hand, eased, on_model};
use crate::column::{MAX_LEAN_PER_DROP, has_head, head_of};
use crate::group::Profiles;
use crate::lost::Unstood;
use crate::placed::Placed;
use crate::space::Space;
use crate::tree::{SupportTree, TreeNode};

/// Tree `index` of `frozen` (model space) with tip `tip` put down at `to` (plate), neck and all,
/// its foot left where it stands while 45 degrees reach it; or why not (ADR 0510).
pub fn tip_carried(
    frozen: &[SupportTree],
    index: usize,
    tip: usize,
    to: Vec3,
    placed: &Placed,
    profiles: Profiles,
) -> Result<SupportTree, Refused> {
    let tree = frozen.get(index).ok_or(Refused::NoHold)?;
    let space = Space::of(placed).ok_or(Refused::NoHold)?;
    (tree.nodes().get(tip).filter(|node| node.is_leaf())).ok_or(Refused::NoHold)?;
    let contact = on_model(placed, to).ok_or(Refused::NoHold)?;
    if is_pillar(tree, placed, profiles) {
        return pillar_tip_carried((frozen, index), contact, placed, profiles);
    }
    let profile = &by_hand(profiles.of(tree.group()));
    let carried = head_put(tree, tip, contact, placed, profile)?;
    let kept = foot_kept(&carried, tip, space, profile)
        .ok_or(Refused::Leans)
        .and_then(|kept| eased(tree, &kept, placed, profile));
    kept.or_else(|why| {
        let under = stood_under(&carried, tip, placed, space, profile).ok_or(why)?;
        eased(tree, &under, placed, profile)
    })
}

/// `tree` with tip `tip` at `contact` (plate) and its neck one head out along the face there.
fn head_put(
    tree: &SupportTree,
    tip: usize,
    contact: Vec3,
    placed: &Placed,
    profile: &SupportProfile,
) -> Result<SupportTree, Refused> {
    let space = Space::of(placed).ok_or(Refused::NoHold)?;
    let node = tree.nodes()[tip];
    let neck = head_of(placed, contact, profile).map_err(|why| match why {
        Unstood::FacesUp => Refused::NoHold,
        Unstood::HeadBlocked | Unstood::NoGround => Refused::Collides,
    })?;
    let mut carried = tree.clone();
    space.put(&mut carried, tip, contact);
    let Some(parent) = node.parent else {
        return Ok(carried);
    };
    // A head with no room under it would run through the model.
    if !has_head(contact, neck) {
        return Err(Refused::Collides);
    }
    let shared = (tree.nodes().iter().enumerate())
        .any(|(index, other)| other.parent == Some(parent) && index != tip);
    if shared {
        // A neck other branches hang from is their joint: the tip takes a neck of its own.
        carried.bend_under(tip, space.model(neck), node.radius_mm);
    } else {
        space.put(&mut carried, parent, neck);
    }
    Ok(carried)
}

/// `carried` bent to stand on the foot it stood on: the joints under tip `tip` lowered to 45
/// degrees, or a knee over the foot; `None` where the foot is out of reach of that.
fn foot_kept(
    carried: &SupportTree,
    tip: usize,
    space: Space,
    profile: &SupportProfile,
) -> Option<SupportTree> {
    let landing = carried.landing();
    if landing.in_plate {
        return None;
    }
    let mut kept = carried.clone();
    let Some(neck) = kept.nodes()[tip].parent.filter(|_| !landing.on_support) else {
        return Some(kept);
    };
    if neck != kept.root_index() {
        let mut under = kept.nodes()[neck].parent;
        // No longer than the tree is deep; the count guards a file with a loop in it.
        for _ in 0..kept.nodes().len() {
            let Some(joint) = under.filter(|joint| *joint != kept.root_index()) else {
                break;
            };
            settle(&mut kept, joint, space);
            under = kept.nodes()[joint].parent;
        }
        return lower_root(&mut kept, space, profile).then_some(kept);
    }
    let (top, base) = (space.node(&kept, neck), space.plate(landing.base));
    let across_mm = (base - top).truncate().length();
    if across_mm > KNEE_OVER_FOOT_MM {
        let knee = base.with_z(top.z - across_mm / MAX_LEAN_PER_DROP);
        if knee.z < lowest_top_mm(&space.plate_landing(landing), profile) {
            return None;
        }
        let radius_mm = kept.root().radius_mm;
        kept.stand_on_knee(space.model(knee), radius_mm);
    }
    Some(kept)
}

/// The head of `carried` on a trunk straight under its neck; a support of several tips as it is,
/// for its joints and foot to give way.
fn stood_under(
    carried: &SupportTree,
    tip: usize,
    placed: &Placed,
    space: Space,
    profile: &SupportProfile,
) -> Option<SupportTree> {
    if carried.tip_count() > 1 {
        return Some(carried.clone());
    }
    let head = carried.nodes()[tip];
    let mut nodes = vec![head];
    if let Some(neck) = head.parent {
        nodes[0].parent = Some(1);
        nodes.push(TreeNode {
            parent: None,
            ..carried.nodes()[neck]
        });
    }
    let root = nodes.len() - 1;
    let from = space.plate(nodes[root].position);
    let landing = footing_under(placed, from, carried.root().radius_mm, 1, profile)?;
    let mut under = SupportTree::new(nodes, root, space.model_landing(landing));
    under.settle(carried.group());
    Some(under)
}
