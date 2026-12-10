//! What a joint came to in words: in the panel before the cut, in the notice after it.

use core_joint::{Change, Fit, JointError, JointKind, Refusal, Size};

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
        (JointKind::Frustum, count) => tr!("cut-with-cones", count = count),
        (JointKind::Rod, count) => tr!("cut-with-rods", count = count),
        (JointKind::Dovetail, count) => tr!("cut-with-dovetail", count = count),
        (JointKind::Ball, count) => tr!("cut-with-balls", count = count),
    };
    let bare = (fit.bare > 0).then(|| tr!("cut-bare", count = fit.bare));
    let fewer = (fit.placed < fit.asked && fit.bare == 0).then(|| some_fit(fit));
    let mut notes = vec![joint];
    notes.extend(bare);
    notes.extend(fewer);
    notes.extend(rod_note(fit));
    notes.extend(refused_notes(fit));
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

/// A line for each fixing that cannot stand where it was put, by its place among them.
pub fn refused_notes(fit: &Fit) -> impl Iterator<Item = String> + '_ {
    let refused = |(index, spot): (usize, &core_joint::Spot)| {
        let why = refusal_label(spot.refused?);
        Some(tr!("cut-spot-refused", index = index + 1, why = why))
    };
    fit.spots.iter().enumerate().filter_map(refused)
}

/// Why a fixing cannot stand where it was put, over it in the view.
pub fn refusal_label(why: Refusal) -> String {
    match why {
        Refusal::OffFace => tr!("cut-spot-off-face"),
        Refusal::AtEdge => tr!("cut-spot-at-edge"),
        Refusal::Crowded => tr!("cut-spot-crowded"),
        Refusal::AnotherBall => tr!("cut-spot-another-ball"),
        Refusal::Shallow => tr!("cut-spot-shallow"),
        Refusal::Taken { cut } => tr!("cut-spot-taken", cut = cut + 1),
    }
}

/// How long to cut the metal rods, where the joint takes any.
fn rod_note(fit: &Fit) -> Option<String> {
    let (first, rest) = fit.rods_mm.split_first()?;
    let same = rest.iter().all(|mm| (mm - first).abs() < 0.05);
    let lengths: Vec<String> = match same {
        true => vec![value_mm(*first)],
        false => fit.rods_mm.iter().map(|mm| value_mm(*mm)).collect(),
    };
    let (count, lengths) = (fit.rods_mm.len(), lengths.join(" · "));
    Some(tr!("cut-rod-length", count = count, lengths = lengths))
}

/// Why the halves take no joint, in the window's language.
pub fn unjoined(why: &JointError) -> String {
    match why {
        JointError::NotRelief => tr!("cut-fit-not-relief"),
        JointError::NotFlat => tr!("cut-fit-not-flat"),
        JointError::Blocked => tr!("cut-fit-blocked"),
        JointError::NoTip { most_mm } => {
            // Rounded down, so the height read is one that fits.
            let most = (most_mm * 100.0).floor() / 100.0;
            tr!("cut-fit-no-tip", most = value_mm(most))
        }
        JointError::NoGrip { least_pct } => {
            let least = (least_pct * 10.0).ceil() / 10.0;
            tr!("cut-fit-no-grip", least = format!("{least:.1}"))
        }
        other => other.to_string(),
    }
}

/// The name of the row that sets `size`.
pub fn size_label(size: Size) -> String {
    match size {
        Size::PegDiameter
        | Size::MagnetDiameter
        | Size::RodDiameter
        | Size::ConeDiameter
        | Size::BallDiameter => tr!("cut-diameter"),
        Size::PegLength => tr!("cut-length"),
        Size::MagnetThickness => tr!("cut-thickness"),
        Size::RodDepth => tr!("cut-rod-depth"),
        Size::DovetailDepth => tr!("cut-depth"),
        Size::KeyWidth | Size::DovetailWidth => tr!("cut-width"),
        Size::KeyHeight | Size::ConeHeight => tr!("cut-height"),
    }
}

/// `mm` as every length is written.
pub fn value_mm(mm: f32) -> String {
    tr!("value-mm", value = format!("{mm:.2}"))
}
