//! Pins, dowels, magnets and keys that join the two halves of a cut model back true, across a
//! plane or a curved seam.
//!
//! The cut face is drawn on a grid with its distance to the edge, fixings are spread over
//! each separate piece of it, sounded for depth either side, and built into the halves by
//! exact booleans; see `docs/design/joints.md`.

mod band;
mod distance;
mod error;
mod fit;
mod fixing;
mod join;
mod key;
mod pegs;
mod probe;
mod seam;
mod section;
mod settings;
mod shapes;
mod size;
mod spots;

pub use error::JointError;
pub use fit::{Change, Fit, Joinable, Most, Shown};
pub use join::{
    CutJoined, Dowel, Halves, Joined, cut_and_join, join, join_along, joinable, joinable_along,
};
pub use seam::Seam;
pub use settings::{JointAsked, JointKind, Joints, Key, Magnets, Pegs};
pub use size::Size;
