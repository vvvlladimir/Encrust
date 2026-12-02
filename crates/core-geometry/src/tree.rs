//! The flat layout `bvh.rs` and `winding.rs` share: a node's left child is the next node, an
//! inner node names its right child, and a leaf its first face.

/// A node laid out depth first in one array.
pub(crate) trait FlatNode {
    /// Makes it the inner node whose right child is `right`.
    fn make_inner(&mut self, right: u32);
    /// Its right child moved `by` places, where it is an inner node.
    fn shift(&mut self, by: u32);
}

/// `root` over the subtrees `left` and `right`, each laid out from its own root, as one
/// thread building them in turn would have laid them.
pub(crate) fn joined<N: FlatNode>(mut root: N, left: Vec<N>, right: Vec<N>) -> Vec<N> {
    let far = 1 + left.len();
    root.make_inner(far as u32);
    let mut nodes = Vec::with_capacity(far + right.len());
    nodes.push(root);
    nodes.extend(shifted(left, 1));
    nodes.extend(shifted(right, far as u32));
    nodes
}

fn shifted<N: FlatNode>(nodes: Vec<N>, by: u32) -> impl Iterator<Item = N> {
    nodes.into_iter().map(move |mut node| {
        node.shift(by);
        node
    })
}
