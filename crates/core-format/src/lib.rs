//! What every sliced-file format has in common: the job being printed, the traits a
//! writer implements, and the byte-level field writer they all serialise through.
//!
//! A concrete format lives in its own crate beside this one; see `format-goo`.

mod chitu;
mod crc;
mod de;
mod error;
mod exposure;
#[cfg(test)]
mod fixtures;
mod job;
mod png;
mod preview;
mod reader;
mod rgb15;
mod rle7;
mod ser;
mod timestamp;
mod writer;

pub use chitu::{
    CHITU_ANTI_ALIAS_CAP, CHITU_DISCLAIMER, CHITU_DISCLAIMER_BYTES, CHITU_RESIN_BYTES,
    CHITU_RESIN_TYPE, CHITU_SLICER_FLAGS, ChituLayer, ChituPeel, ChituTotals, chitu_keystream_xor,
    chitu_layer_crypt, chitu_layer_motion, chitu_second_stage_words, write_chitu_previews,
    write_chitu_resin,
};
pub use crc::Crc32;
pub use de::{MAX_ENTRY_BYTES, ReadSeek, Reads, read_entry};
pub use error::FormatError;
pub use exposure::{ExposurePlan, ExposureRange};
pub use job::PrintJob;
pub use png::{
    decode_colour, decode_cutout, decode_grey, encode_colour, encode_colour_alpha, encode_grey,
    png_shape,
};
pub use preview::{
    MAX_PREVIEW_PX, preview_in_range, read_png_preview, read_raw_preview, thumbnail_of_pixels,
};
pub use reader::{
    LayerEntry, MAX_PANEL_PX, OpenFile, SlicedFile, SlicedFileReader, layer_in_range,
    panel_in_range,
};
pub use rgb15::{
    PREVIEW_HEADER_BYTES, PREVIEW_SIZES_PX, decode_rgb15, encode_rgb15, read_rgb15_preview,
    rgb_of_rgb15, rgb15, write_preview,
};
pub use rle7::{Rle7Layer, decode_rle7};
pub use ser::{BufferedSink, Fields, ReadWriteSeek};
pub use writer::{
    LayerSink, SlicedFileWriter, WRITE_BUFFER_BYTES, check_by_layer, check_layer_pushed,
    check_layers_finished, check_whole_stack, flavour_of, validate,
};

// How an exposure follows the layer height is a property of the resin, so it lives with
// the resin profile; every writer scales through it.
pub use printer_profiles::exposure_for_mm;

// What a reader finds of the resin in a file is the resin's own tuning table, so a format
// crate states it in those types, through the bounds every importer of a resin shares.
pub use printer_profiles::{
    Buffer, LayerPeel, Mirror, PrinterTuning, Rests, SecondStage, WaitMode, Waits,
    stated_bottom_rests, stated_distance_mm, stated_pwm, stated_rests, stated_rests_by_block,
    stated_speed_mm_min, stated_wait_s,
};

// Runs are the format-neutral currency of a rasterised layer; they live in `core-raster`
// so every sliced-file format speaks the same ones.
pub use core_raster::Run;

// The plan is the shape of the stack a writer records; it lives in `core-slicer` because
// that is what cuts to it.
pub use core_slicer::LayerPlan;

// The thumbnail is rendered before a job starts and carried by it, so a format crate
// needs the type but not the renderer.
pub use core_thumbnail::{RGB15_BITS, RGB565_BITS, Rgb, Thumbnail, rgb_of_565, rgb565};
