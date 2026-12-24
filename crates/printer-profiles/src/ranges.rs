//! The numbers a profile takes, from the least to the most: one home for the window's fields,
//! the command line's flags and the files. What one printer takes is its [`crate::PrinterLimits`].

use std::ops::RangeInclusive;

use crate::ProfileError;

pub mod support;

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
/// Millimetres of the slow stretch a buffer runs.
pub const BUFFER_HEIGHT_MM: RangeInclusive<f32> = 0.0..=20.0;
/// Millimetres a minute of a buffer's slow stretch.
pub const BUFFER_SPEED_MM_MIN: RangeInclusive<f32> = 1.0..=1200.0;
/// What a kilogram or a litre costs, in any currency.
pub const PRICE: RangeInclusive<f32> = 0.0..=1_000_000.0;
/// Grams a cubic centimetre: a resin is about water, and a filled one a few times it.
pub const DENSITY_G_CM3: RangeInclusive<f32> = 0.1..=20.0;
/// Millimetres light goes into the resin before it fades to a third, its working curve's `Dp`.
pub const PENETRATION_MM: RangeInclusive<f32> = 0.01..=10.0;
/// Percent the geometry is scaled by against shrinkage.
pub const SHRINK_PCT: RangeInclusive<f32> = 50.0..=200.0;
/// Millimetres a wall is moved by against a print that comes out wide or narrow.
pub const OFFSET_MM: RangeInclusive<f32> = -10.0..=10.0;
/// Seconds a layer takes beyond what the settings account for.
pub const LAYER_TIME_S: RangeInclusive<f32> = -600.0..=600.0;
/// Millimetres of a build volume, along any axis.
pub const VOLUME_MM: RangeInclusive<f32> = 0.1..=1000.0;
/// Millimetres of a panel's lit area, along either axis.
pub const LIT_MM: RangeInclusive<f32> = 0.01..=1000.0;
/// Pixels of a panel along either axis: a sliced file states them in sixteen bits.
pub const PANEL_PX: RangeInclusive<u32> = 1..=65_535;

/// One number of a file, by the key it is stated under, and the range it is held to.
pub(crate) type Held = (&'static str, f32, RangeInclusive<f32>);

/// A count held to `range` as any other number is.
pub(crate) fn count(field: &'static str, value: u32, range: &RangeInclusive<u32>) -> Held {
    (
        field,
        value as f32,
        *range.start() as f32..=*range.end() as f32,
    )
}

/// Refuses the first of `fields` outside its range, or that is no number.
pub(crate) fn hold(fields: impl IntoIterator<Item = Held>) -> Result<(), ProfileError> {
    let outside = (fields.into_iter()).find(|(_, value, range)| !range.contains(value));
    match outside {
        Some((field, value, range)) => Err(ProfileError::OutOfRange {
            field,
            value,
            low: *range.start(),
            high: *range.end(),
        }),
        None => Ok(()),
    }
}
