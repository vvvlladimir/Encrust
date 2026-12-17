use core_geometry::{Mesh, Scalar, Vec3, ball};

use super::head::sweep_head;
use super::tube::RING_EPSILON_MM;
use super::{append, in_groups, is_small, mesh_tree, slot_of};
use crate::group::Profiles;
use crate::placed::Placed;
use crate::tree::SupportTree;

/// The rings of a contact's ball, pole to pole.
const CONTACT_BALL_RINGS: usize = 4;

/// A model's tips apart from what carries them, one entry per group in group order: what a
/// view showing only where the supports touch draws (ADR 0503).
#[derive(Debug, Clone, Default)]
pub struct TipMeshes {
    /// Each tip's head, from its contact out to its neck; a small pillar whole, as both its
    /// ends touch the model.
    pub heads: Vec<Mesh>,
    /// A ball the contact's own width on each contact, at both ends of a small pillar.
    pub contacts: Vec<Mesh>,
    /// Each tip's contact and neck, a small pillar's two ends: the way it leaves the model.
    pub needles: Vec<Vec<[Vec3; 2]>>,
}

/// The tips of `trees`, in plate coordinates like them; `placed` is what a small pillar
/// is built against, as it prints.
pub fn mesh_tips(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> TipMeshes {
    let slots = profiles.groups().count();
    let heads = in_groups(trees, slots, |slots, tree| {
        if is_small(tree, profiles.of(tree.group())) {
            mesh_tree(slots, tree, profiles, placed);
            return;
        }
        for tip in tips_of(tree, profiles) {
            sweep_head(
                slots.of(tip.group),
                tip.contact,
                tip.neck,
                profiles.of(tip.group),
            );
        }
    });
    let contacts = in_groups(trees, slots, |slots, tree| {
        for tip in tips_of(tree, profiles) {
            let sides = profiles.of(tip.group).facets as usize;
            let ends = [Some(tip.contact), tip.small.then_some(tip.neck)];
            for end in ends.into_iter().flatten() {
                let contact = ball(end, tip.contact_mm, CONTACT_BALL_RINGS, sides);
                append(slots.of(tip.group), &contact);
            }
        }
    });
    let mut needles = vec![Vec::new(); slots];
    for tip in trees.iter().flat_map(|tree| tips_of(tree, profiles)) {
        needles[slot_of(tip.group, slots)].push([tip.contact, tip.neck]);
    }
    TipMeshes {
        heads,
        contacts,
        needles,
    }
}

/// One tip: where it touches, where its head ends and the group its head is built to.
struct Tip {
    group: u16,
    contact: Vec3,
    neck: Vec3,
    /// The radius it touches the model in, millimetres.
    contact_mm: Scalar,
    /// Whether it is a small pillar's, whose neck is where it stands on the model.
    small: bool,
}

/// The tips of `tree`; a small pillar's runs to where it stands.
fn tips_of<'a>(tree: &'a SupportTree, profiles: Profiles<'a>) -> impl Iterator<Item = Tip> + 'a {
    let profile = profiles.of(tree.group());
    let small = is_small(tree, profile).then(|| profile.small_pillar.radius_mm());
    let leaves = tree.nodes().iter().enumerate();
    leaves.filter_map(move |(leaf, node)| {
        let neck = head_neck(tree, profiles, leaf)?;
        let group = tree.head_group(leaf);
        Some(match small {
            Some(radius_mm) => Tip {
                group,
                contact: node.position,
                neck: tree.landing().base,
                contact_mm: radius_mm,
                small: true,
            },
            None => Tip {
                group,
                contact: node.position,
                neck,
                contact_mm: profiles.of(group).contact_radius_mm(),
                small: false,
            },
        })
    })
}

/// Where the head on tip `leaf` of `tree` ends: one `[top]` long toward the node it hangs
/// from, no longer than the strut to it; none for a joint or a strut too short to have one.
pub(crate) fn head_neck(tree: &SupportTree, profiles: Profiles, leaf: usize) -> Option<Vec3> {
    let nodes = tree.nodes();
    let node = nodes.get(leaf).filter(|node| node.is_leaf())?;
    let toward = node
        .parent
        .map_or(tree.landing().base, |parent| nodes[parent].position);
    let offset = toward - node.position;
    let length_mm = offset.length();
    if length_mm < RING_EPSILON_MM {
        return None;
    }
    let head_mm = profiles
        .of(tree.head_group(leaf))
        .top
        .length_mm
        .min(length_mm);
    Some(node.position + offset * (head_mm / length_mm))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SupportPoint;
    use crate::fixtures::{box_mesh, profile, trees_on};
    use core_geometry::{Bvh, Transform, aabb_of};

    /// The tips of `trees` standing over `model`.
    fn tips_over(model: &Mesh, trees: &[SupportTree], profiles: Profiles) -> TipMeshes {
        let bvh = Bvh::build(model);
        mesh_tips(
            trees,
            &Placed::new(model, &bvh, Transform::default()),
            profiles,
        )
    }

    #[test]
    fn a_column_on_the_plate_has_one_tip_reaching_one_head_down_from_its_contact() {
        let profile = profile();
        let profiles = Profiles::single(&profile);
        let contact = Vec3::new(10.0, 10.0, 20.0);
        let trees = trees_on(
            &[SupportPoint::new(contact)],
            &Mesh::default(),
            Transform::default(),
            profiles,
        );

        let tips = tips_over(&Mesh::default(), &trees, profiles);

        assert_eq!(tips.needles, vec![vec![[contact, tips.needles[0][0][1]]]]);
        let [_, neck] = tips.needles[0][0];
        let head_mm = contact.distance(neck);
        assert!(
            (head_mm - profile.top.length_mm).abs() < 1e-4,
            "the head is {} mm long, got {head_mm}",
            profile.top.length_mm
        );
        let lowest = aabb_of(&tips.heads[0].vertices).map(|aabb| aabb.mins.z);
        assert!(
            lowest.is_some_and(|z| z > 20.0
                - profile.top.length_mm
                - profile.pillar_radius_mm()
                - 1e-3),
            "the head stops near its neck, not at the plate: {lowest:?}"
        );
        let ball = aabb_of(&tips.contacts[0].vertices).expect("a ball on the contact");
        let radius_mm = profile.contact_radius_mm();
        let middle = (ball.mins + ball.maxs) * 0.5;
        assert!(
            middle.distance(contact) < 1e-4
                && ((ball.maxs.z - ball.mins.z) / 2.0 - radius_mm).abs() < 1e-4,
            "a ball of {radius_mm} mm about {contact}, got {ball:?}"
        );
    }

    #[test]
    fn no_trees_have_no_tips() {
        let profile = profile();
        let tips = tips_over(&Mesh::default(), &[], Profiles::single(&profile));
        assert!(tips.heads[0].faces.is_empty() && tips.contacts[0].faces.is_empty());
        assert!(tips.needles[0].is_empty());
    }

    #[test]
    fn a_small_pillar_is_drawn_whole_with_a_contact_at_each_end() {
        let profile = profile();
        let profiles = Profiles::single(&profile);
        let shelf = box_mesh(Vec3::ZERO, Vec3::splat(10.0));
        let contact = Vec3::new(5.0, 5.0, 20.0);
        let trees = trees_on(
            &[SupportPoint::new(contact)],
            &shelf,
            Transform::default(),
            profiles,
        );
        assert!(
            is_small(&trees[0], &profile),
            "it runs from the shelf to the contact"
        );

        let tips = tips_over(&shelf, &trees, profiles);

        let lowest = aabb_of(&tips.heads[0].vertices).map(|aabb| aabb.mins.z);
        assert!(
            lowest.is_some_and(|z| z < 10.0 + 1e-3),
            "whole, it reaches the shelf top at 10 mm: {lowest:?}"
        );
        let [from, to] = tips.needles[0][0];
        assert!(
            from == contact && (to.z - 10.0).abs() < 0.5,
            "its line runs from the contact down to the shelf at 10 mm, got {from} to {to}"
        );
        let radius_mm = profile.small_pillar.radius_mm();
        let balls = aabb_of(&tips.contacts[0].vertices).expect("a ball at each end");
        assert!(
            (balls.maxs.z - (20.0 + radius_mm)).abs() < 1e-3
                && (balls.mins.z - (to.z - radius_mm)).abs() < 1e-3,
            "balls of {radius_mm} mm about 20 mm and {}, got {balls:?}",
            to.z
        );
    }
}
