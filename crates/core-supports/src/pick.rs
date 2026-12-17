use core_geometry::{Ray, Scalar, Vec3};
use printer_profiles::SupportProfile;

use crate::group::Profiles;
use crate::mesher::{head_neck, is_small};
use crate::{SupportTree, TreeNode};

/// Below this the ray runs parallel to the strut's axis and the two have no single
/// closest pair; the ray's own origin is then as good a place to measure from as any.
const PARALLEL_EPSILON: Scalar = 1e-9;

/// How much wider than the pillar a joint is aimed at. A ball the size of the stick it
/// sits on could never be hit first, and a joint is what the cursor is usually after.
const JOINT_REACH: Scalar = 1.6;

/// Which piece of a support a ray met: a node (joint or tip), the sticks between them (strut,
/// trunk), or the foot where the trunk stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Part {
    /// A joint or a tip, by its place in the tree's nodes.
    Node(usize),
    /// The stick hanging under a node, named by that node.
    Strut(usize),
    /// The stick under the root, down to the foot.
    Trunk,
    /// Where the trunk stands.
    Foot,
}

/// What the pointer aims at for a part: a capsule `from`..`to` `radius_mm` wide, a ball
/// where the two ends meet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub radius_mm: Scalar,
    pub from: Vec3,
    pub to: Vec3,
}

/// What a ray met, and on which of the trees it was given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Grab {
    pub tree: usize,
    pub part: Part,
}

/// How far a ray may pass a part and still take it: `mm` at the ray's origin, widening by
/// `per_mm` for each millimetre along it, so a reach of a few points of screen holds at any depth.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Slack {
    pub mm: Scalar,
    pub per_mm: Scalar,
}

impl Slack {
    /// The reach `along_mm` down the ray, mm.
    pub fn at(self, along_mm: Scalar) -> Scalar {
        (self.mm + self.per_mm * along_mm).max(0.0)
    }
}

/// Which part of which support `ray` passes through, nearest first, else the nearest on screen
/// within `slack`. Sticks are capsules, joints wider balls that win ties; slack never beats a hit.
pub fn grab(trees: &[SupportTree], ray: &Ray, profiles: Profiles, slack: Slack) -> Option<Grab> {
    grab_along(trees, ray, profiles, slack).map(|(what, _)| what)
}

/// What [`grab`] answers, with how far along `ray` the part was met, millimetres: what
/// a caller compares with whatever else the ray runs into on its way there.
pub fn grab_along(
    trees: &[SupportTree],
    ray: &Ray,
    profiles: Profiles,
    slack: Slack,
) -> Option<(Grab, Scalar)> {
    grab_along_where(trees, ray, profiles, slack, |_, aim| Some(aim))
}

/// [`grab_along`] among the parts as `keep` aims at them, none for one the view leaves
/// out: it is neither taken nor in the way of one behind it.
pub fn grab_along_where(
    trees: &[SupportTree],
    ray: &Ray,
    profiles: Profiles,
    slack: Slack,
    keep: impl Fn(Grab, Aim) -> Option<Aim>,
) -> Option<(Grab, Scalar)> {
    let near = |what: Grab, aim: Aim| {
        let (along_ray, distance) = closest_approach(ray, aim.from, aim.to);
        let miss = (distance - aim.radius_mm).max(0.0);
        let reach = slack.at(along_ray);
        // Misses compared as the screen sees them: a far part's millimetre is fewer points.
        let on_screen = if reach > 0.0 { miss / reach } else { miss };
        (miss <= reach).then_some((what, on_screen, along_ray, rank(what.part)))
    };
    trees
        .iter()
        .enumerate()
        .flat_map(|(tree, support)| {
            let profile = profiles.of(support.group());
            parts_of(support, profile).map(move |(part, aim)| (Grab { tree, part }, aim))
        })
        .filter_map(|(what, aim)| near(what, keep(what, aim)?))
        .min_by(|a, b| {
            a.1.total_cmp(&b.1)
                .then_with(|| a.2.total_cmp(&b.2))
                .then_with(|| a.3.cmp(&b.3))
        })
        .map(|(what, _, along_ray, _)| (what, along_ray))
}

/// The axis `part` of `tree` is aimed along, plate mm: a joint, a tip or the foot is one point.
pub fn axis_of(tree: &SupportTree, profile: &SupportProfile, part: Part) -> Option<(Vec3, Vec3)> {
    parts_of(tree, profile)
        .find(|(each, _)| *each == part)
        .map(|(_, aim)| (aim.from, aim.to))
}

/// The index of the `SupportPoint` `part` of `tree` belongs to; a shared trunk's is none.
pub fn point_of(tree: &SupportTree, part: Part) -> Option<usize> {
    match part {
        Part::Node(node) | Part::Strut(node) => tree
            .nodes()
            .get(node)
            .and_then(|node| node.point)
            .or_else(|| lone_point(tree)),
        Part::Trunk | Part::Foot => lone_point(tree),
    }
}

/// `aim` cut to what is drawn of `part` with the supports drawn as their tips: a tip's head,
/// or any of a small pillar, whose whole is its two tips (ADR 0503).
pub fn in_tips(tree: &SupportTree, profiles: Profiles, part: Part, aim: Aim) -> Option<Aim> {
    if is_small(tree, profiles.of(tree.group())) || tip_of(tree, part).is_some() {
        return Some(aim);
    }
    let leaf = stick_under_tip(tree, part)?;
    let neck = head_neck(tree, profiles, leaf)?;
    Some(Aim { to: neck, ..aim })
}

/// [`in_tips`] with the supports drawn as their contacts: a tip, or a small pillar's two ends
/// alike.
pub fn in_contacts(tree: &SupportTree, profiles: Profiles, part: Part, aim: Aim) -> Option<Aim> {
    let profile = profiles.of(tree.group());
    match part {
        Part::Foot if is_small(tree, profile) => Some(Aim {
            radius_mm: profile.pillar_radius_mm() * JOINT_REACH,
            ..aim
        }),
        _ => tip_of(tree, part).map(|_| aim),
    }
}

/// The group `part` of `tree` is drawn and hidden with: a tip and the stick under it its
/// head's, the rest the tree's.
pub fn group_of(tree: &SupportTree, part: Part) -> u16 {
    tip_of(tree, part)
        .or_else(|| stick_under_tip(tree, part))
        .map_or(tree.group(), |leaf| tree.head_group(leaf))
}

/// The tip `part` is, if it is one.
fn tip_of(tree: &SupportTree, part: Part) -> Option<usize> {
    match part {
        Part::Node(node) if is_leaf(tree, node) => Some(node),
        _ => None,
    }
}

/// The tip whose head runs along `part`: the strut under it, or the trunk under a lone tip.
fn stick_under_tip(tree: &SupportTree, part: Part) -> Option<usize> {
    let node = match part {
        Part::Strut(node) => node,
        Part::Trunk => tree.root_index(),
        Part::Node(_) | Part::Foot => return None,
    };
    is_leaf(tree, node).then_some(node)
}

fn is_leaf(tree: &SupportTree, node: usize) -> bool {
    tree.nodes().get(node).is_some_and(TreeNode::is_leaf)
}

/// The one support a tree carries, or `None` when it carries several and no single part
/// of its trunk belongs to any of them.
fn lone_point(tree: &SupportTree) -> Option<usize> {
    (tree.tip_count() == 1)
        .then(|| tree.points().next())
        .flatten()
}

/// Which of two parts at the same distance is the one that was meant: the smaller target.
fn rank(part: Part) -> u8 {
    match part {
        Part::Node(_) | Part::Foot => 0,
        Part::Strut(_) | Part::Trunk => 1,
    }
}

/// Every part of `tree` as the pointer aims at it. A joint is a ball, so its segment has no
/// length.
fn parts_of<'a>(
    tree: &'a SupportTree,
    profile: &'a SupportProfile,
) -> impl Iterator<Item = (Part, Aim)> + 'a {
    let radius_mm = profile.pillar_radius_mm();
    let aim = move |radius_mm: Scalar, from: Vec3, to: Vec3| Aim {
        radius_mm,
        from,
        to,
    };
    let nodes = tree.nodes().iter().enumerate().map(move |(index, node)| {
        let at = node.position;
        (Part::Node(index), aim(radius_mm * JOINT_REACH, at, at))
    });
    let struts = tree.struts().map(move |(child, parent)| {
        let nodes = tree.nodes();
        let stick = aim(radius_mm, nodes[child].position, nodes[parent].position);
        (Part::Strut(child), stick)
    });

    let (top, bottom) = trunk_of(tree, profile);
    let trunk = std::iter::once((Part::Trunk, aim(radius_mm, top, bottom)));
    let base = tree.landing().base;
    let foot_mm = profile.base_radius_mm().max(radius_mm * JOINT_REACH);
    let foot = std::iter::once((Part::Foot, aim(foot_mm, base, base)));

    nodes.chain(struts).chain(trunk).chain(foot)
}

/// The trunk of `tree`: from the node everything hangs off down to the top of its foot.
fn trunk_of(tree: &SupportTree, profile: &SupportProfile) -> (Vec3, Vec3) {
    let root = tree.root().position;
    let landing = tree.landing();
    (
        root,
        Vec3::new(
            landing.base.x,
            landing.base.y,
            landing.pillar_bottom_z(profile),
        ),
    )
}

/// Distance along `ray` of its closest approach to the segment `from`..`to` and how far apart
/// they are there, mm; the clamped closest-points solve, ray forward only.
fn closest_approach(ray: &Ray, from: Vec3, to: Vec3) -> (Scalar, Scalar) {
    let segment = to - from;
    let offset = ray.origin - from;
    let segment_length_sq = segment.length_squared();
    let along_segment_offset = segment.dot(offset);
    let along_ray_offset = ray.direction.dot(offset);

    if segment_length_sq < PARALLEL_EPSILON {
        let along_ray = (-along_ray_offset).max(0.0);
        return (along_ray, (ray.at(along_ray) - from).length());
    }

    let projection = ray.direction.dot(segment);
    let denominator = segment_length_sq - projection * projection;

    let mut along_ray = if denominator > PARALLEL_EPSILON {
        (projection * along_segment_offset - along_ray_offset * segment_length_sq) / denominator
    } else {
        0.0
    };
    along_ray = along_ray.max(0.0);

    let on_segment =
        ((projection * along_ray + along_segment_offset) / segment_length_sq).clamp(0.0, 1.0);
    along_ray = (on_segment * projection - along_ray_offset).max(0.0);

    let distance = (ray.at(along_ray) - (from + segment * on_segment)).length();
    (along_ray, distance)
}

#[cfg(test)]
mod tests;
