//! A model cut along a line drawn on it into the part it cuts off and the rest
//! (`docs/design/cutting.md`, "Cut along a line").

use core_edit::{CutLine, Keep, ObjectId};
use core_engine::project::hollow_of;
use core_volume::{Cancel, CsgError, LineCut, VolumeError, cut_along};

use crate::apply::{Applied, Report};
use crate::cut::CutModel;
use crate::document::Document;
use crate::error::ApplyError;
use crate::piece::{Piece, Role};

/// `model` cut along `line`; `id` names it in the error.
fn cut_model_along(
    model: &CutModel,
    line: &CutLine,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<LineCut, ApplyError> {
    let (printed, _) = model.placed(id)?;
    cut_along(&printed, line, cancel).map_err(|error| match error {
        VolumeError::CutMissed => ApplyError::LineMissed(id),
        VolumeError::CutLine(why) => ApplyError::BadLine { object: id, why },
        VolumeError::Csg(CsgError::NotSolid(_)) => ApplyError::NotSolid(id),
        other => ApplyError::of_volume(id, other),
    })
}

/// The sides `keep` asks for, `Above` the part and `Below` the rest, each laid on its seam
/// where asked and the cut has one.
fn line_pieces(cut: LineCut, keep: Keep, lay_flat: bool) -> Vec<Piece> {
    let toward = cut.toward_part.filter(|_| lay_flat);
    let (part, rest) = (cut.parted.part, cut.parted.rest);
    let sides = match keep {
        Keep::Both => vec![(Role::Part(1), part, -1.0), (Role::Part(2), rest, 1.0)],
        Keep::Above => vec![(Role::Kept, part, -1.0)],
        Keep::Below => vec![(Role::Kept, rest, 1.0)],
    };
    sides
        .into_iter()
        .map(|(role, mesh, seam_faces)| {
            let piece = Piece::sound(role, mesh);
            match toward {
                Some(toward) => piece.laid_on(toward * seam_faces),
                None => piece,
            }
        })
        .collect()
}

/// Replaces `id` by the sides of its cut along `line` that `keep` asks for.
pub(crate) fn apply_cut_along(
    document: &mut Document,
    id: ObjectId,
    (line, keep, lay_flat): (&CutLine, Keep, bool),
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let hollow = hollow_of(&state.hollow, meshes);
    let model = CutModel {
        printed: meshes.printed().clone(),
        cuts: hollow.cut_bodies().cloned(),
        solid: None,
        transform: state.transform,
    };
    let done = cut_model_along(&model, line, cancel, id)?;
    let pieces = line_pieces(done, keep, lay_flat);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let added = document.replace(id, pieces);
    Ok(Applied {
        removed: vec![id],
        added,
        report: Report::Cut {
            open_loops: 0,
            placed: 0,
            bare: 0,
            unjoined: None,
            mended,
        },
    })
}

#[cfg(test)]
mod tests;
