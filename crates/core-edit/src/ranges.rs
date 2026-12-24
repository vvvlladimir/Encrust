//! The numbers a tool takes, from the least to the most: one home for the window's fields and
//! the command line's flags, so neither takes what the other refuses.

use std::ops::RangeInclusive;

use core_geometry::Scalar;
use core_volume::MIN_WALL_MM;

/// Millimetres of a hollow model's wall: from what the lattice can resolve to where there is
/// nothing left to hollow on anything that fits the machine.
pub const WALL_MM: RangeInclusive<Scalar> = MIN_WALL_MM..=15.0;
/// Millimetres a part is kept solid under: past fifty nothing on a plate is hollowed.
pub const SOLID_UNDER_MM: RangeInclusive<Scalar> = MIN_WALL_MM..=50.0;
/// Millimetres a blocker reaches past the wall.
pub const BLOCKER_REACH_MM: RangeInclusive<Scalar> = 0.5..=40.0;
/// Millimetres of one infill cell: under two its crossing holes are too narrow for resin to
/// run through, past forty there is one cell in the model.
pub const INFILL_CELL_MM: RangeInclusive<Scalar> = 2.0..=40.0;
/// The share of a cavity an infill fills: under a twentieth it holds nothing up, past half it
/// is a solid with a texture.
pub const INFILL_DENSITY: RangeInclusive<Scalar> = 0.05..=0.5;

/// Columns, or rows, of a grid of copies.
pub const ARRAY_SIDE: RangeInclusive<u32> = 1..=20;
/// The most copies of a model asked at once: as many as the largest grid lays.
pub const MOST_COPIES: u32 = 400;

/// Millimetres across a hole: under half the resin holds itself in by surface tension, past
/// twenty it is a window rather than a drain.
pub const HOLE_MM: RangeInclusive<Scalar> = 0.5..=20.0;
/// Millimetres a hole reaches in.
pub const HOLE_DEPTH_MM: RangeInclusive<Scalar> = 0.5..=50.0;
/// A hole's far end as a share of its mouth.
pub const HOLE_TAPER: RangeInclusive<Scalar> = 0.1..=1.0;
/// Millimetres a side a plug is narrower than its hole: past half it rattles.
pub const PLUG_GAP_MM: RangeInclusive<Scalar> = 0.0..=0.5;

/// Millimetres a capital stands: under one it is finer than resin holds, past a hundred one
/// letter is the model.
pub const LETTER_HEIGHT_MM: RangeInclusive<Scalar> = 1.0..=100.0;
/// Millimetres a label stands out or in: past ten it is a part of its own.
pub const LETTER_DEPTH_MM: RangeInclusive<Scalar> = 0.1..=10.0;

/// Millimetres a relief is pressed: past two it is a shape rather than a texture, and costs a
/// band that wide on every voxel.
pub const RELIEF_MM: RangeInclusive<Scalar> = -2.0..=2.0;
/// Millimetres of one tile of a picture: under one it is finer than the lattice can carry, past
/// two hundred it covers the plate.
pub const RELIEF_TILE_MM: RangeInclusive<Scalar> = 1.0..=200.0;
/// Pixels of blur: past twenty a picture read down to 1024 pixels has lost its pattern.
pub const RELIEF_SMOOTH_PX: RangeInclusive<Scalar> = 0.0..=20.0;
/// Degrees off the plate, or off straight up, a face is left as it is within.
pub const RELIEF_HOLD_DEG: RangeInclusive<Scalar> = 0.0..=90.0;

/// Millimetres a repair stitches a seam over: wider than one, it is a gap.
pub const SEAM_MM: RangeInclusive<Scalar> = 0.0..=1.0;
/// Square millimetres under which a repair drops a shell: past a hundred it is a part.
pub const SMALLEST_SHELL_MM2: RangeInclusive<Scalar> = 0.0..=100.0;

/// Millimetres a model is lifted off the plate.
pub const LIFT_MM: RangeInclusive<Scalar> = 0.0..=100.0;

/// Degrees an orient may turn a model from the way it stands: half a turn is any way at all.
pub const TILT_DEG: RangeInclusive<Scalar> = 0.0..=180.0;
