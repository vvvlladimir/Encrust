//! Putting what a cut, a split or a part cut off left on the plate in place of the model.

use core_engine::project::{Axis, PieceRole};
use core_geometry::{Scalar, Vec3, toward_nearest_axis};
use core_volume::PartedOff;

use super::{Keep, Running, joint_notes};
use crate::i18n::tr;
use crate::job::{CutOutcome, SplitOutcome};
use crate::landing::{self, mending, place_all, place_piece};
use crate::scene::{Scene, Taken};
use crate::status::Status;

use super::refusal;

/// A plane tilted less than this off its axis is told as square to it, degrees: under the
/// tenth the message shows.
const SQUARE_DEG: Scalar = 0.05;

impl Running {
    pub(super) fn land(self, scene: &mut Scene, outcome: CutOutcome) -> Status {
        let name = self.taken.name.title();
        let (pieces, fit, open_loops, unjoined) = match outcome {
            CutOutcome::Cut {
                pieces,
                fit,
                open_loops,
                unjoined,
            } => (pieces, fit, open_loops, unjoined),
            CutOutcome::Missed => return Status::Error(tr!("cut-misses", name = name)),
            CutOutcome::LineMissed => return Status::Error(tr!("cut-line-misses", name = name)),
            CutOutcome::BadLine(why) => return Status::Error(refusal(why)),
            CutOutcome::NotSolid => return Status::Error(tr!("cut-line-not-solid", name = name)),
            CutOutcome::Undrilled => return Status::Error(tr!("cut-undrilled", name = name)),
            CutOutcome::Failed(message) => return Status::Error(message),
        };
        if let Err(changed) = landing::take_off(scene, std::slice::from_ref(&self.taken)) {
            return Status::Error(changed);
        }
        let mended = pieces.iter().filter(|piece| piece.mended).count();
        for piece in pieces {
            let piece_name = self.taken.name.then(piece.role.step());
            place_piece(scene, self.taken.plate, piece_name, piece);
        }
        if open_loops > 0 {
            let said = tr!("cut-done-open", name = name, open = open_loops);
            return Status::noted(said, mending(mended).into_iter().collect());
        }
        let kind = (self.joints.kind).filter(|_| self.keep == Keep::Both);
        let mut notes = joint_notes::joint_notes(kind, &fit, unjoined.as_ref());
        notes.extend(mending(mended));
        let said = match self.plane {
            Some((normal, at_mm)) => cut_done(name, normal, at_mm),
            None => tr!("cut-line-done", name = name),
        };
        Status::noted(said, notes)
    }
}

/// What a cut across the plane square to `normal`, `at_mm` along it, says it did: where it
/// crossed its axis, or how far it was tilted off it.
fn cut_done(name: String, normal: Vec3, at_mm: Scalar) -> String {
    let unit = normal.normalize_or_zero();
    let (nearest, toward) = toward_nearest_axis(unit);
    let axis = Axis::ALL[nearest];
    let tilt_deg = toward[nearest].min(1.0).acos().to_degrees();
    if tilt_deg < SQUARE_DEG {
        let position = format!("{:.1}", at_mm * toward.dot(unit));
        return tr!(
            "cut-done",
            name = name,
            axis = axis.label(),
            position = position
        );
    }
    let degrees = format!("{tilt_deg:.1}");
    tr!(
        "cut-done-tilted",
        name = name,
        axis = axis.label(),
        degrees = degrees
    )
}

/// Puts the parts a split found on the plate in place of the model it took. A model that
/// is one part and lost no scrap is left alone, supports and all.
pub(super) fn land_parts(scene: &mut Scene, taken: &Taken, outcome: SplitOutcome) -> Status {
    let name = taken.name.title();
    let parts = match outcome {
        SplitOutcome::Split(parts) => parts,
        SplitOutcome::PartedOff(parted) => return land_parted_off(scene, taken, parted),
        SplitOutcome::Failed(message) => return Status::Error(message),
    };
    let count = parts.parts.len();
    if count < 2 && parts.joined + parts.dropped == 0 {
        return Status::Info(tr!("cut-one-piece", name = name.clone()));
    }
    if let Err(changed) = landing::take_off(scene, std::slice::from_ref(taken)) {
        return Status::Error(changed);
    }
    let mut notes = scrap_notes(parts.joined, parts.dropped);
    let named = parts.parts.into_iter().enumerate().map(|(index, part)| {
        let step = (count > 1).then_some(PieceRole::Part(index + 1));
        (taken.name.then(step), part)
    });
    notes.extend(mending(place_all(scene, taken.plate, named)));
    let said = match count {
        0 | 1 => tr!("cut-cleaned", name = name.clone()),
        count => tr!("cut-split-done", name = name.clone(), count = count),
    };
    Status::noted(said, notes)
}

/// Puts the marked part and the rest of the model on the plate in its place.
fn land_parted_off(scene: &mut Scene, taken: &Taken, parted: PartedOff) -> Status {
    if let Err(changed) = landing::take_off(scene, std::slice::from_ref(taken)) {
        return Status::Error(changed);
    }
    let sides = [parted.part, parted.rest]
        .into_iter()
        .enumerate()
        .map(|(index, side)| (taken.name.then(Some(PieceRole::Part(index + 1))), side));
    let mended = place_all(scene, taken.plate, sides);
    let said = tr!("cut-parted-off", name = taken.name.title());
    Status::noted(said, mending(mended).into_iter().collect())
}

/// What the stage notice notes of the scraps a split joined to their parts or dropped.
fn scrap_notes(joined: usize, dropped: usize) -> Vec<String> {
    let joined = (joined > 0).then(|| tr!("cut-split-joined", count = joined));
    let dropped = (dropped > 0).then(|| tr!("cut-split-dropped", count = dropped));
    joined.into_iter().chain(dropped).collect()
}
