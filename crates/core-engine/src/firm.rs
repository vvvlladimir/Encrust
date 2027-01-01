//! Automatic placement checked on the trees it grows into, each support the spring its tree
//! makes, and mended where a part sways, a trunk buckles or a tip tears (ADR 0469).

use core_analysis::{Footing, GREEN_MODULUS_MPA, Load, Spring, Tip};
use core_geometry::{Buckets, FastSet, Scalar, Transform, Vec3};
use core_supports::{
    Give, Need, Placed, Profiles, SupportPoint, SupportTree, columns, gives, grow,
};

use crate::error::EngineError;
use crate::stand::SupportPlan;
use crate::strengthen::{
    AROUND, MOST_ROUNDS, NEIGHBOUR_SPACINGS, TAKEN_SHARE, Underside, WANTED_MARGIN, beside_edge,
    carried, heavier, neighbour, seat_over, table_radius,
};

/// How far under a swaying layer a contact is looked for, in the placement's spacing.
const SWAY_REACH_SPACINGS: Scalar = 1.0;
/// How long a trunk buckles over, in its free length: fixed at its foot, its top free to sway.
const BUCKLING_LENGTHS: f64 = 2.0;

/// What checking the grown supports changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Firmed {
    /// Rounds that changed anything.
    pub rounds: usize,
    /// Contacts added under a layer that swayed.
    pub steadied: usize,
    /// Tips made heavier, or given a neighbour, where a trunk buckled or a tip tore.
    pub strengthened: usize,
}

/// Grows `needs`, with `held` standing beside them at the placing profile, into the trees
/// `plan` builds, reads each tip on the spring its tree makes, and mends what sways, buckles
/// or tears; stops when `keep_going` says so.
pub fn firm_up(
    model: Underside<'_>,
    needs: &mut Vec<Need>,
    held: &[Vec3],
    plan: &SupportPlan,
    keep_going: &mut dyn FnMut() -> bool,
) -> Result<Firmed, EngineError> {
    let table = plan.table();
    let Some(profiles) = Profiles::new(&table) else {
        return Ok(Firmed::default());
    };
    let placed =
        Placed::new(model.surface, model.bvh, Transform::default()).blocking(model.blocked);
    let reach_mm = plan.placing().spacing_mm();
    let mut taken = Buckets::new(reach_mm * NEIGHBOUR_SPACINGS);
    for at in needs
        .iter()
        .map(|need| need.contact)
        .chain(held.iter().copied())
    {
        taken.insert(at.truncate(), at);
    }
    let mut done = Firmed::default();
    for _ in 0..MOST_ROUNDS {
        if !keep_going() {
            break;
        }
        let tips = sprung_tips(needs, held, plan, (&placed, profiles));
        let Some(loads) = carried(
            model.stack,
            model.surface,
            model.layer_mm,
            &tips,
            keep_going,
        )?
        else {
            break;
        };
        let before = done;
        mend(
            model,
            needs,
            &loads,
            plan,
            (&mut taken, reach_mm),
            &mut done,
        );
        if done == before {
            break;
        }
        done.rounds += 1;
    }
    Ok(done)
}

/// Each of `needs` then `held` as a tip on the spring its tree makes, grown as `plan` builds
/// it; a contact no tree carries stands nothing, so it reads as holding nothing.
fn sprung_tips(
    needs: &[Need],
    held: &[Vec3],
    plan: &SupportPlan,
    (placed, profiles): (&Placed, Profiles),
) -> Vec<Tip> {
    let table = plan.table();
    let held_radius_mm = plan.placing().held_radius_mm();
    let points: Vec<SupportPoint> = needs
        .iter()
        .map(|need| SupportPoint {
            group: plan.group_of(need),
            ..SupportPoint::new(need.contact)
        })
        .chain(held.iter().map(|at| SupportPoint::new(*at)))
        .collect();
    let trees = grow(&columns(&points, placed, profiles), placed, profiles);
    let held = held_by(&trees, &points, (placed, profiles));
    points
        .iter()
        .zip(held)
        .enumerate()
        .map(|(at, (point, held))| Tip {
            at_mm: [point.contact.x, point.contact.y],
            // A contact no tree carries is put out of reach of every layer.
            z_mm: if held.is_some() {
                point.contact.z
            } else {
                Scalar::MAX
            },
            radius_mm: f64::from(if at < needs.len() {
                table_radius(&table, point.group)
            } else {
                held_radius_mm
            }),
            spring: held.map(|(spring, _)| spring),
            stands_on: held.and_then(|(_, footing)| footing),
        })
        .collect()
}

/// The spring a tree makes under one of its tips, and where that tree stands on the model.
pub type Held = (Spring, Option<Footing>);

/// For each of `points`, the spring the tree of `trees` carrying it makes and where that
/// tree stands on the model; `None` for a point no tree carries.
pub fn held_by(
    trees: &[SupportTree],
    points: &[SupportPoint],
    (placed, profiles): (&Placed, Profiles),
) -> Vec<Option<Held>> {
    let mut held = vec![None; points.len()];
    for give in gives(trees, points, placed, profiles) {
        if let Some(slot) = held.get_mut(give.point) {
            let footing = give.stands_on.map(|(at, radius)| Footing {
                at_mm: at.to_array(),
                radius_mm: f64::from(radius),
            });
            *slot = Some((spring_of(&give), footing));
        }
    }
    held
}

/// The spring `give` makes in green resin.
fn spring_of(give: &Give) -> Spring {
    let stiff = |compliance: f64| GREEN_MODULUS_MPA / compliance.max(f64::MIN_POSITIVE);
    let length = BUCKLING_LENGTHS * give.free_mm;
    Spring {
        axial_n_per_mm: stiff(give.axial_per_mm),
        lateral_n_per_mm: stiff(give.lateral_per_mm),
        turning_n_mm_per_rad: stiff(give.turning_per_mm3),
        trunk: u32::try_from(give.tree).unwrap_or(u32::MAX),
        buckles_at_n: std::f64::consts::PI.powi(2) * GREEN_MODULUS_MPA * give.trunk_mm4
            / (length * length).max(f64::MIN_POSITIVE),
    }
}

/// Adds or thickens what `loads` show weak among `needs`, once per place `taken` leaves free
/// and once per layer that swayed; a tip of a swaying part is still strengthened if it tears.
fn mend(
    model: Underside<'_>,
    needs: &mut Vec<Need>,
    loads: &[Load],
    plan: &SupportPlan,
    (taken, reach_mm): (&mut Buckets<Vec3>, Scalar),
    done: &mut Firmed,
) {
    let mut swayed = FastSet::default();
    for (at, load) in loads.iter().enumerate().take(needs.len()) {
        // Every tip of a part that swayed points at the same pull; one contact answers it.
        let first_sway = load
            .shift_at_mm
            .is_some_and(|shift| load.sways() && swayed.insert(shift.map(f32::to_bits)));
        let steady = first_sway
            .then(|| under_sway(model, load, reach_mm, taken))
            .flatten();
        done.steadied += usize::from(steady.is_some());
        add(needs, at, steady, taken);
        if tears_or_buckles(load) {
            let strengthened = strengthen_tip(model, needs, (at, load), plan, (taken, reach_mm));
            done.strengthened += usize::from(strengthened);
        }
    }
}

/// Makes `needs[at]` heavier where `plan` has a heavier size, else stands it a neighbour
/// where `taken` leaves room; whether either was done.
fn strengthen_tip(
    model: Underside<'_>,
    needs: &mut Vec<Need>,
    (at, load): (usize, &Load),
    plan: &SupportPlan,
    (taken, reach_mm): (&mut Buckets<Vec3>, Scalar),
) -> bool {
    let Some(need) = needs.get_mut(at) else {
        return false;
    };
    if heavier(plan, need) {
        need.heavier += 1;
        return true;
    }
    let reach = reach_mm * NEIGHBOUR_SPACINGS;
    let contact = load
        .z_mm
        .and_then(|worst_z_mm| neighbour(model, need.contact, (worst_z_mm, reach), taken));
    add(needs, at, contact, taken);
    contact.is_some()
}

/// Stands `contact`, when there is one, as a copy of `needs[at]` and marks its place taken.
fn add(needs: &mut Vec<Need>, at: usize, contact: Option<Vec3>, taken: &mut Buckets<Vec3>) {
    let (Some(contact), Some(&like)) = (contact, needs.get(at)) else {
        return;
    };
    taken.insert(contact.truncate(), contact);
    needs.push(Need { contact, ..like });
}

/// Whether a tip tears or its trunk buckles.
fn tears_or_buckles(load: &Load) -> bool {
    let short = |margin: Option<f64>| margin.is_some_and(|margin| margin < WANTED_MARGIN);
    short(load.margin()) || short(load.buckling_margin)
}

/// The highest underside within a spacing round where the layer that swayed was pulled,
/// free and held by none of `taken`, no higher than that layer: a tip there holds the part
/// near where it moved.
fn under_sway(
    model: Underside<'_>,
    load: &Load,
    reach_mm: Scalar,
    taken: &Buckets<Vec3>,
) -> Option<Vec3> {
    let [x, y, z] = load.shift_at_mm?;
    let reach = reach_mm * SWAY_REACH_SPACINGS;
    let from_z = z - reach;
    std::iter::once([0.0, 0.0])
        .chain(
            AROUND
                .iter()
                .map(|[ax, ay]| [ax * reach / 2.0, ay * reach / 2.0]),
        )
        .filter_map(|[ax, ay]| {
            let from = Vec3::new(x + ax, y + ay, from_z);
            let held_mm = reach_mm * NEIGHBOUR_SPACINGS * TAKEN_SHARE;
            seat_over(model, from, z, (held_mm, taken))
        })
        .map(|seat| (beside_edge(model, seat), seat))
        .max_by(|(a_near, a), (b_near, b)| b_near.cmp(a_near).then(a.z.total_cmp(&b.z)))
        .map(|(_, seat)| seat)
}

#[cfg(test)]
mod tests;
