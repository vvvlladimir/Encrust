//! A model cut into parts with nothing joined, as the Joints step reads it, then each seam's
//! joint done to the parts its halves ended up in (`docs/design/segmentation.md`, "Cutting").

use std::collections::BTreeSet;
use std::sync::Arc;

use core_edit::{CutLine, Joints, ObjectId};
use core_geometry::{Aabb, Bvh, Mesh, Scalar, Vec3};
use core_joint::{Dowel, Fit, JointError, Planned, Reach, Workpiece, work_planned};
use core_volume::Cancel;

use super::seams::{Made, cut_plain};
use crate::error::ApplyError;

/// What joining one seam came to.
pub(super) struct SeamJoined {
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

/// The parts `loops` cut `printed` into, each seam joined by `joints_of` its loop's place.
pub(super) fn joined_parts(
    printed: Arc<Mesh>,
    loops: &[Vec<CutLine>],
    joints_of: &dyn Fn(usize) -> Joints,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<JoinedParts, ApplyError> {
    let cut = cut_plain(printed, loops, cancel, id)?;
    let mut parts = Parts {
        pieces: cut.pieces.into_iter().map(Workpiece::new).collect(),
        bvhs: Vec::new(),
        sides: cut.sides,
    };
    parts.bvhs.resize_with(parts.pieces.len(), || None);
    let mut seams = Vec::with_capacity(cut.made.len());
    for (order, (at, made)) in cut.made.iter().enumerate() {
        if cancel.asked() {
            return Err(ApplyError::Cancelled);
        }
        seams.push(parts.joined(order, made, &joints_of(*at)));
    }
    Ok(JoinedParts {
        meshes: parts.pieces.into_iter().map(Workpiece::into_mesh).collect(),
        seams,
        failed: cut.failed,
    })
}

/// The parts the plain cut left, joined one seam after another.
struct Parts {
    pieces: Vec<Workpiece>,
    /// Each part's, built on the first ask.
    bvhs: Vec<Option<Bvh>>,
    /// Where each cut, in the order made, left its rest and its part.
    sides: Vec<[usize; 2]>,
}

impl Parts {
    /// The seam cut `order`th joined by `joints`, or left plain with the reason.
    fn joined(&mut self, order: usize, made: &Made, joints: &Joints) -> SeamJoined {
        let plain = |unjoined| SeamJoined {
            loose: Vec::new(),
            fit: Fit::default(),
            unjoined,
        };
        if joints.kind.is_none() {
            return plain(None);
        }
        let planned = (made.seam.as_ref().map_err(Clone::clone))
            .and_then(|seam| seam.planned(joints))
            .and_then(|(planned, fit)| {
                let reach = [0, 1].map(|side| self.reach(order, side, &planned));
                work_planned(&mut self.pieces, &planned, &reach)?;
                Ok((planned, fit))
            });
        match planned {
            Ok((planned, fit)) => SeamJoined {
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
