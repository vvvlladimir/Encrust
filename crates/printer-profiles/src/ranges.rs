//! The numbers a resin takes, from the least to the most: one home for the window's fields and
//! the command line's flags. What one printer takes of them is its [`crate::PrinterLimits`].

use std::ops::RangeInclusive;

/// Millimetres of one layer: ten microns is the finest an MSLA panel is worth slicing in, and
/// above a millimetre no resin cures through.
pub const LAYER_HEIGHT_MM: RangeInclusive<f32> = 0.01..=1.0;
/// Seconds a normal layer is lit.
pub const EXPOSURE_S: RangeInclusive<f32> = 0.05..=300.0;
/// Seconds a bottom layer is lit.
pub const BOTTOM_EXPOSURE_S: RangeInclusive<f32> = 0.05..=600.0;
/// Bottom layers, and layers the exposure steps down over: past two hundred the print is one.
pub const BLOCK_LAYERS: RangeInclusive<u32> = 0..=200;
/// Seconds of one rest, or of the light held off, between layers.
pub const REST_S: RangeInclusive<f32> = 0.0..=60.0;
/// Millimetres of one lift or retract.
pub const LIFT_MM: RangeInclusive<f32> = 0.0..=100.0;
/// Millimetres a minute of one lift or retract.
pub const SPEED_MM_MIN: RangeInclusive<f32> = 1.0..=1000.0;
/// Grams a cubic centimetre: a resin is about water, and a filled one a few times it.
pub const DENSITY_G_CM3: RangeInclusive<f32> = 0.1..=20.0;
