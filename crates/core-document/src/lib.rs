//! The plate as one document with stable object ids, which every front end edits the same
//! way (ADR 0456, `docs/design/document.md`).

mod apply;
mod arrange;
mod combine;
mod cut;
mod document;
mod drain;
mod error;
#[cfg(test)]
mod fixtures;
mod hollow;
mod label;
mod line_cut;
mod orient;
mod parts;
mod piece;
mod placement;
mod plate_contents;
mod relief;
mod repair;
mod room;
mod split;
mod supports;
mod surface;

pub use apply::{Applied, PartJoint, Report, apply};
pub use arrange::{
    NoFootprint, Spread, Standing, footprints_taken, spread, standing_rect, turn_to_fit, turned_by,
};
pub use combine::{Made, combined, combined_hollow, raft_lift_under};
pub use cut::{CutAsked, CutModel, cut, joinable_cut, pieces};
pub use document::{Document, ImportedModel};
pub use drain::{
    PlugsLaidOut, PlugsPlate, SearchAsked, channel_in, drains_proven, hole_near, holes_in_raft,
    lay_plugs, plate_under, plugs_asked, plugs_holding, plugs_to_cut,
};
pub use error::ApplyError;
pub use hollow::{
    CavityThrough, NoRoom, Rehollowed, blockers_along, rehollowed, settings_of, shell_from, shelled,
};
pub use label::{LabelAsked, Lettering, label_prisms, stamped};
pub use line_cut::{LineAsked, cut_along_line, joinable_line, line_pieces};
pub use orient::{
    Body, Ranked, kept_clear, lifted, orient_plan, placed_by, plate_middle, preset_of,
    supported_settings, vents_of,
};
pub use parts::{
    Beside, CutSeams, PartsAsked, PartsLoop, Seam, cut_into_parts, found_loops, joinable_parts,
    loops_between, loops_of, painted_at, parts_mesh, read_shape,
};
pub use piece::{Piece, Role};
pub use placement::{
    Footing, degrees_of, euler_degrees, keeping_lift, lift_by, lifted_to, lowering_mm, moved,
    onto_plate, sized_to, stood_turned, turned_to,
};
pub use plate_contents::mirrored;
pub use relief::{ReliefAsked, Relieved, press_picture, read_picture, relieved};
pub use repair::{HandMended, MendAsked, mended, repair_settings, repaired};
pub use room::{
    Placed, PlacingPlate, area_of, arrange_on, array_on, clear_the_way_on, copy_on, landing_mm,
    make_room_on, meeting_of, onto_the_plate, place_by,
};
pub use split::{part_off_at, part_settings};
pub use supports::{Carried, StoodOnSupports, carry_supports, standing_meshes, support_near};
pub use surface::{all_near, nearest_on};
