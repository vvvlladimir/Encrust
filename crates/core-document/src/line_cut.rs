//! A model cut along a line drawn on it into the part it cuts off and the rest, joined across
//! the seam (`docs/design/cutting.md`, "Cut along a line").

use std::sync::Arc;

use core_edit::{CutLine, Edit, Joints, Keep, ObjectId};
use core_engine::project::{PieceRole, hollow_of};
use core_geometry::{Mesh, Vec3};
use core_joint::{CutJoined, Joinable, Joined, JointError, join_along, joinable_along};
use core_volume::{Cancel, CsgError, LineCut, VolumeError, cut_along};

use crate::apply::{Applied, Report};
use crate::cut::{CutModel, Layout, laid_out};
use crate::document::Document;
use crate::error::ApplyError;
use crate::piece::{Piece, Role};

/// `model` cut along `asked`'s line, its sides joined where both are kept, and the way its
/// part comes off; `id` names it in the error.
pub fn cut_along_line(
    model: &CutModel,
    asked: &LineAsked<'_>,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<(CutJoined, Option<Vec3>), ApplyError> {
    let (printed, _) = model.placed(id)?;
    let joints = (asked.keep == Keep::Both).then_some(&asked.joints);
    cut_piece(&printed, (asked.line, joints), cancel, id)
}

/// `printed`, in plate mm, cut along `line` and its sides, the rest then the part, joined by
/// `joints` where given, and the way its part comes off; `id` names it in the error.
pub(crate) fn cut_piece(
    printed: &Mesh,
    (line, joints): (&CutLine, Option<&Joints>),
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<(CutJoined, Option<Vec3>), ApplyError> {
    Ok(joined_cut(
        printed,
        line_cut(printed, line, cancel, id)?,
        joints,
    ))
}

/// `printed`'s `cut` with its sides joined by `joints` where given, and the way its part comes
/// off.
pub(crate) fn joined_cut(
    printed: &Mesh,
    cut: LineCut,
    joints: Option<&Joints>,
) -> (CutJoined, Option<Vec3>) {
    let sides = (cut.parted.rest, cut.parted.part);
    let joined = join_along(printed, sides, (cut.toward_part, &cut.seam), joints);
    (joined, cut.toward_part)
}

/// `printed` cut along `line`, nothing joined; `id` names it in the error.
pub(crate) fn line_cut(
    printed: &Mesh,
    line: &CutLine,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<LineCut, ApplyError> {
    cut_along(printed, line, cancel).map_err(|error| match error {
        VolumeError::CutMissed => ApplyError::LineMissed(id),
        VolumeError::CutLine(why) => ApplyError::BadLine { object: id, why },
        VolumeError::Csg(CsgError::NotSolid(_)) | VolumeError::CutOpen => ApplyError::NotSolid(id),
        other => ApplyError::of_volume(id, other),
    })
}

/// `model` cut along `line`, to be asked what its seam takes of a joint before it is cut for
/// good; the inner error where it would be left plain. `id` names it in the error.
pub fn joinable_line(
    model: &CutModel,
    line: &CutLine,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Result<Joinable, JointError>, ApplyError> {
    let (printed, _) = model.placed(id)?;
    let cut = line_cut(&printed, line, cancel, id)?;
    let sides = (cut.parted.rest, cut.parted.part);
    Ok(joinable_along(
        Arc::new(printed),
        sides,
        (cut.toward_part, &cut.seam),
    ))
}

/// What of object `id` prints, its holes still to be taken out, to cut along a line.
pub(crate) fn line_model(document: &Document, id: ObjectId) -> Result<CutModel, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let hollow = hollow_of(&state.hollow, meshes);
    Ok(CutModel {
        printed: meshes.printed().clone(),
        cuts: hollow.cut_bodies().cloned(),
        solid: None,
        transform: state.transform,
    })
}

/// How a cut along a line asked for is set.
#[derive(Debug, Clone)]
pub struct LineAsked<'a> {
    pub line: &'a CutLine,
    /// `Above` is the part the line cuts off, `Below` the rest.
    pub keep: Keep,
    pub joints: Joints,
    pub lay_flat: bool,
}

impl<'a> LineAsked<'a> {
    /// What a cut along a line asks; `None` for any other edit.
    pub fn of(edit: &'a Edit) -> Option<Self> {
        let Edit::CutAlong {
            line,
            keep,
            joints,
            lay_flat,
            ..
        } = edit
        else {
            return None;
        };
        Some(Self {
            line,
            keep: *keep,
            joints: joints.clone(),
            lay_flat: *lay_flat,
        })
    }
}

/// Replaces `id` by the sides of its cut along a line that `asked` keeps, joined as it asks.
pub(crate) fn apply_cut_along(
    document: &mut Document,
    id: ObjectId,
    asked: &LineAsked<'_>,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let model = line_model(document, id)?;
    let (done, up) = cut_along_line(&model, asked, cancel, id)?;
    let fit = done.joined.fit.clone();
    let pieces = line_pieces(done.joined, up, asked);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let added = document.replace(id, pieces);
    Ok(Applied {
        removed: vec![id],
        added,
        report: Report::Cut {
            open_loops: 0,
            fit,
            unjoined: done.unjoined.map(|error| error.to_string()),
            mended,
        },
    })
}

/// The sides of a cut along a line `asked` keeps, the rest first, laid on the seam where asked
/// and `up` runs from the rest into the part, and the loose dowels beside the rest.
pub fn line_pieces(joined: Joined, up: Option<Vec3>, asked: &LineAsked<'_>) -> Vec<Piece> {
    let layout = Layout {
        up,
        roles: [
            Role::Made(PieceRole::Part(2)),
            Role::Made(PieceRole::Part(1)),
        ],
        keep: asked.keep,
        lay_flat: asked.lay_flat,
        joints: &asked.joints,
    };
    laid_out(joined, &layout)
}

#[cfg(test)]
mod tests;
