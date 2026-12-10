//! A model cut into parts with nothing joined, as the Joints step reads it, each seam's joint
//! planned beside the others and done to its parts (`docs/design/segmentation.md`, "Cutting").

use std::collections::BTreeSet;
use std::sync::Arc;

use core_edit::{CutLine, Joints, ObjectId};
use core_geometry::{Aabb, Bvh, Mesh, Scalar, Vec3};
use core_joint::{Dowel, Fit, JointError, Planned, Reach, Workpiece, work_planned};
use core_volume::Cancel;

use super::beside::{self, Beside, BesideCut};
use super::seams::{Made, cut_plain};
use crate::error::ApplyError;

/// What joining one seam came to.
pub(super) struct SeamJoined {
    pub at: usize,
    pub loose: Vec<Dowel>,
    pub fit: Fit,
    /// Why it was left plain where it was to be joined.
    pub unjoined: Option<JointError>,
}

/// A model cut into parts and joined.
pub(super) struct JoinedParts {
    /// As cutting in turn leaves them.
    pub meshes: Vec<Mesh>,
    /// In the order cut.
    pub seams: Vec<SeamJoined>,
    /// The loops that cut nothing, by their place.
    pub failed: Vec<usize>,
}

/// The parts `loops` cut `printed` into, each seam joined by `joints_of` its loop's place,
/// planned beside the others as the Joints step reads them.
pub(super) fn joined_parts(
    printed: Arc<Mesh>,
    loops: &[Vec<CutLine>],
    joints_of: &dyn Fn(usize) -> Joints,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<JoinedParts, ApplyError> {
    let cut = cut_plain(printed, loops, cancel, id)?;
    let joints: Vec<Joints> = (0..loops.len()).map(joints_of).collect();
    let planned = planned_beside(&cut.made, &cut.sides, &joints, cancel)?;
    let mut parts = Parts {
        pieces: cut.pieces.into_iter().map(Workpiece::new).collect(),
        bvhs: Vec::new(),
        sides: cut.sides,
    };
    parts.bvhs.resize_with(parts.pieces.len(), || None);
    let mut seams = Vec::with_capacity(planned.len());
    for (order, ((at, _), plan)) in cut.made.iter().zip(planned).enumerate() {
        if cancel.asked() {
            return Err(ApplyError::Cancelled);
        }
        seams.push(parts.joined(order, *at, plan));
    }
    Ok(JoinedParts {
        meshes: parts.pieces.into_iter().map(Workpiece::into_mesh).collect(),
        seams,
        failed: cut.failed,
    })
}

/// What each cut, in the order made, builds of its joint beside the others; none if asked none.
fn planned_beside(
    made: &[(usize, Made)],
    sides: &[[usize; 2]],
    joints: &[Joints],
    cancel: Cancel<'_>,
) -> Result<Vec<Option<Plan>>, ApplyError> {
    let parents = beside::parents(sides);
    let cuts = (made.iter().zip(parents))
        .map(|((at, made), parent)| BesideCut {
            at: *at,
            face: Arc::clone(&made.face),
            parent,
        })
        .collect();
    let mut planned: Vec<Option<Plan>> = made.iter().map(|_| None).collect();
    Beside::new(cuts).plan_in_turn(
        |at| &joints[at],
        |order, at, nearby| {
            if cancel.asked() {
                return Vec::new();
            }
            let seam = made[order].1.seam.as_ref().map_err(Clone::clone);
            let plan = seam.and_then(|seam| seam.planned(&joints[at], nearby));
            let claims = (plan.as_ref()).map_or_else(|_| Vec::new(), |(_, fit)| fit.claims.clone());
            planned[order] = Some(plan);
            claims
        },
    );
    if cancel.asked() {
        Err(ApplyError::Cancelled)
    } else {
        Ok(planned)
    }
}

/// What a seam's joint builds and what of it fits, or why it builds none.
type Plan = Result<(Planned, Fit), JointError>;

/// The parts the plain cut left, joined one seam after another.
struct Parts {
    pieces: Vec<Workpiece>,
    /// Each part's, built on the first ask.
    bvhs: Vec<Option<Bvh>>,
    /// Where each cut, in the order made, left its rest and its part.
    sides: Vec<[usize; 2]>,
}

impl Parts {
    /// The seam cut `order`th joined as `plan` says, or left plain with the reason; plain
    /// without one where no joint was asked.
    fn joined(&mut self, order: usize, at: usize, plan: Option<Plan>) -> SeamJoined {
        let plain = |unjoined| SeamJoined {
            at,
            loose: Vec::new(),
            fit: Fit::default(),
            unjoined,
        };
        let (planned, fit) = match plan {
            None => return plain(None),
            Some(Err(error)) => return plain(Some(error)),
            Some(Ok(plan)) => plan,
        };
        let reach = [0, 1].map(|side| self.reach(order, side, &planned));
        match work_planned(&mut self.pieces, &planned, &reach) {
            Ok(()) => SeamJoined {
                at,
                loose: planned.loose,
                fit,
                unjoined: None,
            },
            Err(error) => plain(Some(error)),
        }
    }

    /// Where one side of cut `order`, the rest at 0, takes its work: among the parts later
    /// cuts made of it, those whose surface comes within the work's reach, the nearest the base.
    fn reach(&mut self, order: usize, side: usize, planned: &Planned) -> Reach {
        let first = self.sides[order][side];
        let mut made_of = BTreeSet::from([first]);
        for [cut, part] in &self.sides[order + 1..] {
            if made_of.contains(cut) {
                made_of.insert(*part);
            }
        }
        let work = [&planned.below, &planned.above][side];
        let bounds = work.aabb().filter(|_| made_of.len() > 1);
        let Some(Aabb { mins, maxs }) = bounds else {
            return Reach {
                base: first,
                reached: vec![first],
            };
        };
        let (centre, radius) = ((mins + maxs) / 2.0, (maxs - mins).length() / 2.0);
        let off: Vec<(usize, Scalar)> = (made_of.into_iter())
            .map(|at| (at, self.distance(at, centre)))
            .collect();
        let base = (off.iter())
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map_or(first, |(at, _)| *at);
        let reached = (off.iter())
            .filter(|(_, distance)| *distance <= radius)
            .map(|(at, _)| *at)
            .collect();
        Reach { base, reached }
    }

    /// How far part `at`'s surface, as cut, lies from `point`.
    fn distance(&mut self, at: usize, point: Vec3) -> Scalar {
        let pieces = &self.pieces;
        let bvh = self.bvhs[at].get_or_insert_with(|| Bvh::build(pieces[at].plain()));
        bvh.closest(point)
            .map_or(Scalar::MAX, |closest| closest.distance)
    }
}
