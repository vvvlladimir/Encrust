use core_geometry::{Scalar, Transform, Vec3};

use crate::pick::Part;
use crate::space::Space;
use crate::tree::{SupportTree, TreeNode};

/// What `part` of `was` is called in `now`, both model space, once carried by `step` (plate mm): a
/// small pillar bent or grown again has other nodes, and a part gone from it is its tip (ADR 0510).
pub fn renamed(
    part: Part,
    was: &SupportTree,
    now: &SupportTree,
    step: Vec3,
    transform: Transform,
) -> Part {
    let (Part::Node(node) | Part::Strut(node)) = part else {
        return part;
    };
    if keeps_nodes(was, now) {
        return part;
    }
    let stands_at = |space: Space| {
        let to = space.plate(was.nodes().get(node)?.position) + step;
        (0..now.nodes().len()).find(|index| space.node(now, *index).distance(to) <= SAME_PLACE_MM)
    };
    let found = Space::new(transform).and_then(stands_at);
    let tip = now.nodes().iter().position(TreeNode::is_leaf);
    match (part, found) {
        (Part::Node(_), Some(found)) => Part::Node(found),
        (Part::Strut(_), Some(found)) if found != now.root_index() => Part::Strut(found),
        _ => tip.map_or(part, Part::Node),
    }
}

/// Whether every node of `was` is the same one in `now`, where a bend may only have been added.
fn keeps_nodes(was: &SupportTree, now: &SupportTree) -> bool {
    let count = was.nodes().len();
    count <= now.nodes().len()
        && (was.nodes().iter().zip(now.nodes())).all(|(a, b)| {
            let bent = b.parent.is_some_and(|parent| parent >= count);
            a.point == b.point && (a.parent == b.parent || bent)
        })
}

/// How near where it was carried a joint stands to be the same one, mm: float noise from the
/// model's transform.
const SAME_PLACE_MM: Scalar = 1e-2;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Landing;

    /// A pillar from a tip at z = 10 down through `bends` to a foot at z = 0, stored in `order`.
    fn pillar(bends: &[Vec3], order: &[usize]) -> SupportTree {
        let path: Vec<Vec3> = std::iter::once(Vec3::Z * 10.0)
            .chain(bends.iter().copied())
            .collect();
        let stored = |on_path: usize| order.iter().position(|at| *at == on_path);
        let nodes = order
            .iter()
            .map(|on_path| TreeNode {
                position: path[*on_path],
                radius_mm: 0.25,
                parent: stored(on_path + 1),
                point: (*on_path == 0).then_some(0),
                head: None,
            })
            .collect();
        let root = stored(path.len() - 1).expect("the last bend is stored");
        SupportTree::new(nodes, root, Landing::on_part(Vec3::ZERO))
    }

    #[test]
    fn a_joint_is_followed_where_the_bends_round_it_are_made_anew() {
        let bends = [
            Vec3::new(0.0, 0.0, 9.5),
            Vec3::new(1.0, 0.0, 6.0),
            Vec3::new(0.0, 0.0, 0.5),
        ];
        let step = Vec3::Y * 0.5;
        let was = pillar(&bends, &[0, 1, 2, 3]);
        let now = pillar(&bends.map(|bend| bend + step), &[0, 2, 3, 1]);
        let name = |part| renamed(part, &was, &now, step, Transform::default());
        assert_eq!(name(Part::Node(2)), Part::Node(1));
        assert_eq!(name(Part::Strut(2)), Part::Strut(1));
        assert_eq!(name(Part::Trunk), Part::Trunk, "a trunk is named by itself");
    }

    #[test]
    fn a_joint_gone_from_a_pillar_grown_again_is_its_tip() {
        let was = pillar(&[Vec3::new(1.0, 0.0, 6.0)], &[1, 0]);
        let now = pillar(&[], &[0]);
        let name = |part| renamed(part, &was, &now, Vec3::ZERO, Transform::default());
        assert_eq!(name(Part::Node(0)), Part::Node(0), "the tip is all it has");
        assert_eq!(name(Part::Strut(1)), Part::Node(0));
    }

    #[test]
    fn a_knee_added_under_a_support_renames_nothing() {
        let was = pillar(&[Vec3::Z * 8.0], &[0, 1]);
        let mut now = was.clone();
        now.stand_on_knee(Vec3::new(1.0, 0.0, 5.0), 0.25);
        let named = renamed(Part::Node(1), &was, &now, Vec3::X, Transform::default());
        assert_eq!(named, Part::Node(1));
    }
}
