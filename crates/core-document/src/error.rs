use std::path::PathBuf;

use core_edit::ObjectId;
use core_geometry::{Scalar, Vec3};
use core_volume::VolumeError;
use thiserror::Error;

/// Why an edit was not carried out; the document is left as it was.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum ApplyError {
    /// An edit names an object the plate does not hold.
    #[error("no object {0} on the plate")]
    NoObject(ObjectId),
    /// A cut whose plane does not cross the object.
    #[error("the cut plane misses object {0}")]
    Missed(ObjectId),
    /// A plane cut square to a normal of no length or not a number, so no plane at all.
    #[error("the cut of object {0} is square to no direction")]
    NoDirection(ObjectId),
    /// A cut along a line that leaves nothing of the object on one side of it.
    #[error("the cut line misses object {0}")]
    LineMissed(ObjectId),
    /// A cut along a line that cannot be made from its points.
    #[error("the cut line on object {object} cannot cut: {why}")]
    BadLine {
        object: ObjectId,
        why: core_geometry::CutLineError,
    },
    /// A cut into parts that leaves the object one part: no loop was found, or none cut it.
    #[error("object {0} comes to one part: no loop cuts it")]
    NoParts(ObjectId),
    /// The object's drain holes cannot be taken out exactly, so its halves would lose them.
    #[error("the holes of object {0} cannot be taken out before it is cut")]
    Undrilled(ObjectId),
    /// A scale factor that is not finite and above zero.
    #[error("a scale for object {0} is not finite and above zero")]
    BadScale(ObjectId),
    /// A part-off at a point that is off the model, or on a body with no neck to cut at.
    #[error("object {0} has no neck to cut a part off at there")]
    NoNeck(ObjectId),
    /// A combination of fewer than two objects.
    #[error("a combination takes two objects or more")]
    TooFew,
    /// A combination that leaves no volume, as an intersection of objects that share none.
    #[error("the combination leaves nothing")]
    NothingLeft,
    /// An object the exact combination cannot read as a closed solid.
    #[error("object {0} is not a closed solid")]
    NotSolid(ObjectId),
    /// A label with no text, or only spaces, to write.
    #[error("there is no text to write")]
    BlankLabel,
    /// A label asked for where the object has no surface to write on.
    #[error("object {0} has no surface to write on there")]
    NoSurface(ObjectId),
    /// A point outside the object's box and `off_mm` from its surface, so off the object.
    #[error("the point {at_mm} is {off_mm:.0} mm away from object {object}")]
    OffModel {
        object: ObjectId,
        at_mm: Vec3,
        off_mm: Scalar,
    },
    /// A channel no part of which passes through the object.
    #[error("the channel does not reach object {0}")]
    ChannelMissed(ObjectId),
    /// A font that cannot be read; `path` is the file asked for, none for the bundled one.
    #[error("the font could not be read: {reason}")]
    BadFont {
        path: Option<PathBuf>,
        reason: String,
    },
    /// A face number past the last face of the object's mesh, counted from 0.
    #[error("object {object} has no face {number}")]
    NoSuchFace { object: ObjectId, number: usize },
    /// A shell number past the last shell of the object's mesh, counted from 1.
    #[error("object {object} has no shell {number}")]
    NoSuchShell { object: ObjectId, number: usize },
    /// Faces and shells dropped by hand that are all the object has.
    #[error("dropping those leaves nothing of object {0}")]
    NoFaceLeft(ObjectId),
    /// Two edges a bridge by hand cannot join, each by its two vertices; `reason` is the geometry's.
    #[error("object {object} cannot bridge the edges {edges:?}: {reason}")]
    NoBridge {
        object: ObjectId,
        edges: [[u32; 2]; 2],
        reason: String,
    },
    /// A relief picture that is missing or cannot be decoded.
    #[error("the picture {} could not be read: {reason}", path.display())]
    BadPicture { path: PathBuf, reason: String },
    /// A wall as thick as the model, leaving no room for a cavity.
    #[error("object {0} has no room for a cavity at that wall")]
    NoRoom(ObjectId),
    /// A drain point nearest an edge or corner, where its hole would sit half off the model.
    #[error("the point {at_mm} on object {object} is nearest an edge or corner, at {mouth_mm}")]
    OffAFace {
        object: ObjectId,
        at_mm: Vec3,
        /// Where the hole's mouth would be, in plate mm.
        mouth_mm: Vec3,
    },
    /// A drain search on an object with no cavity to drain.
    #[error("object {0} has no cavity to drain")]
    NoCavity(ObjectId),
    /// A hole into the raft asked of an object that stands on none.
    #[error("object {0} stands on no raft to drill")]
    NoRaft(ObjectId),
    /// Supports asked of an object on a plate with no support group to grow them by.
    #[error("the plate has no support group to grow the supports of object {0} by")]
    NoGroup(ObjectId),
    /// A merge point near no contact of the object's supports.
    #[error("no support of object {object} has a contact near {at_mm}")]
    NoSupportNear { object: ObjectId, at_mm: Vec3 },
    /// A merge whose points name one support, where a merge joins two or more.
    #[error("the points of the merge at {at_mm} name one support of object {object}")]
    OneSupportToMerge { object: ObjectId, at_mm: Vec3 },
    /// Supports the merge could not join into one tree.
    #[error("the supports of the merge at {at_mm} cannot be merged: {}", core_engine::merge_refusal(*why))]
    MergeRefused {
        object: ObjectId,
        at_mm: Vec3,
        why: core_supports::Refused,
    },
    /// An object with no surface, which stands nowhere on the plate to be arranged.
    #[error("object {0} has no footprint on the plate")]
    NoFootprint(ObjectId),
    /// A grid of copies of more columns or rows than [`core_edit::ranges::ARRAY_SIDE`] holds.
    #[error("a grid of {columns} by {rows} is past {} columns or rows", core_edit::ranges::ARRAY_SIDE.end())]
    GridTooLarge { columns: usize, rows: usize },
    /// An object whose transform cannot be inverted, so no plate point maps onto it.
    #[error("object {0} has a transform that cannot be inverted")]
    BadTransform(ObjectId),
    /// A support profile named that is neither one of the plate's groups nor a shipped preset.
    #[error("no shipped support profile is named {0:?}")]
    NoProfile(String),
    /// A printer the catalogue does not list, named by an orient to prove its poses on.
    #[error("no printer {0:?} in the catalogue")]
    NoPrinter(String),
    /// A resin the catalogue does not list, named by an orient to prove its poses with.
    #[error("no resin {0:?} in the catalogue")]
    NoResin(String),
    /// The shipped catalogue could not be read, so no machine is known to prove poses on.
    #[error("the printer catalogue could not be read: {0}")]
    BadCatalogue(String),
    /// An orient asked for a pose past the last the search found.
    #[error("object {object} has no pose {pick}: the search found {found}")]
    NoChoice {
        object: ObjectId,
        pick: usize,
        found: usize,
    },
    /// The run was stopped before it finished.
    #[error("the edit was cancelled")]
    Cancelled,
    /// A split, part-off, combination, repair or relief failed in the geometry; `reason` is the geometry's own message.
    #[error("the edit of object {object} failed: {reason}")]
    Failed { object: ObjectId, reason: String },
}

impl ApplyError {
    /// What a geometry run's `error` on `object` is to an edit: stopped, or failed with its reason.
    pub(crate) fn of_volume(object: ObjectId, error: VolumeError) -> Self {
        match error {
            VolumeError::Cancelled => Self::Cancelled,
            other => Self::Failed {
                object,
                reason: other.to_string(),
            },
        }
    }
}
