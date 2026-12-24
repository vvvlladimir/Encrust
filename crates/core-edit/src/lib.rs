//! What is asked of a plate, as data: one [`Edit`] per action, carried out by
//! `core-document` (ADR 0456, `docs/design/document.md`).

mod bridge;
pub mod defaults;
mod edit;
mod normal;
mod parts;
pub mod ranges;
mod room;

pub use bridge::bridge_edges;
pub use core_engine::project::{Axis, Keep, ObjectId, PartsPrecision};
pub use core_geometry::{CutLine, LineShape, Plane, Vec3};
pub use core_joint::{Drift, JointAsked, JointKind, Joints, Profile};
/// How `Edit::Combine` joins its objects.
pub use core_volume::Boolean as Op;
pub use core_volume::{HoleKind, PLUG_GAP_MM};
pub use edit::{AUTO, Edit, OrientAim};
pub use parts::PartCuts;
pub use room::Room;
