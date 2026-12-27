use std::sync::Arc;

use core_edit::{Edit, ObjectId};
use core_engine::project::hollow_of;
use core_geometry::{Mesh, Scalar, Transform, Vec3};
use core_joint::{Fit, JointError};
use core_supports::Resurfaced;
use core_volume::Cancel;

use crate::combine::apply_combine;
use crate::cut::{CutAsked, CutModel, cut, pieces};
use crate::document::Document;
use crate::drain::apply_drains;
use crate::error::ApplyError;
use crate::hollow::{CavityThrough, apply_hollow};
use crate::label::{LabelAsked, apply_label};
use crate::line_cut::{LineAsked, apply_cut_along};
use crate::orient::{OrientAsked, apply_orient};
use crate::parts::{PartsAsked, apply_parts};
use crate::piece::Role;
use crate::placement::{keeping_lift, lifted_to, moved, sized_to, turned_to};
use crate::plate_contents::{delete, duplicate, mirrored};
use crate::relief::{ReliefAsked, apply_relief};
use crate::repair::{HandMended, MendAsked, apply_mend, apply_repair};
use crate::room::apply_placing;
use crate::split::{apply_part_off, apply_split};
use crate::supports::{
    SupportsAsked, apply_merge, apply_supports, settle_on_raft, settled_on_raft, stand_at,
    stand_over_raft,
};

/// What an edit did, for a front end to name, select and report it.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub removed: Vec<ObjectId>,
    /// Each object the edit made, with what it is to the one it came from.
    pub added: Vec<(ObjectId, Role)>,
    pub report: Report,
}

/// What became of the joint on one loop of a cut into parts.
#[derive(Debug, Clone, PartialEq)]
pub struct PartJoint {
    /// Index among the loops supplied to the cut.
    pub loop_index: usize,
    pub fit: Fit,
    pub unjoined: Option<JointError>,
}

/// What an edit has to say beyond the objects it changed.
#[derive(Debug, Clone, PartialEq)]
pub enum Report {
    /// An object was cut in two.
    Cut {
        /// Cut loops that did not close, and were left uncapped.
        open_loops: usize,
        /// What of the joint asked went in.
        fit: Fit,
        /// Why the halves were left plain when they were to be joined.
        unjoined: Option<String>,
        /// Pieces that did not come out sound and were mended.
        mended: usize,
    },
    /// An object was cut into parts along loops.
    Parts {
        parts: usize,
        /// Pins, dowels or magnets put in across every seam.
        placed: usize,
        /// Seams left plain where they were to be joined.
        unjoined: usize,
        /// Seams whose fixings are fewer or smaller than asked.
        short: usize,
        /// The loops that cut nothing, by their place among the loops.
        failed: Vec<usize>,
        /// The line each loop was cut along, in loop order, plate mm: the loops found where
        /// the model was painted.
        loops: Vec<Vec<Vec3>>,
        /// The outcome of each joint asked, in loop order.
        joints: Vec<PartJoint>,
        /// Parts that did not come out sound and were mended.
        mended: usize,
    },
    /// An object was broken into its parts, or left whole where it was one.
    Split {
        parts: usize,
        /// Scraps too small to be parts, joined to the part they touch.
        joined: usize,
        /// Scraps too small to be parts and touching none, left out.
        dropped: usize,
    },
    /// A part was cut off an object.
    PartedOff,
    /// Objects were combined into one.
    Combined {
        /// The lattice it was sampled on, mm, where an object was not an exact solid.
        voxel_mm: Option<Scalar>,
        /// What became of the cavities of the objects it keeps; `None` where all were solid.
        cavity: Option<CavityThrough>,
    },
    /// A label was written on an object.
    Labelled {
        /// What became of its cavity; `None` for a solid object.
        cavity: Option<CavityThrough>,
    },
    /// An object's mesh was repaired.
    Repaired {
        mended: core_geometry::Mended,
        /// Whether the mesh is the wrap's surface rather than the repair's alone.
        wrapped: bool,
        /// What became of its supports.
        supports: Resurfaced,
    },
    /// An object's faces were turned, bridged or dropped by hand, and what became of its supports.
    Mended(HandMended, Resurfaced),
    /// A picture was pressed into an object's mesh.
    Relieved {
        /// The lattice it came out on, mm.
        voxel_mm: Scalar,
        /// Whether the memory budget made the lattice coarser than precision asked for.
        coarsened: bool,
        /// What became of its cavity; `None` for a solid object.
        cavity: Option<CavityThrough>,
    },
    /// An object was hollowed, the numbers kept as its own.
    Hollowed {
        /// Resin the cavity takes out, mm³.
        cavity_mm3: Scalar,
        /// The lattice it was cut on, mm.
        voxel_mm: Scalar,
        /// Whether the memory budget made the lattice coarser than precision asked for.
        coarsened: bool,
    },
    /// Holes were drilled into an object.
    Drained {
        /// Holes put in; one an earlier hole takes in adds none.
        holes: usize,
        /// Pockets of resin still trapped once the search's holes were in; 0 without a search.
        trapped: usize,
        /// What the search found and chose, plate mm where the object stood; none without one.
        searched: Option<core_engine::Drained>,
    },
    /// A channel was dug through an object.
    Channelled,
    /// Plugs were laid beside an object for its holes.
    Plugged {
        /// Plugs laid, one for each hole the gap left open.
        plugs: usize,
        /// Holes the gap closed at the mouth, which got none.
        closed: usize,
        /// Plugs that found no room on the plate, set aside past its right edge.
        crowded: usize,
    },
    /// Supports were stood under an object.
    Supported {
        /// Contacts put in, by hand or found.
        placed: usize,
        /// Trees grown from the object's contacts, those it already had among them.
        trees: usize,
        /// Every contact of the object, plate mm.
        contacts_mm: Vec<Vec3>,
        /// Tips a tree carries; fewer than the contacts where one found no room.
        standing: usize,
        /// The contacts no tree carries, plate mm, each with why.
        unheld: Vec<(Vec3, core_supports::Unstood)>,
        /// The contacts of supports nearer the model beside them than their clearance, plate mm.
        crowded_mm: Vec<Vec3>,
    },
    /// Supports of an object were joined into one.
    Merged,
    /// An object was moved, turned or sized where it stands.
    Placed,
    /// The plate's objects were spread over it.
    Arranged {
        /// Objects standing clear of one another on the plate.
        placed: usize,
        /// Objects that found no room, set aside past the plate where there was room there.
        left_out: Vec<ObjectId>,
    },
    /// An object was stood the way it prints best.
    Oriented {
        /// The turn it now stands at, degrees about X, then Y, then Z of the plate.
        rotate_deg: Vec3,
        /// Whether the pose sets it on the plate.
        on_plate: bool,
        /// The pose's largest section and its overhang, mm².
        peak_mm2: Scalar,
        overhang_mm2: Scalar,
        /// Every pose the search ranked, best first.
        ranked: Vec<crate::orient::Ranked>,
    },
    /// An object was deleted or copied.
    Contents,
    /// Objects were stood on free room, copied there, or the plate cleared.
    MadeRoom {
        /// Objects moved or turned, on the plate or set aside past it.
        moved: usize,
        /// Objects turned to fit the plate.
        turned: usize,
        /// Whether clearing took packing the whole plate.
        packed: bool,
        /// Objects that found no room on the plate, set aside past it where there was room.
        left_out: Vec<ObjectId>,
    },
}

/// Carries out an edit that remakes or builds on an object's surface: a repair, a relief, a
/// hollow, holes and supports.
fn apply_to_the_surface(
    document: &mut Document,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    match *edit {
        Edit::Repair {
            object,
            method,
            seam_tolerance_mm,
            smallest_shell_mm2,
        } => {
            let limits = (seam_tolerance_mm, smallest_shell_mm2);
            apply_repair(document, object, (method, limits), cancel)
        }
        Edit::Mend { object, .. } => {
            let asked = MendAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_mend(document, object, &asked)
        }
        Edit::Relief { object, .. } => {
            let asked = ReliefAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_relief(document, object, &asked, cancel)
        }
        Edit::Hollow {
            object,
            ref settings,
            ref keep_solid,
            keep_solid_reach_mm,
        } => {
            let kept = (keep_solid.as_slice(), keep_solid_reach_mm);
            apply_hollow(document, object, (settings, kept), cancel)
        }
        Edit::Drain { object, .. } | Edit::Channel { object, .. } | Edit::Plugs { object, .. } => {
            apply_drains(document, edit, object, cancel)
        }
        Edit::Supports { object, anew, .. } => {
            let asked = SupportsAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            let applied = apply_supports(document, (object, anew), &asked, cancel)?;
            settled_on_raft(document, object, applied, cancel)
        }
        Edit::MergeSupports {
            object,
            ref near_mm,
        } => apply_merge(document, object, near_mm),
        _ => Err(ApplyError::NoObject(
            edit.object().unwrap_or(ObjectId::UNSET),
        )),
    }
}

/// Carries out an edit that makes new objects of others: a cut, one along a line, parts, a
/// split, a part-off, a combination or a label.
fn apply_modelling(
    document: &mut Document,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    match *edit {
        Edit::Cut { object, .. } => {
            let asked = CutAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_cut(document, object, &asked)
        }
        Edit::CutAlong { object, .. } => {
            let asked = LineAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_cut_along(document, object, &asked, cancel)
        }
        Edit::Parts { object, .. } => {
            let asked = PartsAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_parts(document, object, &asked, cancel)
        }
        Edit::Split {
            object,
            smallest_mm3,
        } => apply_split(document, object, smallest_mm3, cancel),
        Edit::PartOff { object, at_mm } => apply_part_off(document, object, at_mm, cancel),
        Edit::Combine {
            ref objects,
            op,
            toward,
        } => apply_combine(document, objects, op, toward, cancel),
        Edit::Label { object, .. } => {
            let asked = LabelAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_label(document, object, &asked, cancel)
        }
        _ => Err(ApplyError::NoObject(
            edit.object().unwrap_or(ObjectId::UNSET),
        )),
    }
}

/// Carries `edit` out on `document`, which an error leaves as it was; `cancel` stops one that
/// takes long enough to be given up on.
pub fn apply(
    document: &mut Document,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let applied = apply_edit(document, edit, cancel)?;
    settle_on_raft(document, cancel)?;
    Ok(applied)
}

fn apply_edit(
    document: &mut Document,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    match *edit {
        Edit::Cut { .. }
        | Edit::CutAlong { .. }
        | Edit::Parts { .. }
        | Edit::Split { .. }
        | Edit::PartOff { .. }
        | Edit::Combine { .. }
        | Edit::Label { .. } => apply_modelling(document, edit, cancel),
        Edit::Repair { .. }
        | Edit::Mend { .. }
        | Edit::Relief { .. }
        | Edit::Hollow { .. }
        | Edit::Drain { .. }
        | Edit::Channel { .. }
        | Edit::Plugs { .. }
        | Edit::Supports { .. }
        | Edit::MergeSupports { .. } => apply_to_the_surface(document, edit, cancel),
        Edit::Arrange { .. }
        | Edit::MakeRoom { .. }
        | Edit::ClearTheWay { .. }
        | Edit::OntoThePlate { .. }
        | Edit::Copy { .. }
        | Edit::Array { .. } => apply_placing(document, edit, cancel),
        Edit::Orient { object, .. } => {
            let asked = OrientAsked::of(edit).ok_or(ApplyError::NoObject(object))?;
            apply_orient(document, object, &asked, cancel)
        }
        Edit::Lift { object, lift_mm } => lift(document, object, lift_mm, cancel),
        Edit::Move { object, .. }
        | Edit::Rotate { object, .. }
        | Edit::Scale { object, .. }
        | Edit::Mirror { object, .. } => apply_placement(document, object, edit, cancel),
        Edit::Delete { object } => delete(document, object),
        Edit::Duplicate { object, offset_mm } => duplicate(document, object, offset_mm),
    }
}

/// Moves, turns, sizes or mirrors object `id` as `edit` says; any other edit leaves it be.
fn apply_placement(
    document: &mut Document,
    id: ObjectId,
    edit: &Edit,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let (at, lift_mm, mesh) = (state.transform, state.lift_mm, Arc::clone(&meshes.source));
    let set_down = match *edit {
        Edit::Rotate { degrees, .. } => turned_to(at, &mesh, degrees),
        Edit::Scale { factors, .. } => {
            sized_to(at, &mesh, factors).ok_or(ApplyError::BadScale(id))?
        }
        _ => {
            return place(document, id, cancel, |transform, mesh| match *edit {
                Edit::Move { by_mm, .. } => Ok(moved(transform, by_mm)),
                Edit::Mirror { axis, .. } => Ok(mirrored(transform, mesh, axis)),
                _ => Ok(transform),
            });
        }
    };
    // Turned or sized, a model is set down off its raft, so its lift is taken without one.
    let off_raft = keeping_lift(set_down, &mesh, 0.0, lift_mm);
    stand_over_raft(document, id, off_raft, cancel)?;
    Ok(Applied {
        removed: Vec::new(),
        added: Vec::new(),
        report: Report::Placed,
    })
}

/// Stands object `id` `lift_mm` over its raft and keeps that as the lift asked for, as the
/// window's Lift row does; nought forgets it.
fn lift(
    document: &mut Document,
    id: ObjectId,
    lift_mm: Scalar,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let at = state.transform;
    let off_raft = lifted_to(at, &meshes.source, 0.0, lift_mm).unwrap_or(at);
    stand_over_raft(document, id, off_raft, cancel)?;
    document.set_lift(id, (lift_mm > 0.0).then_some(lift_mm));
    Ok(Applied {
        removed: Vec::new(),
        added: Vec::new(),
        report: Report::Placed,
    })
}

/// Sets the transform of `id` to what `to` makes of it and the object's own mesh.
fn place(
    document: &mut Document,
    id: ObjectId,
    cancel: Cancel<'_>,
    to: impl FnOnce(Transform, &Mesh) -> Result<Transform, ApplyError>,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let transform = to(state.transform, &meshes.source)?;
    stand_at(document, id, transform, cancel)?;
    Ok(Applied {
        removed: Vec::new(),
        added: Vec::new(),
        report: Report::Placed,
    })
}

fn apply_cut(
    document: &mut Document,
    id: ObjectId,
    asked: &CutAsked,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let hollow = hollow_of(&state.hollow, meshes);
    let model = CutModel {
        printed: meshes.printed().clone(),
        cuts: hollow.cut_bodies().cloned(),
        solid: meshes.shell.as_ref().map(|_| meshes.source.clone()),
        transform: state.transform,
    };
    let done = cut(&model, asked, id)?;
    let fit = done.joined.fit.clone();
    let pieces = pieces(done.joined, asked);
    let mended = pieces.iter().filter(|piece| piece.mended).count();
    let added = document.replace(id, pieces);
    Ok(Applied {
        removed: vec![id],
        added,
        report: Report::Cut {
            open_loops: done.open_loops,
            fit,
            unjoined: done.unjoined.map(|error| error.to_string()),
            mended,
        },
    })
}

#[cfg(test)]
mod tests;
