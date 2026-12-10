use std::ops::RangeInclusive;

use core_csg::CsgError;
use core_geometry::Scalar;
use thiserror::Error;

/// Why a cut's halves could not be joined.
#[derive(Debug, Clone, PartialEq, Error)]
pub enum JointError {
    /// A size the kind asked for is not a length it can be built at; the name says which.
    #[error("the {what} must be a positive length, got {value_mm} mm")]
    BadSize {
        what: &'static str,
        value_mm: Scalar,
    },

    /// An angle or a share of the kind asked for is past what it can be built at.
    #[error("the {what} must be from {} to {}, got {value}", range.start(), range.end())]
    OutOfRange {
        what: &'static str,
        value: Scalar,
        range: RangeInclusive<Scalar>,
    },

    /// A frustum comes to a point below its height; `most_mm` is how tall its angle lets it be.
    #[error("the cone comes to a point: at this angle it is at most {most_mm:.2} mm tall")]
    NoTip { most_mm: Scalar },

    /// A ball's cup is wider at its lip than the ball, so nothing holds it; `least_pct` is the
    /// grip that would.
    #[error(
        "the cup does not hold the ball: at this clearance its grip is at least {least_pct:.0} %"
    )]
    NoGrip { least_pct: Scalar },

    /// A seam the halves do not pull straight apart from along one line, so no two fixings
    /// would go in the same way.
    #[error("the seam does not come apart along one direction")]
    NotRelief,

    /// Halves that meet on their way apart along the seam's normal, so a joint going in that
    /// way could never be pushed home.
    #[error(
        "the halves cannot be pushed together in the joint's direction: the model is in the way"
    )]
    Blocked,

    /// A dovetail asked of a curved seam, which the halves cannot slide along.
    #[error("a dovetail joins only a flat cut")]
    NotFlat,

    /// An addition on a seam has no material to attach to on its side of the cut.
    #[error("a fixing could not be attached to a part")]
    Detached,

    /// A half, or the model it was cut from, is not a solid the boolean can read, or the
    /// boolean failed on it.
    #[error("the joint could not be built into the halves: {0}")]
    Boolean(#[from] CsgError),
}
