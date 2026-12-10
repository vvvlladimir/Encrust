//! A model cut across a plane into the halves kept, joined as asked (`docs/design/cutting.md`).

use std::sync::Arc;

use core_edit::{Axis, Edit, Keep, ObjectId};
use core_engine::project::PieceRole;
use core_geometry::{Aabb, Mesh, Plane, Scalar, Transform, Vec3, transform_mesh};
use core_joint::{CutJoined, Dowel, Joinable, Joined, JointKind, Joints, cut_and_join, joinable};
use core_volume::drilled;

use crate::error::ApplyError;
use crate::piece::{Piece, Role};

/// Space left between a cut's lower half and the dowels laid out beside it, and between one
/// dowel and the next, millimetres.
const DOWEL_GAP_MM: Scalar = 3.0;

/// One model to cut, in its own space and where it stands on the plate.
#[derive(Debug, Clone)]
pub struct CutModel {
    /// What prints: the model or its hollowed shell, its holes taken out where they have been.
    pub printed: Arc<Mesh>,
    /// The holes and channels still to be taken out of `printed` before it is cut.
    pub cuts: Option<Arc<Mesh>>,
    /// The model's outside, where what prints is its shell.
    pub solid: Option<Arc<Mesh>>,
    pub transform: Transform,
}

impl CutModel {
    /// What prints, its holes taken out, and the model's outside, where they stand on the
    /// plate; `id` names it where the holes cannot be taken out exactly.
    pub(crate) fn placed(&self, id: ObjectId) -> Result<(Mesh, Option<Mesh>), ApplyError> {
        // The pieces are new models with no holes of their own, so they are cut from the drilled one.
        let printed = match &self.cuts {
            Some(cuts) => drilled(&self.printed, cuts).map_err(|_| ApplyError::Undrilled(id))?,
            None => (*self.printed).clone(),
        };
        let solid = (self.solid.as_ref()).map(|solid| transform_mesh(solid, self.transform));
        Ok((transform_mesh(&printed, self.transform), solid))
    }
}

/// How a cut asked for is set.
#[derive(Debug, Clone, PartialEq)]
pub struct CutAsked {
    pub axis: Axis,
    /// Where the plane crosses `axis`, plate millimetres.
    pub at_mm: Scalar,
    pub keep: Keep,
    pub joints: Joints,
    pub lay_flat: bool,
}

impl CutAsked {
    /// What a cut across a plane asks; `None` for any other edit.
    pub fn of(edit: &Edit) -> Option<Self> {
        let Edit::Cut {
            axis,
            at_mm,
            keep,
            joints,
            lay_flat,
            ..
        } = edit
        else {
            return None;
        };
        Some(Self {
            axis: *axis,
            at_mm: *at_mm,
            keep: *keep,
            joints: joints.clone(),
            lay_flat: *lay_flat,
        })
    }

    /// The plane in plate coordinates, looking up its axis.
    pub fn plane(&self) -> Plane {
        let normal = axis_normal(self.axis);
        Plane {
            point: normal * self.at_mm,
            normal,
        }
    }
}

/// The plate's unit direction along `axis`.
pub fn axis_normal(axis: Axis) -> Vec3 {
    match axis {
        Axis::X => Vec3::X,
        Axis::Y => Vec3::Y,
        Axis::Z => Vec3::Z,
    }
}

/// `model` cut by `asked`'s plane, its halves joined where both are kept. `id` names it in
/// the error: a plane that misses it, or holes that cannot be taken out of it exactly.
pub fn cut(model: &CutModel, asked: &CutAsked, id: ObjectId) -> Result<CutJoined, ApplyError> {
    let (printed, solid) = model.placed(id)?;
    let joints = (asked.keep == Keep::Both).then_some(&asked.joints);
    cut_and_join(&printed, solid.as_ref(), asked.plane(), joints).ok_or(ApplyError::Missed(id))
}

/// `model` cut by `plane`, to be asked what its cut face takes of a joint before it is cut for
/// good; its errors are [`cut`]'s.
pub fn joinable_cut(model: &CutModel, plane: Plane, id: ObjectId) -> Result<Joinable, ApplyError> {
    let (printed, solid) = model.placed(id)?;
    joinable(printed, solid, plane).ok_or(ApplyError::Missed(id))
}

/// The halves `asked` keeps, each laid on its cut face where asked unless something of the
/// joint stands on it, and the loose dowels in a row beside the lower half.
pub fn pieces(joined: Joined, asked: &CutAsked) -> Vec<Piece> {
    let layout = Layout {
        up: Some(asked.plane().normal),
        roles: [Role::Made(PieceRole::Lower), Role::Made(PieceRole::Upper)],
        keep: asked.keep,
        lay_flat: asked.lay_flat,
        joints: &asked.joints,
    };
    laid_out(joined, &layout)
}

/// How the halves of a cut are put down.
pub(crate) struct Layout<'a> {
    /// Unit, across the seam from the lower half into the upper; none where there is no
    /// face to lay a half on.
    pub up: Option<Vec3>,
    /// What the lower half and the upper are named, where both are kept.
    pub roles: [Role; 2],
    pub keep: Keep,
    pub lay_flat: bool,
    pub joints: &'a Joints,
}

/// The halves `layout` keeps, each laid on its seam where asked unless something of the joint
/// stands on it, and the loose dowels in a row beside the lower half.
pub(crate) fn laid_out(joined: Joined, layout: &Layout<'_>) -> Vec<Piece> {
    let kind = (layout.joints.kind).filter(|_| layout.keep == Keep::Both);
    // What one half carries stands on its cut, which it then cannot lie on.
    let carried = kind.is_some_and(JointKind::is_carried) && joined.fit.placed > 0;
    let flipped = layout.joints.is_flipped();
    let [lower, upper] = layout.roles;
    let halves = match layout.keep {
        Keep::Both => vec![(lower, joined.below, true), (upper, joined.above, false)],
        Keep::Below => vec![(Role::Kept, joined.below, true)],
        Keep::Above => vec![(Role::Kept, joined.above, false)],
    };
    let mut pieces: Vec<Piece> = halves
        .into_iter()
        .map(|(role, mesh, is_lower)| {
            let piece = Piece::sound(role, mesh);
            let seam_faces = layout.up.map(|up| if is_lower { up } else { -up });
            match seam_faces {
                Some(face) if layout.lay_flat && !(carried && is_lower != flipped) => {
                    piece.laid_on(face)
                }
                _ => piece,
            }
        })
        .collect();
    let lower = pieces.iter().find(|piece| piece.role == lower);
    if let Some(bounds) =
        lower.and_then(|piece| transform_mesh(&piece.mesh, piece.transform).aabb())
    {
        pieces.extend(dowels_beside(&bounds, joined.loose));
    }
    pieces
}

/// `loose` dowels in a row along the front of `bounds`, past its right side, counted from one.
pub(crate) fn dowels_beside(bounds: &Aabb, loose: Vec<Dowel>) -> Vec<Piece> {
    let mut x = bounds.maxs.x + DOWEL_GAP_MM;
    loose
        .into_iter()
        .enumerate()
        .map(|(index, dowel)| {
            let radius = dowel.radius_mm;
            let offset = Vec3::new(x + radius, bounds.mins.y + radius, 0.0);
            x += 2.0 * radius + DOWEL_GAP_MM;
            let placed = transform_mesh(&dowel.mesh, Transform::from_translation(offset));
            Piece::sound(Role::Made(PieceRole::Dowel(index + 1)), placed)
        })
        .collect()
}
