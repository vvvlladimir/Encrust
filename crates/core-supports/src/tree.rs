use core_geometry::{Mat4, Scalar, Vec2, Vec3};

use serde::{Deserialize, Serialize};

use crate::Landing;

/// One joint of a support, in plate coordinates, hanging from the node below it, so the parent
/// link points down and the root is at the bottom.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TreeNode {
    pub position: Vec3,
    /// Radius of the strut arriving here, millimetres.
    pub radius_mm: Scalar,
    /// The node underneath, or `None` at the root.
    pub parent: Option<usize>,
    /// Index of the `SupportPoint` this node is the contact of, when it is one.
    pub point: Option<usize>,
    /// The group this tip's head is built to when it is not the tree's own: a tip merged
    /// into the trunk of a group with a heavier head. See `docs/decisions/0325`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub head: Option<u16>,
}

impl TreeNode {
    pub fn is_leaf(&self) -> bool {
        self.point.is_some()
    }
}

/// One support: the tips it holds, the struts carrying them down and where the trunk rests;
/// without branching a tree of one node (ADR 0040, `docs/design/supports.md`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SupportTree {
    nodes: Vec<TreeNode>,
    root: usize,
    landing: Landing,
    /// Which group's profile this tree is built to; see [`crate::Profiles`].
    group: u16,
}

impl SupportTree {
    /// `root` indexes `nodes`, and every other node reaches it through its parents.
    pub(crate) fn new(nodes: Vec<TreeNode>, root: usize, landing: Landing) -> Self {
        Self {
            nodes,
            root,
            landing,
            group: 0,
        }
    }

    /// Builds the whole tree to `group`, every head of it included.
    pub fn set_group(&mut self, group: u16) {
        self.group = group;
        for node in &mut self.nodes {
            node.head = None;
        }
    }

    /// Renumbers every group the tree is built to by `to`, its trunk's and each head's, as a
    /// plate of other groups takes it in.
    pub fn renumber_groups(&mut self, to: impl Fn(u16) -> u16) {
        self.group = to(self.group);
        for node in &mut self.nodes {
            node.head = node.head.map(&to);
        }
    }

    /// Builds the trunk to `group` and leaves each head to the group it names, forgetting
    /// the names that are now the tree's own.
    pub(crate) fn settle(&mut self, group: u16) {
        self.group = group;
        for node in &mut self.nodes {
            node.head = node.head.filter(|head| *head != group);
        }
    }

    /// Which group's profile the tree is built to: its trunk, its foot and every head
    /// that names no other.
    pub fn group(&self) -> u16 {
        self.group
    }

    /// Which group the head on `node` is built to.
    pub fn head_group(&self, node: usize) -> u16 {
        self.nodes
            .get(node)
            .and_then(|node| node.head)
            .unwrap_or(self.group)
    }

    /// The group of every tip the tree carries, in the order its nodes are stored.
    pub fn tip_groups(&self) -> impl Iterator<Item = u16> + '_ {
        self.nodes
            .iter()
            .filter(|node| node.is_leaf())
            .map(|node| node.head.unwrap_or(self.group))
    }

    /// The group each node is drawn in: a tip its own head's, any other the heaviest head hanging
    /// from it, so a lighter branch keeps its colour down to a heavier one.
    pub(crate) fn node_groups(&self, profiles: crate::Profiles) -> Vec<u16> {
        let mut groups: Vec<Option<u16>> = vec![None; self.nodes.len()];
        for (leaf, node) in self
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.is_leaf())
        {
            let head = node.head.unwrap_or(self.group);
            let mut at = Some(leaf);
            // No longer than the tree is deep; the count guards a file with a loop in it.
            for _ in 0..=self.nodes.len() {
                let Some(here) = at else {
                    break;
                };
                groups[here] = Some(groups[here].map_or(head, |was| profiles.heavier(was, head)));
                at = self.nodes[here].parent;
            }
        }
        groups
            .into_iter()
            .map(|group| group.unwrap_or(self.group))
            .collect()
    }

    /// The tree without the tips built to `group`, or `None` when its trunk is that
    /// group's or nothing is left to hold.
    #[must_use]
    pub fn without_group(&self, group: u16) -> Option<Self> {
        if self.group == group {
            return None;
        }
        let cut: Vec<usize> = (0..self.nodes.len())
            .filter(|node| self.nodes[*node].is_leaf() && self.head_group(*node) == group)
            .collect();
        self.without(&cut)
    }

    /// Moves every group the tree names above `group` one down, as dropping `group`
    /// does. Answers whether anything moved.
    pub fn close_up_over(&mut self, group: u16) -> bool {
        let mut moved = false;
        if self.group > group {
            self.group -= 1;
            moved = true;
        }
        for head in self.nodes.iter_mut().filter_map(|node| node.head.as_mut()) {
            if *head > group {
                *head -= 1;
                moved = true;
            }
        }
        moved
    }

    /// Bends the tree onto a knee: a new root at `position` that the old one hangs from,
    /// for a support that had to lean before it found room to stand.
    pub(crate) fn stand_on_knee(&mut self, position: Vec3, radius_mm: Scalar) {
        self.bend_under(self.root, position, radius_mm);
    }

    /// Bends the strut under `node` at a new joint at `position`, which hangs from what
    /// `node` hung from; under the root, the joint becomes the root.
    pub(crate) fn bend_under(&mut self, node: usize, position: Vec3, radius_mm: Scalar) {
        let knee = self.nodes.len();
        self.nodes.push(TreeNode {
            position,
            radius_mm,
            parent: self.nodes[node].parent,
            point: None,
            head: None,
        });
        self.nodes[node].parent = Some(knee);
        if node == self.root {
            self.root = knee;
        }
    }

    /// Bends the tree onto a knee at `position` and stands it on `landing` from there.
    pub(crate) fn lean_to(&mut self, position: Vec3, radius_mm: Scalar, landing: Landing) {
        self.stand_on_knee(position, radius_mm);
        self.landing = landing;
    }

    pub fn nodes(&self) -> &[TreeNode] {
        &self.nodes
    }

    /// The node the trunk descends from, the one every other node hangs off.
    pub fn root(&self) -> &TreeNode {
        &self.nodes[self.root]
    }

    pub fn root_index(&self) -> usize {
        self.root
    }

    /// Where the trunk under the root comes to rest.
    pub fn landing(&self) -> Landing {
        self.landing
    }

    /// The support points this tree holds up, in the order its nodes are stored.
    pub fn points(&self) -> impl Iterator<Item = usize> + '_ {
        self.nodes.iter().filter_map(|node| node.point)
    }

    /// Renumbers the points this tree holds as the points list reads once `taken`, sorted,
    /// have gone from it.
    pub(crate) fn close_up_points(&mut self, taken: &[usize]) {
        for point in self.nodes.iter_mut().filter_map(|node| node.point.as_mut()) {
            *point -= taken.partition_point(|before| *before < *point);
        }
    }

    /// How many tips the tree carries. One for a plain vertical column.
    pub fn tip_count(&self) -> usize {
        self.nodes.iter().filter(|node| node.is_leaf()).count()
    }

    /// The same tree with every position put through `matrix`, between model space and plate;
    /// radii are left alone so profile thickness survives model scaling.
    #[must_use]
    pub fn moved(&self, matrix: Mat4) -> Self {
        let mut moved = self.clone();
        for node in &mut moved.nodes {
            node.position = matrix.transform_point3(node.position);
        }
        moved.landing.base = matrix.transform_point3(moved.landing.base);
        moved.landing.pad_offset = matrix
            .transform_vector3(moved.landing.pad_offset.extend(0.0))
            .truncate();
        moved.landing.pad_cut = moved.landing.pad_cut.map(|cut| cut.moved(matrix));
        moved
    }

    /// Carries one node to `to`, which moves the struts meeting there with it: this is
    /// what bends a joint rather than lengthening a strut.
    pub fn move_node(&mut self, node: usize, to: Vec3) {
        if let Some(node) = self.nodes.get_mut(node) {
            node.position = to;
        }
    }

    /// Puts the foot at `base`, which always stands on the plate once a hand has aimed it.
    pub fn move_landing(&mut self, base: Vec3) {
        self.landing = Landing {
            base,
            on_model: false,
            pad_offset: Vec2::ZERO,
            pad_cut: None,
            on_support: false,
            in_plate: false,
        };
    }

    /// Builds every strut of the tree `radius_mm` wide, for one that is to be as thin as
    /// a small pillar all the way up.
    pub(crate) fn set_radius_mm(&mut self, radius_mm: Scalar) {
        for node in &mut self.nodes {
            node.radius_mm = radius_mm;
        }
    }

    /// Stands the tree on `landing`, for a trunk a hand has carried somewhere a column
    /// was dropped from again.
    pub(crate) fn stand_on(&mut self, landing: Landing) {
        self.landing = landing;
    }

    /// The tree without the nodes in `cut` and everything they hold up, or `None` when nothing is
    /// left to hold: the root went or every tip did; a joint left with nothing above goes too.
    #[must_use]
    pub fn without(&self, cut: &[usize]) -> Option<Self> {
        let mut kept: Vec<bool> = (0..self.nodes.len())
            .map(|node| !self.hangs_from(node, cut))
            .collect();
        loop {
            let mut holds = vec![false; self.nodes.len()];
            for (node, _) in self
                .nodes
                .iter()
                .enumerate()
                .filter(|(node, _)| kept[*node])
            {
                if let Some(parent) = self.nodes[node].parent {
                    holds[parent] = true;
                }
            }
            let bare: Vec<usize> = (0..self.nodes.len())
                .filter(|node| kept[*node] && !self.nodes[*node].is_leaf() && !holds[*node])
                .collect();
            if bare.is_empty() {
                break;
            }
            for node in bare {
                kept[node] = false;
            }
        }
        if !kept[self.root] {
            return None;
        }

        let mut renumbered = vec![0usize; self.nodes.len()];
        let mut next = 0;
        for (node, kept) in kept.iter().enumerate() {
            renumbered[node] = next;
            next += usize::from(*kept);
        }
        let nodes = self
            .nodes
            .iter()
            .enumerate()
            .filter(|(node, _)| kept[*node])
            .map(|(_, node)| TreeNode {
                parent: node.parent.map(|parent| renumbered[parent]),
                ..*node
            })
            .collect();
        Some(Self {
            nodes,
            root: renumbered[self.root],
            ..self.clone()
        })
    }

    /// Whether `node` is one of `cut` or hangs, through its parents, from one of them.
    fn hangs_from(&self, node: usize, cut: &[usize]) -> bool {
        let mut at = Some(node);
        // No longer than the tree is deep; the count guards a file with a loop in it.
        for _ in 0..=self.nodes.len() {
            let Some(here) = at else {
                return false;
            };
            if cut.contains(&here) {
                return true;
            }
            at = self.nodes.get(here).and_then(|node| node.parent);
        }
        false
    }

    /// Where the tree touches the model: the position of every tip it carries.
    pub fn contacts(&self) -> impl Iterator<Item = Vec3> + '_ {
        self.nodes
            .iter()
            .filter(|node| node.is_leaf())
            .map(|node| node.position)
    }

    /// Each support point the tree holds up with where its tip touches the model, which is off the
    /// point where that was stepped for room or air (ADR 0429, 0528).
    pub fn held(&self) -> impl Iterator<Item = (usize, Vec3)> + '_ {
        (self.nodes.iter()).filter_map(|node| Some((node.point?, node.position)))
    }

    /// Every strut, as the pair of nodes it runs between, child first.
    pub fn struts(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.nodes
            .iter()
            .enumerate()
            .filter_map(|(child, node)| node.parent.map(|parent| (child, parent)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::{profile, trees_on};
    use crate::{Profiles, SupportPoint};
    use core_geometry::{Mesh, Transform};

    /// Two tips close enough to share a trunk and a third further off to the side that joins
    /// them lower down, all 20 mm over the plate.
    fn branched() -> SupportTree {
        let points: Vec<SupportPoint> = [(10.0, 10.0), (13.0, 10.0), (11.5, 16.0)]
            .into_iter()
            .map(|(x, y)| SupportPoint::new(Vec3::new(x, y, 20.0)))
            .collect();
        let mut trees = trees_on(
            &points,
            &Mesh::default(),
            Transform::default(),
            Profiles::single(&profile()),
        );
        assert_eq!(trees.len(), 1, "the three tips share a trunk");
        trees.remove(0)
    }

    /// The node a tip hangs its head on: the one under the leaf holding `point`.
    fn neck_under(tree: &SupportTree, point: usize) -> usize {
        tree.nodes()
            .iter()
            .find(|node| node.point == Some(point))
            .and_then(|node| node.parent)
            .expect("a tip of a branched tree hangs from a neck")
    }

    #[test]
    fn a_tree_renumbered_builds_its_trunk_and_heads_to_the_groups_they_became() {
        let mut tree = branched();
        let leaf = (tree.nodes().iter()).position(|node| node.point == Some(2));
        let leaf = leaf.expect("tip 2 is a leaf");
        tree.nodes[leaf].head = Some(1);

        tree.renumber_groups(|group| group + 3);

        assert_eq!(tree.group(), 3, "the trunk of group 0 is now group 3's");
        assert_eq!(
            tree.head_group(leaf),
            4,
            "the head of group 1 is now group 4's"
        );
    }

    #[test]
    fn cutting_a_strut_takes_what_it_holds_and_leaves_the_rest_standing() {
        let tree = branched();
        let left = tree
            .without(&[neck_under(&tree, 2)])
            .expect("two tips are still held");

        assert_eq!(left.tip_count(), 2);
        assert_eq!(left.points().collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!(
            left.landing(),
            tree.landing(),
            "the trunk stands where it stood"
        );
        for (child, parent) in left.struts() {
            assert!(
                child < left.nodes().len() && parent < left.nodes().len(),
                "every strut still runs between two nodes of the tree"
            );
        }
        assert!(
            left.nodes()
                .iter()
                .enumerate()
                .all(|(at, node)| node.is_leaf() || left.struts().any(|(_, parent)| parent == at)),
            "no joint is left holding nothing"
        );
    }

    #[test]
    fn cutting_the_joint_two_tips_meet_at_takes_both() {
        let tree = branched();
        let joint = tree.nodes()[neck_under(&tree, 0)]
            .parent
            .expect("the neck hangs from the joint the pair meets at");
        let left = tree.without(&[joint]).expect("the third tip is still held");
        assert_eq!(left.points().collect::<Vec<_>>(), vec![2]);
    }

    /// A tip of group 0 and a tip of group 1, which has the heavier head and the same
    /// width, grown into one trunk built to group 1.
    fn mixed() -> SupportTree {
        let mut heavy = profile();
        heavy.tip.contact_diameter_mm += 0.2;
        let table = [profile(), heavy];
        let points = [
            SupportPoint::new(Vec3::new(10.0, 10.0, 20.0)),
            SupportPoint::new(Vec3::new(13.0, 10.0, 20.0)).in_group(1),
        ];
        let profiles = Profiles::new(&table).expect("two groups");
        let mut trees = trees_on(&points, &Mesh::default(), Transform::default(), profiles);
        assert_eq!(trees.len(), 1, "the two tips share a trunk");
        trees.remove(0)
    }

    #[test]
    fn dropping_the_group_of_a_merged_tip_takes_that_tip_alone() {
        let tree = mixed();
        let mut left = tree.without_group(0).expect("the heavy tip still stands");
        assert_eq!(left.tip_groups().collect::<Vec<_>>(), vec![1]);
        assert!(left.close_up_over(0), "group 1 moves down into the gap");
        assert_eq!(left.group(), 0);
        assert_eq!(left.tip_groups().collect::<Vec<_>>(), vec![0]);
        assert!(
            tree.without_group(1).is_none(),
            "the trunk goes with the group it is built to"
        );
    }

    #[test]
    fn a_tree_moved_to_a_group_takes_every_head_with_it() {
        let mut tree = mixed();
        tree.set_group(3);
        assert_eq!(tree.tip_groups().collect::<Vec<_>>(), vec![3, 3]);
    }

    #[test]
    fn cutting_every_tip_leaves_no_support() {
        let tree = branched();
        let necks: Vec<usize> = (0..3).map(|point| neck_under(&tree, point)).collect();
        assert!(tree.without(&necks).is_none());
    }

    #[test]
    fn cutting_the_root_leaves_no_support() {
        let tree = branched();
        assert!(tree.without(&[tree.root_index()]).is_none());
    }
}
