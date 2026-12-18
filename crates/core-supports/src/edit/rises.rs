use super::column::holds_a_head;
use super::pillar::is_pillar;
use crate::group::Profiles;
use crate::pick::Part;
use crate::placed::Placed;
use crate::tree::SupportTree;

/// Whether a step straight up or down moves `part` of `tree` (model space): a foot keeps to what
/// it stands on, and a column a head hangs from keeps its height.
pub fn rises(tree: &SupportTree, part: Part, placed: &Placed, profiles: Profiles) -> bool {
    match part {
        Part::Foot => false,
        // A small pillar's lowest run goes with its foot.
        _ if is_pillar(tree, placed, profiles) => part != Part::Trunk,
        Part::Trunk => !holds_a_head(tree),
        // A tip on its trunk is aimed along the face it holds, whichever way that runs.
        Part::Node(node) => {
            node != tree.root_index() || tree.root().is_leaf() || !holds_a_head(tree)
        }
        // The head under that tip: its neck is the column's top, so only the tip would move.
        Part::Strut(child) => !tree
            .nodes()
            .get(child)
            .is_some_and(|node| node.is_leaf() && node.parent == Some(tree.root_index())),
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::{Bvh, Mesh, Transform, Vec3};

    use super::*;
    use crate::SupportPoint;
    use crate::edit::carried;
    use crate::edit::tests::{branched_twice, upper_joint};
    use crate::fixtures::{box_mesh, profile, trees_on};

    /// Whether a step up or down by 1 mm leaves `tree` other than it stood, beside `model`.
    fn moved_by_height(tree: &SupportTree, part: Part, placed: &Placed) -> bool {
        [1.0, -1.0].into_iter().any(|z| {
            carried(
                tree,
                tree.landing(),
                &[part],
                Vec3::Z * z,
                placed,
                &profile(),
            )
            .is_some_and(|now| now != *tree)
        })
    }

    #[test]
    fn a_part_rises_just_where_a_carry_moves_it_up_or_down() {
        // Its level floor is at the tips, so a head carried up or down is put back where it was.
        let held = box_mesh(Vec3::new(0.0, 0.0, 20.0), Vec3::splat(30.0));
        let bvh = Bvh::build(&held);
        let placed = Placed::new(&held, &bvh, Transform::default());
        let profile = profile();
        let profiles = Profiles::single(&profile);
        let lone = trees_on(
            &[SupportPoint::new(Vec3::new(10.0, 10.0, 20.0))],
            &Mesh::default(),
            Transform::default(),
            profiles,
        )
        .pop()
        .expect("a column in clear air stands");
        let (head, _) = (lone.struts().next()).expect("a head hangs from its neck");
        let branched = branched_twice();
        let joint = upper_joint(&branched);
        let root = branched.root_index();

        for (tree, part, expected) in [
            (&branched, Part::Node(joint), true),
            (&branched, Part::Strut(joint), true),
            (&branched, Part::Node(root), true),
            (&branched, Part::Trunk, true),
            (&branched, Part::Foot, false),
            (&lone, Part::Trunk, false),
            (&lone, Part::Foot, false),
            (&lone, Part::Strut(head), false),
        ] {
            assert_eq!(rises(tree, part, &placed, profiles), expected, "{part:?}");
            assert_eq!(
                moved_by_height(tree, part, &placed),
                expected,
                "a carry agrees on {part:?}"
            );
        }
    }
}
