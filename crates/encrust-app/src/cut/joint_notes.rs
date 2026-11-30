//! What a joint came to in words: in the panel before the cut, in the notice after it.

use core_joint::{Change, Fit, JointError, JointKind, Size};

use crate::i18n::tr;

/// What the stage notice notes of the joint, and of what of it is not as asked.
pub fn joint_notes(kind: Option<JointKind>, fit: &Fit, failed: Option<&JointError>) -> Vec<String> {
    let Some(kind) = kind else {
        return Vec::new();
    };
    if let Some(why) = failed {
        return vec![tr!("cut-joint-failed", reason = unjoined(why))];
    }
    let joint = match (kind, fit.placed) {
        (_, 0) => {
            let most = most_notes(fit);
            return std::iter::once(tr!("cut-no-room-for-joint"))
                .chain(most)
                .collect();
        }
        (JointKind::Pins, count) => tr!("cut-with-pins", count = count),
        (JointKind::Dowels, count) => tr!("cut-with-dowels", count = count),
        (JointKind::Magnets, count) => tr!("cut-with-magnets", count = count),
        (JointKind::Key, count) => tr!("cut-with-key", count = count),
    };
    let bare = (fit.bare > 0).then(|| tr!("cut-bare", count = fit.bare));
    let fewer = (fit.placed < fit.asked && fit.bare == 0).then(|| some_fit(fit));
    let mut notes = vec![joint];
    notes.extend(bare);
    notes.extend(fewer);
    notes.extend(change_notes(fit));
    notes
}

/// How many of the fixings asked go in, where not all do.
pub fn some_fit(fit: &Fit) -> String {
    tr!("cut-fit-some", placed = fit.placed, asked = fit.asked)
}

/// A line for each thing built otherwise than asked.
pub fn change_notes(fit: &Fit) -> impl Iterator<Item = String> + '_ {
    fit.changes.iter().map(|change| match *change {
        Change::Smaller {
            size,
            asked_mm,
            built_mm,
        } => tr!(
            "cut-fit-smaller",
            size = size_label(size),
            built = value_mm(built_mm),
            asked = value_mm(asked_mm)
        ),
        Change::ThinWall { wall_mm } => tr!("cut-fit-thin-wall", wall = value_mm(wall_mm)),
    })
}

/// A line for each size that would fit.
pub fn most_notes(fit: &Fit) -> impl Iterator<Item = String> + '_ {
    fit.most.iter().map(|most| {
        let (size, value) = (size_label(most.size), value_mm(most.mm));
        if fit.together {
            tr!("cut-fit-most-together", size = size, value = value)
        } else {
            tr!("cut-fit-most", size = size, value = value)
        }
    })
}

/// Why the halves take no joint, in the window's language.
pub fn unjoined(why: &JointError) -> String {
    match why {
        JointError::NotRelief => tr!("cut-fit-not-relief"),
        other => other.to_string(),
    }
}

/// The name of the row that sets `size`.
pub fn size_label(size: Size) -> String {
    match size {
        Size::PegDiameter | Size::MagnetDiameter => tr!("cut-diameter"),
        Size::PegLength => tr!("cut-length"),
        Size::MagnetThickness => tr!("cut-thickness"),
        Size::KeyWidth => tr!("cut-width"),
        Size::KeyHeight => tr!("cut-height"),
    }
}

/// `mm` as every length is written.
pub fn value_mm(mm: f32) -> String {
    tr!("value-mm", value = format!("{mm:.2}"))
}
