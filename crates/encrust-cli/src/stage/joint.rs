//! What a cut and its joint came to, and what repairs did to the supports, as the run says it and
//! as its report holds it.

use std::collections::HashMap;

use core_document::{Applied, Report};
use core_edit::{Edit, ObjectId};
use core_geometry::Vec3;
use core_joint::{Fit, Refusal};
use core_supports::Resurfaced;
use serde::Serialize;

use super::Part;

/// What became of the joint asked on the cut a piece came from.
#[derive(Debug, Clone, Serialize)]
pub struct JointReport {
    /// Every object the cut made, this one among them.
    pub pieces: Vec<u64>,
    #[serde(flatten)]
    pub fit: Fit,
    /// The same in words, a line for each thing that is not as asked.
    pub notes: Vec<String>,
}

impl JointReport {
    /// Whether the halves were left plain where a joint was asked.
    pub fn is_missing(&self) -> bool {
        self.fit.asked > 0 && self.fit.placed == 0
    }
}

/// What became of a cut into parts, held by each part it made.
#[derive(Debug, Clone, Serialize)]
pub struct PartsCutReport {
    /// Every object the cut made, this one among them.
    pub pieces: Vec<u64>,
    /// Pins, dowels or magnets put in across every seam.
    pub placed: usize,
    /// Seams left plain where they were to be joined.
    pub unjoined: usize,
    /// Seams whose fixings are fewer or smaller than asked.
    pub short: usize,
    /// The loops that cut nothing, by their number among the loops, from 1.
    pub failed_loops: Vec<usize>,
    /// Each joint asked, in loop order.
    pub joints: Vec<PartJointReport>,
    /// Parts that did not come out sound and were mended.
    pub mended: usize,
    /// The loops cut along, in order, held by the first of `pieces` alone: a figure's run to
    /// thousands of points.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub loops: Vec<CutLoopReport>,
}

impl PartsCutReport {
    /// Whether every seam was left plain where joints were asked.
    pub fn is_missing(&self) -> bool {
        self.unjoined > 0 && self.placed == 0
    }
}

/// A loop a cut into parts ran along, to give back as one of `--parts-loops`.
#[derive(Debug, Clone, Serialize)]
pub struct CutLoopReport {
    /// The loop number, starting at one.
    pub loop_number: usize,
    /// The line it was cut along, plate mm.
    pub points_mm: Vec<Vec3>,
}

/// What fit on one loop and why the remaining fixings were left out.
#[derive(Debug, Clone, Serialize)]
pub struct PartJointReport {
    /// The loop number, starting at one.
    pub loop_number: usize,
    #[serde(flatten)]
    pub fit: Fit,
    pub notes: Vec<String>,
}

impl From<&core_document::PartJoint> for PartJointReport {
    fn from(joint: &core_document::PartJoint) -> Self {
        let mut fit = joint.fit.clone();
        let mut notes = notes(&fit);
        notes.extend(joint.unjoined.iter().map(ToString::to_string));
        for spot in &mut fit.spots {
            if let Some(Refusal::Taken { cut }) = &mut spot.refused {
                *cut += 1;
            }
        }
        Self {
            loop_number: joint.loop_index + 1,
            fit,
            notes,
        }
    }
}

/// What each cut of a run came to, with the objects it made, in the order they were cut, and
/// what its repairs did to the supports of each object.
#[derive(Debug, Default)]
pub(crate) struct CutReports {
    joints: Vec<(Vec<ObjectId>, JointReport)>,
    parts: Vec<(Vec<ObjectId>, PartsCutReport)>,
    resurfaced: HashMap<ObjectId, Resurfaced>,
}

impl CutReports {
    /// Notes what the cut `applied` made came to: its joint where one was asked, or the
    /// outcome of a cut into parts.
    pub(crate) fn note(&mut self, applied: &Applied) {
        let pieces: Vec<ObjectId> = applied.added.iter().map(|(id, _)| *id).collect();
        let ids = pieces.iter().map(|id| id.0).collect();
        match &applied.report {
            Report::Cut { fit, .. } if fit.asked > 0 => {
                let report = JointReport {
                    pieces: ids,
                    notes: notes(fit),
                    fit: fit.clone(),
                };
                self.joints.push((pieces, report));
            }
            Report::Parts {
                placed,
                unjoined,
                short,
                failed,
                loops,
                joints,
                mended,
                ..
            } => {
                let report = PartsCutReport {
                    pieces: ids,
                    placed: *placed,
                    unjoined: *unjoined,
                    short: *short,
                    failed_loops: failed.iter().map(|at| at + 1).collect(),
                    joints: joints.iter().map(PartJointReport::from).collect(),
                    mended: *mended,
                    loops: (loops.iter().enumerate())
                        .map(|(at, points)| CutLoopReport {
                            loop_number: at + 1,
                            points_mm: points.clone(),
                        })
                        .collect(),
                };
                self.parts.push((pieces, report));
            }
            _ => {}
        }
    }

    /// [`Self::note`] of `edit` on `object`, with what it did to the supports there.
    pub(crate) fn note_edit(
        &mut self,
        (edit, object): (&Edit, Option<ObjectId>),
        applied: &Applied,
    ) {
        self.note(applied);
        let Some(object) = object else {
            return;
        };
        match (&applied.report, edit) {
            (Report::Repaired { supports, .. } | Report::Mended(_, supports), _) => {
                self.note_supports(object, *supports);
            }
            (Report::Supported { .. }, Edit::Supports { anew: true, .. }) => {
                self.supports_replaced(object);
            }
            _ => {}
        }
    }

    /// Whether a repair or a mend took or regrew supports of `object` that nothing replaced since.
    pub(crate) fn is_resurfaced(&self, object: ObjectId) -> bool {
        (self.resurfaced.get(&object)).is_some_and(|done| *done != Resurfaced::default())
    }

    /// Notes what a repair or a mend did to the supports of `object`.
    pub(crate) fn note_supports(&mut self, object: ObjectId, supports: Resurfaced) {
        *self.resurfaced.entry(object).or_default() += supports;
    }

    /// Forgets what was noted on the supports of `object`, as others stand in their place.
    pub(crate) fn supports_replaced(&mut self, object: ObjectId) {
        self.resurfaced.remove(&object);
    }

    /// Whether a cut left every place plain where a joint was asked.
    pub(crate) fn any_missing(&self) -> bool {
        self.joints.iter().any(|(_, joint)| joint.is_missing())
            || self.parts.iter().any(|(_, parts)| parts.is_missing())
    }

    /// Gives each of `parts` what became of the last cut of each kind it came from, and of its
    /// supports, which it says.
    pub(crate) fn give(&self, parts: &mut [Part]) {
        for part in parts {
            part.joint = last_of(&self.joints, part.id);
            part.parts_cut = last_of(&self.parts, part.id).map(|mut report| {
                if report.pieces.first().copied() != part.id.map(|id| id.0) {
                    report.loops.clear();
                }
                report
            });
            let resurfaced = part.id.and_then(|id| self.resurfaced.get(&id));
            part.resurfaced = resurfaced.copied().unwrap_or_default();
            say_resurfaced(part);
        }
    }
}

/// Says how many supports of `part` a repair removed, and how many shaped by hand it regrew.
fn say_resurfaced(part: &Part) {
    let Resurfaced { removed, regrown } = part.resurfaced;
    if removed > 0 {
        tracing::warn!(
            "{} lost {removed} of its supports: the surface they touched is gone",
            part.name
        );
    }
    if regrown > 0 {
        tracing::warn!(
            "{} had {regrown} of its supports edited by hand regrown: the new surface was in \
             their way or took their footing",
            part.name
        );
    }
}

fn last_of<T: Clone>(noted: &[(Vec<ObjectId>, T)], id: Option<ObjectId>) -> Option<T> {
    let id = id?;
    let (_, report) = noted
        .iter()
        .rev()
        .find(|(pieces, _)| pieces.contains(&id))?;
    Some(report.clone())
}

/// What of a joint is not as asked, a line each, and the sizes that would fit.
pub(super) fn notes(fit: &Fit) -> Vec<String> {
    let mut lines = Vec::new();
    if fit.asked > 0 && fit.placed == 0 {
        lines.push("the joint does not fit: the halves are left plain".to_owned());
    } else if fit.placed < fit.asked {
        lines.push(format!("{} of {} fixings fit", fit.placed, fit.asked));
    }
    lines.extend(fit.spots.iter().filter_map(|spot| {
        let [x, y, z] = spot.at_mm.to_array();
        let why = spot.refused?;
        Some(format!("no fixing at {x:.2},{y:.2},{z:.2}: {why}"))
    }));
    lines.extend(
        fit.changes
            .iter()
            .map(|change| format!("built with {change}")),
    );
    if !fit.most.is_empty() {
        let sizes: Vec<String> = fit.most.iter().map(ToString::to_string).collect();
        let and = if fit.together { ", with " } else { ", or " };
        lines.push(format!("fits here: {}", sizes.join(and)));
    }
    if !fit.rods_mm.is_empty() {
        let rods: Vec<String> = fit.rods_mm.iter().map(|mm| format!("{mm:.1}")).collect();
        lines.push(format!("cut the rods to {} mm", rods.join(", ")));
    }
    lines
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_joint::{Change, Most, Refusal, Size, Spot};

    use super::*;

    #[test]
    fn a_joint_as_asked_has_nothing_noted() {
        let fit = Fit {
            asked: 2,
            placed: 2,
            ..Fit::default()
        };
        assert!(notes(&fit).is_empty());
        assert!(notes(&Fit::default()).is_empty(), "nor a plain cut");
    }

    #[test]
    fn a_joint_that_does_not_fit_names_what_would() {
        let most = |size, mm| Most { size, mm };
        let fit = Fit {
            asked: 2,
            bare: 1,
            most: vec![
                most(Size::MagnetDiameter, 4.0),
                most(Size::MagnetThickness, 1.5),
            ],
            together: true,
            ..Fit::default()
        };
        assert_eq!(
            notes(&fit),
            [
                "the joint does not fit: the halves are left plain",
                "fits here: magnet diameter up to 4.0 mm, with magnet thickness up to 1.5 mm",
            ]
        );
    }

    #[test]
    fn a_place_that_does_not_fit_and_the_rods_to_cut_are_noted() {
        let spot = |x, refused| Spot {
            at_mm: Vec3::new(x, 2.0, 3.0),
            refused,
            size_mm: None,
        };
        let fit = Fit {
            asked: 2,
            placed: 1,
            spots: vec![spot(1.0, None), spot(4.0, Some(Refusal::AtEdge))],
            rods_mm: vec![9.6],
            ..Fit::default()
        };
        assert_eq!(
            notes(&fit),
            [
                "1 of 2 fixings fit",
                "no fixing at 4.00,2.00,3.00: it is too near the edge of the cut face",
                "cut the rods to 9.6 mm",
            ]
        );
    }

    #[test]
    fn fewer_and_smaller_than_asked_are_both_noted() {
        let fit = Fit {
            asked: 2,
            placed: 1,
            changes: vec![
                Change::Smaller {
                    size: Size::PegLength,
                    asked_mm: 6.0,
                    built_mm: 4.4,
                },
                Change::ThinWall { wall_mm: 0.4 },
            ],
            ..Fit::default()
        };
        assert_eq!(
            notes(&fit),
            [
                "1 of 2 fixings fit",
                "built with peg length 4.40 mm, not the 6.00 mm asked",
                "built with only 0.4 mm of wall round it",
            ]
        );
    }
}
