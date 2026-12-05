//! What a cut's joint came to, as the run says it and as its report holds it.

use core_document::{Applied, Report};
use core_edit::ObjectId;
use core_joint::Fit;
use serde::Serialize;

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

/// The joint of the cut `applied` made, with the objects it joins; none where none was asked.
pub(super) fn joint_of(applied: &Applied) -> Option<(Vec<ObjectId>, JointReport)> {
    let Report::Cut { fit, .. } = &applied.report else {
        return None;
    };
    let pieces: Vec<ObjectId> = applied.added.iter().map(|(id, _)| *id).collect();
    let report = JointReport {
        pieces: pieces.iter().map(|id| id.0).collect(),
        notes: notes(fit),
        fit: fit.clone(),
    };
    (fit.asked > 0).then_some((pieces, report))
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
