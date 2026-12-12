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
    NoFootprint, Spread, Standing, footprint_of, footprints_of, make_room, spread, standing_rect,
    turn_to_fit, turned_by,
};
pub use combine::{Made, combined, combined_hollow};
pub use cut::{CutAsked, CutModel, axis_normal, cut, joinable_cut, pieces};
pub use document::{Document, ImportedModel};
pub use drain::{
    SearchAsked, channel_in, drains_proven, hole_near, holes_in_raft, plate_under, spaced_plugs,
};
pub use error::ApplyError;
pub use hollow::{
    CavityThrough, NoRoom, Rehollowed, blockers_along, rehollowed, settings_of, shell_from, shelled,
};
pub use label::{LabelAsked, Lettering, label_prisms, stamped};
pub use line_cut::{LineAsked, cut_along_line, joinable_line, line_pieces};
pub use orient::{
    Body, Ranked, kept_clear, lifted, orient_plan, placed_by, preset_of, supported_settings,
    vents_of,
};
pub use parts::{
    Beside, CutSeams, PartsAsked, PartsLoop, Seam, cut_into_parts, found_loops, joinable_parts,
    loops_between, loops_of, painted_at, parts_mesh, read_shape,
};
pub use piece::{Piece, Role};
pub use placement::{
    Footing, degrees_of, euler_degrees, lift_by, moved, onto_plate, sized_to, stood_turned,
    turned_to,
};
pub use plate_contents::mirrored;
pub use relief::{ReliefAsked, Relieved, press_picture, read_picture, relieved};
pub use repair::{HandMended, MendAsked, mended, repair_settings, repaired};
pub use room::{
    ArrayCells, Cleared, Placed, PlacingPlate, area_of, arrange_on, array_cells, array_on,
    astray_of, astray_on, beside_mm, clear_the_way, clear_the_way_on, copy_on, make_room_on,
    meeting_of, onto_the_plate, packing_of, place_by,
};
pub use split::{part_off_at, part_settings};
pub use supports::{standing_meshes, support_near};
