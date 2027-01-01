use super::foot::trunk_bottom;
use super::head::ground_normal;
use super::tube::{RING_EPSILON_MM, Ring, Tube, along_to_level_mm};
use super::{Style, drawn, strut, trunk};
use crate::clear::{Beam, clear};
use crate::column::{SURFACE_EPSILON_MM, face_normal, seat_mm};
use crate::group::Profiles;
use crate::placed::Placed;
use crate::tree::SupportTree;
use core_geometry::{Ray, Scalar, Vec3};
use printer_profiles::SupportProfile;

/// One straight run of a support as it is drawn, with the outward normal of the face each
/// end is built to meet: the tip at its top, the part it stands on at its bottom.
pub(crate) struct Body {
    /// The group whose mesh it is drawn in.
    pub group: u16,
    /// The node of the drawn tree it hangs from.
    pub node: usize,
    pub tube: Tube,
    pub meets_top: Option<Vec3>,
    /// How far that face rises under the rim of the tip towards the tube, mm (ADR 0426).
    pub seat_mm: Scalar,
    /// The point whose tip the tube carries from its contact, for a tube that starts at one.
    pub point: Option<usize>,
    /// The face's normal and how far down the axis it is met, millimetres: the tube
    /// itself runs on past it by its bite.
    pub meets_bottom: Option<(Vec3, Scalar)>,
}

impl Body {
    /// How far down its axis the body runs in the open, mm, `last` its lowest ring: to the face it
    /// stands on or the level its end is folded onto, under which all is in the pad (ADR 0491).
    pub(super) fn end_mm(&self, last: Ring) -> Scalar {
        let tube = &self.tube;
        let drawn_mm = tube.floor_z.map_or(last.along_mm, |floor_z| {
            along_to_level_mm(tube.top, tube.direction, floor_z).min(last.along_mm)
        });
        self.meets_bottom
            .map_or(drawn_mm, |(_, face_mm)| face_mm.min(drawn_mm))
    }

    /// The body from `from_mm` to `to_mm` down its axis, a beam between each two rings.
    pub(super) fn stretches(
        &self,
        from_mm: Scalar,
        to_mm: Scalar,
    ) -> impl Iterator<Item = Beam> + '_ {
        let rings = &self.tube.rings;
        let at = |along: Scalar| self.tube.top + self.tube.direction * along;
        let between = (rings.iter().map(|ring| ring.along_mm))
            .filter(move |along| *along > from_mm && *along < to_mm);
        let ends = between.clone().chain([to_mm]);
        std::iter::once(from_mm)
            .chain(between)
            .zip(ends)
            .filter(|(from, to)| to - from >= RING_EPSILON_MM)
            .map(move |(from, to)| Beam {
                from: at(from),
                to: at(to),
                from_radius_mm: radius_at(rings, from),
                to_radius_mm: radius_at(rings, to),
            })
    }
}

/// Every strut of `tree` and the trunk under it, as the mesher draws them and as
/// [`sound`] tests them; the foot is the pad's, tested where it is placed.
pub(crate) fn bodies(tree: &SupportTree, profiles: Profiles, placed: &Placed) -> Vec<Body> {
    let profile = profiles.of(tree.group());
    let tree = &*drawn(tree, profile);
    let style = Style::of(tree, profile);
    let nodes = tree.nodes();
    let drawn_in = tree.node_groups(profiles);
    let mut bodies: Vec<Body> = tree
        .struts()
        .map(|(child, parent)| {
            let leaf = nodes[child].is_leaf();
            let (style, own) = if leaf {
                let into = nodes[child].position - nodes[parent].position;
                let style = style.at_tip(placed, nodes[child].position, into);
                (style, profiles.of(tree.head_group(child)))
            } else {
                (style, profile)
            };
            let tube = strut(tree, child, parent, own, style);
            Body {
                group: drawn_in[child],
                node: child,
                meets_top: leaf.then(|| style.face.unwrap_or(tube.direction)),
                seat_mm: style
                    .face
                    .filter(|_| leaf)
                    .map_or(0.0, |face| seat(placed, &tube, face)),
                point: nodes[child].point.filter(|_| leaf),
                meets_bottom: None,
                tube,
            }
        })
        .collect();
    bodies.push(trunk_body(tree, profile, style, placed));
    bodies
}

/// The trunk of `tree` as a body. A tree of one node has its tip on the trunk itself.
fn trunk_body(tree: &SupportTree, profile: &SupportProfile, style: Style, placed: &Placed) -> Body {
    let (root, landing) = (tree.root(), tree.landing());
    let style = Style {
        ground: ground_normal(placed, landing),
        ..style
    };
    let style = if root.is_leaf() {
        style.at_tip(
            placed,
            root.position,
            root.position - trunk_bottom(tree, profile),
        )
    } else {
        style
    };
    let tube = trunk(tree, profile, style);
    Body {
        group: tree.group(),
        node: tree.root_index(),
        meets_top: root.is_leaf().then(|| style.face.unwrap_or(tube.direction)),
        seat_mm: style
            .face
            .filter(|_| root.is_leaf())
            .map_or(0.0, |face| seat(placed, &tube, face)),
        point: root.point.filter(|_| root.is_leaf()),
        meets_bottom: (landing.on_model && !landing.on_support).then(|| {
            let ground = style.ground.unwrap_or(-tube.direction);
            (ground, (landing.base - tube.top).dot(tube.direction))
        }),
        tube,
    }
}

/// How far the face with outward normal `face` rises under the rim of the tip `tube` starts with.
fn seat(placed: &Placed, tube: &Tube, face: Vec3) -> Scalar {
    seat_mm(placed, tube.top, face, radius_at(&tube.rings, 0.0)).unwrap_or(0.0)
}

impl Style {
    /// This style at a tip touching the model at `contact`, coming in along `into`: held
    /// to half the wall behind it, and laid on the face it holds.
    fn at_tip(self, placed: &Placed, contact: Vec3, into: Vec3) -> Self {
        Self {
            bite_limit_mm: wall_mm(placed, contact, into) * WALL_BITTEN,
            face: face_normal(placed, contact),
            ..self
        }
    }
}

/// How far a body may graze the model and still be sound, millimetres: a layer of the
/// finest printer, under which a facet of the model and a facet of the body only touch.
pub(super) const GRAZE_MM: Scalar = 0.05;

/// The least air a small pillar, a support moved by hand and a head short of its clearance keep
/// from the model, mm: cured resin spreads less than this, so none grows onto the wall beside it.
pub(crate) const LEAST_AIR_MM: Scalar = 0.2;

/// Whether every body of `tree`, as it is drawn, keeps out of the model past the ends
/// built to meet it: the one test a finished support is held to. See ADR 0337.
pub(crate) fn sound(tree: &SupportTree, profiles: Profiles, placed: &Placed) -> bool {
    bodies(tree, profiles, placed)
        .iter()
        .all(|body| body_clear(placed, body, -GRAZE_MM))
}

/// Whether every body of `tree` also keeps [`LEAST_AIR_MM`] past the ends built to meet the model.
pub(crate) fn airy(tree: &SupportTree, profiles: Profiles, placed: &Placed) -> bool {
    bodies(tree, profiles, placed)
        .iter()
        .all(|body| body_clear(placed, body, LEAST_AIR_MM))
}

/// What of a tree fails [`sound`].
#[derive(Debug, PartialEq)]
pub(crate) enum Fault {
    /// Only the tubes of these points, from their contacts to where they join.
    Heads(Vec<usize>),
    /// A strut between joints, or the trunk.
    Trunk,
}

/// What of `tree` fails [`sound`], or `None` when nothing does.
pub(crate) fn faults(tree: &SupportTree, profiles: Profiles, placed: &Placed) -> Option<Fault> {
    let mut heads = Vec::new();
    for body in bodies(tree, profiles, placed) {
        if body_clear(placed, &body, -GRAZE_MM) {
            continue;
        }
        match body.point {
            Some(point) => heads.push(point),
            None => return Some(Fault::Trunk),
        }
    }
    (!heads.is_empty()).then_some(Fault::Heads(heads))
}

/// Whether `body`, widened by `air_mm`, meets the model only where an end of it is built to.
fn body_clear(placed: &Placed, body: &Body, air_mm: Scalar) -> bool {
    let rings = &body.tube.rings;
    let (Some(first), Some(last)) = (rings.first(), rings.last()) else {
        return true;
    };
    let start = first.along_mm.max(0.0);
    let end = body.end_mm(*last);
    let from_mm = match body.meets_top {
        Some(face) => match leaves(
            rings,
            body.tube.direction,
            face,
            (start, end),
            (air_mm, body.seat_mm),
        ) {
            Some(along) => along,
            None => return false,
        },
        None => start,
    };
    let to_mm = match body.meets_bottom {
        Some((face, _)) => match leaves(
            rings,
            -body.tube.direction,
            face,
            (end, start),
            (air_mm, 0.0),
        ) {
            Some(along) => along,
            None => return false,
        },
        None => end,
    };
    body.stretches(from_mm, to_mm).all(|stretch| {
        let beam = Beam {
            from_radius_mm: (stretch.from_radius_mm + air_mm).max(0.0),
            to_radius_mm: (stretch.to_radius_mm + air_mm).max(0.0),
            ..stretch
        };
        clear(placed, &beam)
    })
}

/// How far along the axis, `from_mm` towards `to_mm`, a body leaving the face with outward normal
/// `face` towards `away`, widened by `air_mm`, stands a graze off its plane raised by `seat_mm`.
pub(super) fn leaves(
    rings: &[Ring],
    away: Vec3,
    face: Vec3,
    (from_mm, to_mm): (Scalar, Scalar),
    (air_mm, seat_mm): (Scalar, Scalar),
) -> Option<Scalar> {
    let off = away.dot(face);
    if off <= 0.0 {
        return None;
    }
    let slant = (1.0 - off * off).max(0.0).sqrt();
    let span = (to_mm - from_mm).abs();
    let toward = (to_mm - from_mm).signum();
    let mut gone = 0.0;
    while gone <= span {
        let along = toward.mul_add(gone, from_mm);
        let radius_mm = (radius_at(rings, along) + air_mm).max(0.0);
        if gone * off >= radius_mm.mul_add(slant, GRAZE_MM + seat_mm) {
            return Some(along);
        }
        gone += LEAVING_STEP_MM;
    }
    None
}

/// How finely [`leaves`] walks down a body for where it stands off its face, millimetres.
pub(super) const LEAVING_STEP_MM: Scalar = 0.02;

/// The radius of the tube `rings` draw at `along_mm`, straight between rings.
pub(super) fn radius_at(rings: &[Ring], along_mm: Scalar) -> Scalar {
    let below = rings.iter().rposition(|ring| ring.along_mm <= along_mm);
    match below {
        None => rings.first().map_or(0.0, |ring| ring.radius_mm),
        Some(index) => match rings.get(index + 1) {
            None => rings[index].radius_mm,
            Some(next) => {
                let ring = rings[index];
                let span = next.along_mm - ring.along_mm;
                if span < RING_EPSILON_MM {
                    ring.radius_mm.max(next.radius_mm)
                } else {
                    let share = (along_mm - ring.along_mm) / span;
                    ring.radius_mm + (next.radius_mm - ring.radius_mm) * share
                }
            }
        },
    }
}

/// How much of the wall behind a contact a tip may bite into: half, so that what is left
/// over it still holds and nothing of the tip shows on the far side.
pub(super) const WALL_BITTEN: Scalar = 0.5;

/// How thick the model is behind `contact`, going `into` it, mm: to where a ray leaves it, or
/// unbounded; a contact a hair off the face is measured from the face it meets first.
pub(super) fn wall_mm(placed: &Placed, contact: Vec3, into: Vec3) -> Scalar {
    let Some(direction) = into.try_normalize() else {
        return Scalar::INFINITY;
    };
    let mut from = contact + direction * SURFACE_EPSILON_MM;
    let mut entered_mm = SURFACE_EPSILON_MM;
    for _ in 0..2 {
        let ray = Ray::new(from, direction);
        let Some(hit) = placed.raycast(&ray) else {
            return Scalar::INFINITY;
        };
        if hit.normal.dot(direction) > 0.0 {
            return entered_mm + hit.distance;
        }
        from = hit.point + direction * SURFACE_EPSILON_MM;
        entered_mm = SURFACE_EPSILON_MM;
    }
    Scalar::INFINITY
}
