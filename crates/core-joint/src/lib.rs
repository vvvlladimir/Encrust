//! Pegs, magnets, rods, keys, rails and balls that join the two halves of a cut model back true, across a
//! plane or a curved seam.
//!
//! The cut face is drawn on a grid with its distance to the edge, fixings are spread over
//! each separate piece of it, sounded for depth either side, and built into the halves by
//! exact booleans; see `docs/design/joints.md`.

mod apart;
mod ball;
mod band;
mod distance;
mod dovetail;
mod error;
mod fit;
mod fixing;
mod join;
mod key;
mod nearby;
mod outline;
mod pegs;
mod probe;
mod seam;
mod section;
mod settings;
mod shapes;
mod site;
mod size;
mod spots;
mod worked;

pub use error::JointError;
pub use fit::{Change, Fit, Joinable, Most, Refusal, Shown, Spot};
pub use join::{
    CutJoined, Dowel, Halves, Joined, Planned, Work, cut_and_join, join, join_along, joinable,
    joinable_along,
};
pub use nearby::{Claim, MOST_REACH_MM, Nearby};
pub use seam::Seam;
pub use settings::{
    Ball, CLEARANCE_MM, Dovetail, Drift, FLANK_DEG, Frustum, GRIP_PCT, JointAsked, JointKind,
    Joints, Key, Magnets, Pegs, Profile, Rod, SWING_DEG, TAPER_DEG,
};
pub use size::Size;
pub use worked::{Reach, Workpiece, work_planned};
