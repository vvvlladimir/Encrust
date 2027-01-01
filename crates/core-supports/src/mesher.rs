use crate::placed::Placed;
use core_geometry::{Mesh, Scalar, Vec3};
use printer_profiles::SupportProfile;
use rayon::prelude::*;
use std::borrow::Cow;

use crate::Landing;
use crate::base::{braces, skate, toe_of};
use crate::buttress::buttresses;
use crate::group::Profiles;
use crate::raft::raft;
use crate::tree::{SupportTree, TreeNode};

mod tube;

use tube::{
    RING_EPSILON_MM, Ring, Tube, along_to_level_mm, empty_tube, push, round_off, sweep,
    under_level_mm,
};

mod crowded;
mod foot;
mod head;
mod sound;
mod tips;
pub use crowded::crowded;
pub(crate) use foot::footing_radius_mm;
use foot::{FOOT_BITE, flare, foot, foot_tip, trunk_base_mm, trunk_bottom};
pub use foot::{FOOT_TAPER, foot_bevel_mm};
pub(crate) use head::ground_normal;
pub(crate) use head::mesh_head;
use head::{apex_of, head};
use sound::radius_at;
pub(crate) use sound::{Fault, LEAST_AIR_MM, airy, bodies, faults, sound};
pub(crate) use tips::head_neck;
pub use tips::{TipMeshes, mesh_tips};

/// Which set of measurements a support is built from.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Style {
    /// The thin model-to-model strut of `[small_pillar]` rather than a regular support.
    small: bool,
    /// The deepest a tip may bite, millimetres: half the wall behind its contact, so a
    /// tip on a thin edge is not pushed out through the far side.
    bite_limit_mm: Scalar,
    /// The outward normal of the face a tip sits on, where it sits on one.
    face: Option<Vec3>,
    /// The outward normal of the face of the model a trunk stands on, where it does.
    ground: Option<Vec3>,
}

impl Style {
    /// A support is small when it runs between two parts of the model and carries one tip; a trunk
    /// under several tips keeps its own width.
    fn of(tree: &SupportTree, profile: &SupportProfile) -> Self {
        Self {
            small: profile.small_pillar.enabled
                && tree.landing().on_model
                && !tree.landing().on_support
                && tree.tip_count() == 1
                && run_mm(tree) <= longest_run_mm(profile),
            bite_limit_mm: Scalar::INFINITY,
            face: None,
            ground: None,
        }
    }

    /// How far the tip bites into the model, millimetres.
    fn bite_mm(self, profile: &SupportProfile) -> Scalar {
        let depth_mm = if self.small {
            profile.small_pillar.upper_depth_mm
        } else {
            profile.tip.contact_depth_mm
        };
        depth_mm.min(self.bite_limit_mm)
    }

    /// Width of the body, millimetres, given what the tree itself asked for.
    fn body_radius_mm(self, node_radius_mm: Scalar, profile: &SupportProfile) -> Scalar {
        if self.small {
            profile.small_pillar.radius_mm().min(node_radius_mm)
        } else {
            node_radius_mm
        }
    }
}

/// How wide the run under each node of `tree` is drawn, mm: a strut one width, and the trunk from
/// its width under the root to the one it stands on.
pub(crate) fn drawn_radii_mm(
    tree: &SupportTree,
    profile: &SupportProfile,
) -> (Vec<Scalar>, (Scalar, Scalar)) {
    let style = Style::of(tree, profile);
    let of = |node: &TreeNode| style.body_radius_mm(node.radius_mm, profile);
    let trunk = (of(tree.root()), trunk_base_mm(tree, profile, style));
    (tree.nodes().iter().map(of).collect(), trunk)
}

/// How many of its own diameters long a small pillar may run: a resin wire about 35 times as long
/// as it is wide starts to wave as it prints, and the peel pulls on it too (ADR 0340).
const SLENDER: Scalar = 30.0;

/// The longest run a small pillar is built thin over, millimetres: the profile's, held to
/// [`SLENDER`] of its diameters so a thin strut stays stiff enough to print.
pub(crate) fn longest_run_mm(profile: &SupportProfile) -> Scalar {
    profile
        .small_pillar
        .max_length_mm
        .min(SLENDER * profile.small_pillar.diameter_mm)
}

/// How far a one-tip tree runs from its contact to where it stands, along its struts,
/// millimetres.
pub(crate) fn run_mm(tree: &SupportTree) -> Scalar {
    let nodes = tree.nodes();
    let struts: Scalar = tree
        .struts()
        .map(|(child, parent)| nodes[child].position.distance(nodes[parent].position))
        .sum();
    struts + tree.root().position.distance(tree.landing().base)
}

/// Whether `tree` is built as the thin strut of `[small_pillar]` and not to the width of
/// its own nodes: what it can carry, and what it can stand on, go by that width.
pub(crate) fn is_small(tree: &SupportTree, profile: &SupportProfile) -> bool {
    Style::of(tree, profile).small
}

/// Welds every support into one plate-coordinate mesh of overlapping closed tubes the winding
/// fill unions; `placed` is kept clear of (ADR 0008, 0041, 0094, 0252, 0325).
pub fn mesh_trees(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> Mesh {
    let trees = &propped(trees, placed, profiles);
    let mut mesh = in_groups(trees, 1, |slots, tree| {
        mesh_tree(slots, tree, profiles, placed);
    })
    .pop()
    .unwrap_or_default();
    for (from, to, radius_mm, group) in braces(trees, placed, profiles) {
        sweep(&mut mesh, &brace(from, to, radius_mm, profiles.of(group)));
    }
    mesh_raft(&mut mesh, trees, placed, profiles);
    mesh
}

/// A model's supports meshed apart: the columns of each group and the raft they stand on.
#[derive(Debug, Clone, Default)]
pub struct GroupMeshes {
    /// One mesh per group, in group order.
    pub groups: Vec<Mesh>,
    pub raft: Option<Mesh>,
}

/// The same supports as [`mesh_trees`], one mesh per group in group order for drawing apart,
/// and the raft on its own; a strut goes with its heaviest head, a trunk and foot with the
/// tree, a brace with its group.
pub fn mesh_groups(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> GroupMeshes {
    let trees = &propped(trees, placed, profiles);
    let mut meshes = in_groups(trees, profiles.groups().count(), |slots, tree| {
        mesh_tree(slots, tree, profiles, placed);
    });
    for (from, to, radius_mm, group) in braces(trees, placed, profiles) {
        let slot = slot_of(group, meshes.len());
        sweep(
            &mut meshes[slot],
            &brace(from, to, radius_mm, profiles.of(group)),
        );
    }
    GroupMeshes {
        groups: meshes,
        raft: raft(trees, placed, profiles),
    }
}

/// `trees` and the buttresses they want, which are meshed, braced and stood on the raft
/// like any other support but never kept: they follow the trunks they prop.
fn propped(trees: &[SupportTree], placed: &Placed, profiles: Profiles) -> Vec<SupportTree> {
    let mut all = trees.to_vec();
    all.extend(buttresses(trees, placed, profiles));
    all
}

/// One support on its own, without the braces and the raft it would share with others.
pub fn mesh_alone(tree: &SupportTree, profiles: Profiles, placed: &Placed) -> Mesh {
    let mut mesh = Mesh::default();
    mesh_tree(
        &mut Slots(std::slice::from_mut(&mut mesh)),
        tree,
        profiles,
        placed,
    );
    mesh
}

/// Every tree of `trees` meshed by `mesh` into `slots` meshes, a chunk of trees per thread,
/// joined in order so the mesh is the one meshing them one by one gives.
fn in_groups(
    trees: &[SupportTree],
    slots: usize,
    mesh: impl Fn(&mut Slots, &SupportTree) + Sync,
) -> Vec<Mesh> {
    let chunks: Vec<Vec<Mesh>> = trees
        .par_chunks(TREES_PER_THREAD)
        .map(|chunk| {
            let mut meshes = vec![Mesh::default(); slots];
            for tree in chunk {
                mesh(&mut Slots(&mut meshes), tree);
            }
            meshes
        })
        .collect();
    let mut meshes = vec![Mesh::default(); slots];
    for chunk in chunks {
        for (mesh, part) in meshes.iter_mut().zip(&chunk) {
            append(mesh, part);
        }
    }
    meshes
}

/// How many trees one thread meshes at a time: enough that joining the parts costs little
/// beside meshing them.
const TREES_PER_THREAD: usize = 32;

/// The meshes a tree's bodies go into, one per group, or one for every group.
struct Slots<'a>(&'a mut [Mesh]);

impl Slots<'_> {
    /// The mesh `group` is drawn in: group 0's when there is no slot of its own.
    fn of(&mut self, group: u16) -> &mut Mesh {
        &mut self.0[slot_of(group, self.0.len())]
    }
}

/// The slot of `slots` `group` is drawn in: group 0's when there is no slot of its own.
pub(super) fn slot_of(group: u16, slots: usize) -> usize {
    let slot = usize::from(group);
    if slot < slots { slot } else { 0 }
}

fn mesh_tree(slots: &mut Slots, tree: &SupportTree, profiles: Profiles, placed: &Placed) {
    let firsts: Vec<usize> = slots.0.iter().map(|mesh| mesh.vertices.len()).collect();
    for body in bodies(tree, profiles, placed) {
        sweep(slots.of(body.group), &body.tube);
    }
    let profile = profiles.of(tree.group());
    stand_on(slots.of(tree.group()), &drawn(tree, profile), profile);
    // An end sunk into a model resting on the plate would pass under it: the plate stops it,
    // as it stops what prints.
    for (mesh, first) in slots.0.iter_mut().zip(firsts) {
        for vertex in &mut mesh.vertices[first..] {
            vertex.z = vertex.z.max(0.0);
        }
    }
}

/// `tree` as it is drawn: a lone tip whose pillar is shorter than its head is one tube from the
/// contact to its foot or the plate, with no joint at its neck to bulge round it (ADR 0427).
pub(crate) fn drawn<'a>(tree: &'a SupportTree, profile: &SupportProfile) -> Cow<'a, SupportTree> {
    let landing = tree.landing();
    let [tip, root] = match tree.nodes() {
        [a, b] if a.is_leaf() => [a, b],
        [a, b] if b.is_leaf() => [b, a],
        _ => return Cow::Borrowed(tree),
    };
    let pillar_mm = root.position.z - landing.pillar_bottom_z(profile);
    if landing.on_model || landing.on_support || pillar_mm >= tip.position.distance(root.position) {
        return Cow::Borrowed(tree);
    }
    let alone = TreeNode {
        parent: None,
        ..*tip
    };
    let mut drawn = SupportTree::new(vec![alone], 0, landing);
    drawn.set_group(tree.group());
    Cow::Owned(drawn)
}

fn mesh_raft(mesh: &mut Mesh, trees: &[SupportTree], placed: &Placed, profiles: Profiles) {
    if let Some(slab) = raft(trees, placed, profiles) {
        append(mesh, &slab);
    }
}

/// Adds `other` to `mesh` as a solid of its own, renumbering its faces.
fn append(mesh: &mut Mesh, other: &Mesh) {
    let offset = mesh.vertices.len() as u32;
    mesh.vertices.extend_from_slice(&other.vertices);
    mesh.faces.extend(
        other
            .faces
            .iter()
            .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
    );
}

/// Whatever the tree stands on: the flare, then a round foot as rings or a skate; nothing on the
/// model, no foot on a raft, which the flare stands on instead (ADR 0266).
fn stand_on(mesh: &mut Mesh, tree: &SupportTree, profile: &SupportProfile) {
    if tree.landing().on_model || tree.landing().in_plate {
        return;
    }
    let style = Style::of(tree, profile);
    if let Some(tube) = flare(tree, profile, style) {
        let first = mesh.vertices.len();
        sweep(mesh, &tube);
        // Each ring stays level and follows the trunk's axis, so a leaning trunk keeps its
        // fillet round it rather than beside it.
        let base = tree.landing().base;
        for vertex in &mut mesh.vertices[first..] {
            let axis = trunk_axis_at(tree, profile, vertex.z);
            vertex.x += axis.x - base.x;
            vertex.y += axis.y - base.y;
        }
    }
    if profile.raft.enabled {
        return;
    }
    if profile.bottom.shape.is_round() {
        if let Some(tube) = foot(tree, profile, style) {
            let first = mesh.vertices.len();
            sweep(mesh, &tube);
            if let Some(cut) = tree.landing().pad_cut {
                let centre = tree.landing().pad_centre();
                for vertex in &mut mesh.vertices[first..] {
                    *vertex = cut.pull_in(centre, *vertex);
                }
            }
        }
        return;
    }

    let base = tree.landing().base;
    skate(mesh, Vec3::new(base.x, base.y, 0.0), toe_of(tree), profile);
}

/// One brace of `radius_mm`, as a tube between two points on neighbouring trunks.
fn brace(from: Vec3, to: Vec3, radius_mm: Scalar, profile: &SupportProfile) -> Tube {
    let offset = to - from;
    let length = offset.length();
    if length < RING_EPSILON_MM {
        return empty_tube(from);
    }

    let mut rings = Vec::with_capacity(2);
    push(&mut rings, 0.0, radius_mm);
    push(&mut rings, length, radius_mm);

    Tube {
        top: from,
        direction: offset / length,
        rings,
        sides: profile.facets as usize,
        apex: None,
        tail: None,
        floor_z: None,
    }
}

/// The tube of one strut, from `child` down past `parent` into the joint below it.
fn strut(
    tree: &SupportTree,
    child: usize,
    parent: usize,
    profile: &SupportProfile,
    style: Style,
) -> Tube {
    let nodes = tree.nodes();
    let (from, to) = (nodes[child].position, nodes[parent].position);
    let offset = to - from;
    let length = offset.length();
    if length < RING_EPSILON_MM {
        return empty_tube(from);
    }
    let direction = offset / length;
    let body_mm = style.body_radius_mm(nodes[child].radius_mm, profile);

    // One width down to the joint, under which the next, no narrower, tube starts: every end
    // is inside what it meets, so one buried in it ends flat (ADR 0238, 0341).
    let mut rings = Vec::with_capacity(8);
    head(&mut rings, &nodes[child], direction, profile, style, length);
    let tail = if buried(tree, parent, body_mm, profile, style) {
        push(&mut rings, length, body_mm);
        to
    } else {
        round_off(&mut rings, length, body_mm);
        to + direction * body_mm
    };

    Tube {
        top: from,
        direction,
        rings,
        sides: profile.facets as usize,
        apex: Some(apex_of(&nodes[child], direction, profile, style, length)),
        tail: Some(tail),
        floor_z: None,
    }
}

/// The head of the tip `node` run whole towards `plate`, where it meets the plate, and cut off
/// level there: what a part lower than a pad stands on (ADR 0427, 0491).
fn into_plate(node: &TreeNode, plate: Vec3, profile: &SupportProfile, style: Style) -> Tube {
    let offset = plate - node.position;
    let length = offset.length();
    if length < RING_EPSILON_MM {
        return empty_tube(node.position);
    }
    let direction = offset / length;
    let whole_mm = length.max(profile.top.length_mm);
    let mut rings = Vec::with_capacity(8);
    head(&mut rings, node, direction, profile, style, whole_mm);
    // Run on by the widest ring's rise, so whatever ring the cut lands on is all under the plate.
    let widest_mm = rings
        .iter()
        .map(|ring| ring.radius_mm)
        .fold(0.0, Scalar::max);
    let end_mm = length + under_level_mm(direction, widest_mm);
    let cut_mm = radius_at(&rings, end_mm);
    rings.retain(|ring| ring.along_mm < end_mm - RING_EPSILON_MM);
    push(&mut rings, end_mm, cut_mm);
    Tube {
        top: node.position,
        direction,
        rings,
        sides: profile.facets as usize,
        apex: Some(apex_of(node, direction, profile, style, whole_mm)),
        tail: None,
        floor_z: Some(plate.z),
    }
}

/// Whether a strut of radius `body_mm` ending at node `joint` ends inside the tube leaving it:
/// that tube starts in a dome no narrower and runs on twice the strut's width (ADR 0341).
fn buried(
    tree: &SupportTree,
    joint: usize,
    body_mm: Scalar,
    profile: &SupportProfile,
    style: Style,
) -> bool {
    let nodes = tree.nodes();
    let node = &nodes[joint];
    let below = match node.parent {
        Some(parent) => node.position.distance(nodes[parent].position),
        None => node.position.distance(trunk_bottom(tree, profile)),
    };
    style.body_radius_mm(node.radius_mm, profile) >= body_mm && below >= 4.0 * body_mm
}

/// The tube under the root: a cone from the joint's own width out to the base its height
/// and load ask for, run on down through whatever foot there is so the two overlap.
fn trunk(tree: &SupportTree, profile: &SupportProfile, style: Style) -> Tube {
    let root = tree.root();
    let landing = tree.landing();
    let top = root.position;
    let base_mm = trunk_base_mm(tree, profile, style);

    // Aimed at the foot rather than straight down: a foot dragged out from under its tip
    // leans the trunk: a foot can be put by hand, and then it is not under its tip.
    let offset = trunk_bottom(tree, profile) - top;
    let length = offset.length();
    let direction = if length < RING_EPSILON_MM {
        -Vec3::Z
    } else {
        offset / length
    };

    let mut rings = Vec::with_capacity(8);
    if landing.in_plate {
        return if root.is_leaf() {
            into_plate(root, trunk_bottom(tree, profile), profile, style)
        } else {
            empty_tube(top)
        };
    }
    head(&mut rings, root, direction, profile, style, length);
    let floor_z = floor_z(landing, profile);
    let end = TrunkEnd {
        length,
        base_mm,
        level_mm: floor_z.map_or(length, |floor_z| along_to_level_mm(top, direction, floor_z)),
        direction,
    };
    let tail_mm = end.close(&mut rings, landing, profile, style);
    Tube {
        top,
        direction,
        rings,
        sides: profile.facets as usize,
        apex: Some(apex_of(root, direction, profile, style, length)),
        tail: tail_mm.map(|along| top + direction * along),
        floor_z,
    }
}

/// The level a trunk on the plate is cut on, mm: into its foot or raft far enough to overlap
/// it and no further, since one run to the plate shows through the pad's bottom.
fn floor_z(landing: Landing, profile: &SupportProfile) -> Option<Scalar> {
    (!landing.on_model)
        .then(|| landing.pillar_bottom_z(profile) - profile.footing_height_mm() * FOOT_BITE)
}

/// Where a trunk ends, millimetres along it: its length, its base's radius, where its axis
/// meets the level it is cut on, and which way it runs.
struct TrunkEnd {
    length: Scalar,
    base_mm: Scalar,
    level_mm: Scalar,
    direction: Vec3,
}

impl TrunkEnd {
    /// Ends the trunk's rings, and answers how far along its tail pole is, where it has one.
    fn close(
        &self,
        rings: &mut Vec<Ring>,
        landing: Landing,
        profile: &SupportProfile,
        style: Style,
    ) -> Option<Scalar> {
        let on_part = landing.on_model && !landing.on_support;
        if on_part && !style.small {
            let pointed = foot_tip(rings, self.length, self.base_mm, profile);
            let pole_mm = if pointed {
                0.0
            } else {
                profile.contact_radius_mm()
            };
            return Some(self.length + pole_mm);
        }
        if on_part {
            // A half ball of its own width sunk by the lower depth, as its upper end is (ADR 0340).
            let centre_mm = self.length + profile.small_pillar.lower_depth_mm;
            push(rings, centre_mm, self.base_mm);
            round_off(rings, centre_mm, self.base_mm);
            return Some(centre_mm + self.base_mm);
        }
        push(rings, self.length, self.base_mm);
        // A trunk run into another support ends plain, inside the trunk it joins.
        let end_mm = if landing.on_support {
            self.length
        } else {
            self.level_end_mm()
        };
        push(rings, end_mm, self.base_mm);
        None
    }

    /// How far along a trunk on a foot ends: where all of its last ring is under the level it
    /// is cut on, so a leaning one meets it all round (ADR 0491).
    fn level_end_mm(&self) -> Scalar {
        self.level_mm + under_level_mm(self.direction, self.base_mm)
    }
}

/// Radius of `tree`'s trunk at height `z_mm` as it is meshed, millimetres: its joint's
/// width at the root, its base's at the bottom, and straight between.
pub(crate) fn trunk_radius_at_mm(
    tree: &SupportTree,
    profile: &SupportProfile,
    z_mm: Scalar,
) -> Scalar {
    let style = Style::of(tree, profile);
    let (top, bottom) = (tree.root().position.z, trunk_bottom(tree, profile).z);
    let upper = style.body_radius_mm(tree.root().radius_mm, profile);
    let lower = trunk_base_mm(tree, profile, style);
    let along = ((top - z_mm) / (top - bottom).max(RING_EPSILON_MM)).clamp(0.0, 1.0);
    upper + (lower - upper) * along
}

/// Where the axis of `tree`'s trunk is at height `z_mm`: under the root for a trunk that
/// stands straight, and along the lean of one whose foot or root a hand has carried.
pub(crate) fn trunk_axis_at(tree: &SupportTree, profile: &SupportProfile, z_mm: Scalar) -> Vec3 {
    let (top, bottom) = (tree.root().position, trunk_bottom(tree, profile));
    let along = ((top.z - z_mm) / (top.z - bottom.z).max(RING_EPSILON_MM)).clamp(0.0, 1.0);
    top.lerp(bottom, along)
}

#[cfg(test)]
mod tests;
