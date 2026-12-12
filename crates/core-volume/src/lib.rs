//! A sparse narrow-band signed distance field over a mesh, the CSG operators that combine
//! fields, and marching cubes back to a mesh.
//!
//! The field is the one engine behind hollowing, infill, drain holes and cuts; see
//! `docs/design/volume.md`, and `docs/design/hollowing.md` for what is built on it.

mod boolean;
mod build;
mod cancel;
mod combined_shell;
mod csg;
mod drain;
mod drilled;
mod error;
mod extract;
#[cfg(test)]
mod fixtures;
mod grid;
mod hollow;
mod infill;
mod keep_solid;
mod mend;
mod model;
mod model_read;
mod parts;
mod plug;
mod relief;
mod repair;
mod resin;
mod resurface;
mod scatter;
mod sdf;
mod shells;
mod sign;
mod stack;
mod sweep;

pub use boolean::{Boolean, Combined, combine, combine_exact, combine_exact_toward};
pub use build::{FieldSettings, build};
pub use cancel::{Cancel, Progress, Step};
pub use combined_shell::{Operand, Outside, combined_shell};
pub use core_csg::CsgError;
pub use csg::{difference, intersection, offset, shell, union};
pub use drain::{
    CHANNEL_DIAMETER_MM, CUT_WEIGHT, Channel, DrainHole, HoleKind, HoleShape, HoleSize, Leg,
    MOUTH_LIFT_MM, Toward, channel_under, drill, drilled_out, hole_at, holes_out, lift_for, pierce,
    turn_in_model,
};
pub use drilled::{Drilled, drilled, drilled_pieces, drilled_reached};
pub use error::VolumeError;
pub use extract::extract;
pub use grid::{TILE, VoxelGrid};
pub use hollow::{
    Blocker, CavityField, HollowMode, HollowSettings, Hollowed, MIN_WALL_MM, carve, cavity_field,
    hollow, hollow_at_scale, lattice_mm, plate_down, sleeves,
};
pub use infill::{InfillPattern, InfillSettings};
pub use keep_solid::{
    BLOCKER_REACH_MM, BlockerSize, across_mm, blocker_under, fitted_blocker, rod_on, walled_by,
};
pub use model::{ModelHollow, PENDING_MARKER_MM, Shell, blocker_markers, markers};
pub use model_read::ModelRead;
pub use parts::{
    LineCut, LinePreview, PartSettings, PartedOff, Parts, WalkedLine, cut_along, part_off, parts,
    preview_along, walked_along,
};
pub use plug::{
    PLUG_GAP_MM, PLUG_SPACING_MM, PlugSource, Plugs, laid_beside, plug_wall_mm, plugs, plugs_kept,
    plugs_of_some,
};
pub use relief::{
    AngleMask, Relief, ReliefBasis, ReliefSettings, Tiling, prepared, press, press_painted,
    press_painted_tiled, press_reusing, press_tiled, press_tiled_reusing,
};
pub use repair::{RepairMethod, RepairSettings, Repaired, repair, wrap};
pub use resin::{
    MIN_SAVED_MM3, MIN_SAVED_SHARE, holds_resin, hollowing_saves_mm3, placed_volume_and_area,
    raw_saving_mm3,
};
pub use resurface::{Resurfacing, kept_under};
pub use sdf::Sdf;
pub use sign::SignMode;
pub use stack::{Panel, StackField};
