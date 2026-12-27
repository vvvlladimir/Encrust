//! Putting what a tool made on the plate in place of the models it took.

use std::sync::Arc;

use core_document::{CavityThrough, Made, Piece, Role};
use core_geometry::Mesh;
use core_volume::ModelHollow;

use crate::i18n::tr;
use crate::scene::{ImportSummary, Imported, ModelName, ObjectId, Scene, Taken};

/// Takes the models `taken` off their plate, or answers why not when one of them has
/// changed since the job took it.
pub(crate) fn take_off(scene: &mut Scene, taken: &[Taken]) -> Result<(), String> {
    if let Some(changed) = taken.iter().find(|model| !model.is_current(scene)) {
        return Err(tr!("job-model-changed", name = changed.name.title()));
    }
    for model in taken {
        scene.remove(model.id);
    }
    Ok(())
}

/// Puts a mesh a tool made, already in plate coordinates, on `plate`, mending it first if
/// it did not come out sound. Answers the model it became, and whether it had to be mended.
///
/// Mending is not asked for the way an imported model's is (ADR 0194): the surface is the
/// tool's own, and the stage notice says what was done to it.
pub(crate) fn place(
    scene: &mut Scene,
    plate: u32,
    name: ModelName,
    mesh: Mesh,
) -> (ObjectId, bool) {
    let piece = Piece::sound(Role::Kept, mesh);
    let mended = piece.mended;
    (insert(scene, plate, name, piece), mended)
}

/// Puts a piece an edit made of `taken` on its plate, standing where the edit left it but off
/// the raft `taken` stood on, as the document's own edits do.
pub(crate) fn place_piece(
    scene: &mut Scene,
    taken: &Taken,
    name: ModelName,
    piece: Piece,
) -> ObjectId {
    let piece = piece.off_raft(taken.raft_lift_mm());
    insert(scene, taken.plate, name, piece)
}

fn insert(scene: &mut Scene, plate: u32, name: ModelName, piece: Piece) -> ObjectId {
    let id = scene.insert(Imported::new(
        name,
        Arc::new(piece.mesh),
        piece.transform,
        ImportSummary::made(piece.diagnostics),
    ));
    scene.move_to_plate(id, plate);
    id
}

/// Puts each named mesh made of `taken` on its plate with [`place_piece`], mended as [`place`]
/// mends it, and answers how many had to be.
pub(crate) fn place_all(
    scene: &mut Scene,
    taken: &Taken,
    pieces: impl IntoIterator<Item = (ModelName, Mesh)>,
) -> usize {
    pieces
        .into_iter()
        .map(|(name, mesh)| {
            let piece = Piece::sound(Role::Kept, mesh);
            let mended = piece.mended;
            place_piece(scene, taken, name, piece);
            usize::from(mended)
        })
        .sum()
}

/// What the stage notice notes about the pieces that had to be mended on their way down.
pub(crate) fn mending(pieces: usize) -> Option<String> {
    (pieces > 0).then(|| tr!("cut-mended", count = pieces))
}

/// Puts `made` on the first of `taken`'s plate in place of them all, standing on it, unless
/// one has changed or been hollowed since the job took it with `took`. Answers its notes.
pub(crate) fn land_remade(
    scene: &mut Scene,
    (taken, took): (&[Taken], &[ModelHollow]),
    made: Made,
) -> Result<Vec<String>, String> {
    let [first, ..] = taken else {
        return Ok(Vec::new());
    };
    let changed = taken.iter().zip(took).find(|(model, hollow)| {
        (scene.get(model.id)).is_some_and(|object| !object.hollow.stands_as(hollow))
    });
    if let Some((model, _)) = changed {
        return Err(tr!("job-model-changed", name = model.name.title()));
    }
    let own = (taken.get(made.numbers_of))
        .and_then(|model| scene.get(model.id))
        .and_then(|object| object.own.hollow.clone());
    take_off(scene, taken)?;
    let mut notes: Vec<String> = mending(usize::from(made.piece.mended))
        .into_iter()
        .collect();
    notes.extend(cavity_note(made.hollowed.through));
    let id = place_piece(scene, first, first.name.clone(), made.piece);
    if let Some(object) = scene.get_mut(id) {
        object.hollow = made.hollowed.hollow;
        object.own.hollow = own;
        // What it replaced may have stood on supports, which do not come with it.
        object.stand_on_plate();
    }
    Ok(notes)
}

/// What the stage notice says of a hollow model's cavity under an edit that remade its outside.
pub(crate) fn cavity_note(through: Option<CavityThrough>) -> Option<String> {
    Some(match through? {
        CavityThrough::Kept => tr!("cavity-kept"),
        CavityThrough::CutAgain => tr!("cavity-cut-again"),
    })
}
