//! Turning a mesh into a stack of closed 2D contours.

mod adaptive;
mod area;
mod bins;
mod contour;
mod engine;
mod error;
mod join;
mod layer;
mod offset;
mod plan;
mod plane;
mod settings;
mod sliced;
mod solid;
mod stitch;
mod windows;

pub use adaptive::{AdaptiveSettings, plan as adaptive_plan, plan_under as adaptive_plan_under};
pub use area::{covered_area, covered_pieces};
pub use contour::{Contour, Winding};
pub use engine::{PlaneSliceEngine, SliceEngine, layer_heights, layer_heights_under};
pub use error::SliceError;
pub use layer::Layer;
pub use offset::offset_contours;
pub use plan::LayerPlan;
pub use settings::{MAX_LAYERS, ONE_SAMPLE, SliceSettings, check_stack};
pub use sliced::Sliced;
pub use solid::{Repeated, Solid, Source};
pub use windows::{WINDOW_LAYERS, Windows};
