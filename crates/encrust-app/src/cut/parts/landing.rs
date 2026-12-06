//! Putting the parts a model was cut into on the plate in its place, and saying how it went.

use core_document::Report;

use crate::cut::landing::piece_name;
use crate::i18n::tr;
use crate::job::PartsOutcome;
use crate::landing::{self, mending, place_piece};
use crate::scene::{Scene, Taken};
use crate::status::Status;

/// Puts the parts of `taken` on its plate in its place, standing where they were cut.
pub(super) fn land(scene: &mut Scene, taken: &Taken, outcome: PartsOutcome) -> Status {
    let name = taken.name.clone();
    let (pieces, report) = match outcome {
        PartsOutcome::Cut { pieces, report } => (pieces, report),
        PartsOutcome::OnePart => return Status::Error(tr!("cut-parts-one", name = name)),
        PartsOutcome::NotSolid => return Status::Error(tr!("cut-line-not-solid", name = name)),
        PartsOutcome::Failed(why) => return Status::Error(why),
    };
    if let Err(changed) = landing::take_off(scene, std::slice::from_ref(taken)) {
        return Status::Error(changed);
    }
    for piece in pieces {
        let piece_name = piece_name(&name, piece.role);
        place_piece(scene, taken.plate, piece_name, piece);
    }
    let Report::Parts {
        parts,
        unjoined,
        short,
        failed,
        mended,
        ..
    } = report
    else {
        return Status::Info(tr!("cut-parts-done", name = name, count = 0));
    };
    let numbers: Vec<String> = failed.iter().map(|at| (at + 1).to_string()).collect();
    let failed = (!numbers.is_empty()).then(|| {
        let count = numbers.len();
        tr!(
            "cut-parts-failed-which",
            count = count,
            cuts = numbers.join(", ")
        )
    });
    let notes = [
        failed,
        (unjoined > 0).then(|| tr!("cut-parts-unjoined", count = unjoined)),
        (short > 0).then(|| tr!("cut-parts-short", count = short)),
        mending(mended),
    ];
    let notes: Vec<String> = notes.into_iter().flatten().collect();
    Status::noted(tr!("cut-parts-done", name = name, count = parts), notes)
}
