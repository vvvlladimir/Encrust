use std::ops::RangeInclusive;

use core_geometry::{Ray, Scalar, Vec3};
use printer_profiles::SupportProfile;

use crate::group::Profiles;
use crate::mesher::{drawn_radii_mm, head_neck, is_small};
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

/// What the pointer aims at for a part: a capsule `from`..`to` of radius `radius_mm`, a ball
/// where the two ends meet, and the radius it is drawn with at each of them, mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aim {
    pub radius_mm: Scalar,
    pub drawn_mm: (Scalar, Scalar),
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

/// Which part of which support `ray` takes: the support whose drawn width it enters first, else
/// passes nearest on screen within `slack`, then its part, joints as wider balls that win ties.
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
    let anywhere = 0.0..=Scalar::INFINITY;
    grab_along_where(trees, ray, profiles, (slack, anywhere), |_, aim| Some(aim))
}

/// [`grab_along`] among the parts as `keep` aims at them, met within `seen` along the ray: what
/// is left out or out of sight is neither taken nor in the way of one behind it.
pub fn grab_along_where(
    trees: &[SupportTree],
    ray: &Ray,
    profiles: Profiles,
    (slack, seen): (Slack, RangeInclusive<Scalar>),
    keep: impl Fn(Grab, Aim) -> Option<Aim>,
) -> Option<(Grab, Scalar)> {
    let of_tree = |(tree, support): (usize, &SupportTree)| {
        let profile = profiles.of(support.group());
        let met: Vec<Met> = parts_of(support, profile)
            .filter_map(|(part, aim)| {
                let what = Grab { tree, part };
                let on_pad = part == Part::Foot && !support.landing().on_model;
                let pad_mm = on_pad.then(|| profile.footing_height_mm());
                Met::of(what, keep(what, aim)?, pad_mm, ray, slack)
            })
            .filter(|met| seen.contains(&met.along_mm) || seen.contains(&met.enters_mm))
            .collect();
        // The support is told by what is drawn of it, its part then by the wider aim.
        let drawn = met
            .iter()
            .map(|met| (met.off_drawn, met.enters_mm))
            .min_by(|a, b| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)))?;
        let part = met.into_iter().min_by(|a, b| {
            a.off_aim
                .total_cmp(&b.off_aim)
                .then_with(|| a.along_mm.total_cmp(&b.along_mm))
                .then_with(|| rank(a.what.part).cmp(&rank(b.what.part)))
        })?;
        Some((drawn, part))
    };
    trees
        .iter()
        .enumerate()
        .filter_map(of_tree)
        .min_by(|(a, _), (b, _)| a.0.total_cmp(&b.0).then_with(|| a.1.total_cmp(&b.1)))
        .map(|(_, met)| (met.what, met.along_mm))
}

/// How a ray passes one part. Misses are in shares of the slack there, so compared as the screen
/// shows them: a far part's millimetre is fewer points.
struct Met {
    what: Grab,
    along_mm: Scalar,
    /// Where along the ray what is drawn of the part begins, mm.
    enters_mm: Scalar,
    off_aim: Scalar,
    off_drawn: Scalar,
}

impl Met {
    /// How `ray` passes `aim`, a foot's pad `pad_mm` high when there is one; `None` past the slack.
    fn of(what: Grab, aim: Aim, pad_mm: Option<Scalar>, ray: &Ray, slack: Slack) -> Option<Self> {
        let (along_mm, distance, share) = closest_approach(ray, aim.from, aim.to);
        let reach = slack.at(along_mm);
        let share_of = |off_mm: Scalar| if reach > 0.0 { off_mm / reach } else { off_mm };
        let miss = (distance - aim.radius_mm).max(0.0);
        let drawn_mm = aim.drawn_mm.0 + (aim.drawn_mm.1 - aim.drawn_mm.0) * share;
        let (off_mm, enters_mm) = if let Some(pad_mm) = pad_mm {
            off_disc(ray, aim.from + Vec3::Z * pad_mm, drawn_mm).unwrap_or((distance, along_mm))
        } else {
            let half_chord = (drawn_mm * drawn_mm - distance * distance).max(0.0).sqrt();
            let across = ray.direction.cross((aim.to - aim.from).normalize_or_zero());
            let slant = if aim.from == aim.to {
                1.0
            } else {
                across.length().max(LEAST_SLANT)
            };
            (
                (distance - drawn_mm).max(0.0),
                along_mm - half_chord / slant,
            )
        };
        (miss <= reach || off_mm <= reach).then(|| Self {
            what,
            along_mm,
            enters_mm,
            off_aim: share_of(miss),
            off_drawn: share_of(off_mm),
        })
    }
}

/// The least sine of the angle between a ray and a stick its way in is reckoned at: along the
/// stick itself it would begin endlessly far off.
const LEAST_SLANT: Scalar = 0.2;

/// How far outside the level disc `radius_mm` wide about `centre` `ray` crosses its level, and
/// where along the ray, mm; `None` for a ray that never does.
fn off_disc(ray: &Ray, centre: Vec3, radius_mm: Scalar) -> Option<(Scalar, Scalar)> {
    if ray.direction.z.abs() < PARALLEL_EPSILON {
        return None;
    }
    let along_mm = (centre.z - ray.origin.z) / ray.direction.z;
    let off_mm = (ray.at(along_mm) - centre).length() - radius_mm;
    (along_mm >= 0.0).then_some((off_mm.max(0.0), along_mm))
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

/// [`in_tips`] with the supports drawn as their contacts: a tip, or either end of a small
/// pillar.
pub fn in_contacts(tree: &SupportTree, profiles: Profiles, part: Part, aim: Aim) -> Option<Aim> {
    let is_end = part == Part::Foot && is_small(tree, profiles.of(tree.group()));
    (is_end || tip_of(tree, part).is_some()).then_some(aim)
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
fn parts_of(
    tree: &SupportTree,
    profile: &SupportProfile,
) -> impl Iterator<Item = (Part, Aim)> + use<> {
    let (widths, trunk_mm) = drawn_radii_mm(tree, profile);
    let nodes = tree.nodes();
    // A head narrows to its contact; a small pillar is one width throughout.
    let narrows = !is_small(tree, profile);
    let top_mm = |node: usize| {
        if narrows && nodes[node].is_leaf() {
            profile.contact_radius_mm().min(widths[node])
        } else {
            widths[node]
        }
    };

    let mut parts = Vec::with_capacity(2 * nodes.len() + 2);
    parts.extend((nodes.iter().enumerate()).map(|(index, node)| {
        let aim = ball(widths[index] * JOINT_REACH, top_mm(index), node.position);
        (Part::Node(index), aim)
    }));
    parts.extend(tree.struts().map(|(child, parent)| {
        let wide = (top_mm(child), widths[child]);
        let aim = stick(wide, nodes[child].position, nodes[parent].position);
        (Part::Strut(child), aim)
    }));
    let (top, bottom) = trunk_of(tree, profile);
    let wide = (top_mm(tree.root_index()), trunk_mm.1);
    parts.push((Part::Trunk, stick(wide, top, bottom)));
    parts.push((Part::Foot, foot_of(tree, profile, trunk_mm.1)));
    parts.into_iter()
}

fn ball(radius_mm: Scalar, drawn_mm: Scalar, at: Vec3) -> Aim {
    Aim {
        radius_mm,
        drawn_mm: (drawn_mm, drawn_mm),
        from: at,
        to: at,
    }
}

fn stick(drawn_mm: (Scalar, Scalar), from: Vec3, to: Vec3) -> Aim {
    Aim {
        radius_mm: drawn_mm.0.max(drawn_mm.1),
        drawn_mm,
        from,
        to,
    }
}

/// The foot of `tree` under a trunk of `trunk_mm`: its pad on the plate, the trunk's end on the
/// model.
fn foot_of(tree: &SupportTree, profile: &SupportProfile, trunk_mm: Scalar) -> Aim {
    let landing = tree.landing();
    if landing.on_model {
        return ball(trunk_mm * JOINT_REACH, trunk_mm, landing.base);
    }
    let pad_mm = profile.base_radius_mm().max(trunk_mm);
    ball(pad_mm, pad_mm, landing.base)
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
/// they are there, mm, and the share of the segment that is down it; ray forward only.
fn closest_approach(ray: &Ray, from: Vec3, to: Vec3) -> (Scalar, Scalar, Scalar) {
    let segment = to - from;
    let offset = ray.origin - from;
    let segment_length_sq = segment.length_squared();
    let along_segment_offset = segment.dot(offset);
    let along_ray_offset = ray.direction.dot(offset);

    if segment_length_sq < PARALLEL_EPSILON {
        let along_ray = (-along_ray_offset).max(0.0);
        return (along_ray, (ray.at(along_ray) - from).length(), 0.0);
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
    (along_ray, distance, on_segment)
}

#[cfg(test)]
mod tests;
