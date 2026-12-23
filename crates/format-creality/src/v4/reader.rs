use core_format::{
    Buffer, FormatError, LayerEntry, OpenFile, PrinterTuning, ReadSeek, Reads, SlicedFile,
    SlicedFileReader, layer_in_range, panel_in_range, read_rgb15_preview, stated_distance_mm,
    stated_speed_mm_min, stated_wait_s,
};
use core_raster::Run;

use crate::family::MAGIC;

use super::blocks::{LAYER_BLOCK_BYTES, LAYER_ROW_BYTES, VERSION};
use super::codec::LayerCodec;
use super::stated::{Header, read_stated};

/// Reads the Creality `.cxdlp` at version 4. Layout is in `docs/formats/creality.md`.
#[derive(Debug, Default, Clone, Copy)]
pub struct CxdlpV4Reader;

impl SlicedFileReader for CxdlpV4Reader {
    type Open<S: ReadSeek> = OpenCxdlpV4<S>;

    fn extension(&self) -> &'static str {
        "cxdlp"
    }

    fn open<S: ReadSeek>(&self, source: S) -> Result<Self::Open<S>, FormatError> {
        let mut reads = Reads::new(source);
        let end = reads.length()?;

        let version = read_magic(&mut reads)?;

        let machine = read_text(&mut reads)?;
        let width_px = u32::from(reads.u16_le()?);
        let height_px = u32::from(reads.u16_le()?);
        let pixel_count = panel_in_range(width_px, height_px)?;
        let display_mm = (reads.f32_le()?, reads.f32_le()?);
        reads.skip(4)?;
        reads.skip(4)?;
        let layer_height_mm = reads.f32_le()?;
        let bottom_layers = reads.u32_le()?;
        reads.skip(4)?;
        let table = u64::from(reads.u32_le()?);
        let layer_count = reads.u32_le()?;
        let large_preview = u64::from(reads.u32_le()?);
        let print_time_s = reads.u32_le()?;
        reads.skip(4)?;
        let print_parameters = u64::from(reads.u32_le()?);

        // A layer covered by the format's cipher would decode to noise, so a file that
        // names a key is refused rather than read wrongly; see docs/formats/creality.md.
        reads.skip(4 + 4)?;
        let light_pwm = [reads.u16_le()?, reads.u16_le()?];
        let key = reads.u32_le()?;
        if key != 0 {
            return Err(FormatError::Encoding {
                what: "the layer data",
                reason: format!("it is encrypted under key {key}"),
            });
        }

        let slicer_info = u64::from(reads.u32_le()?);

        reads.seek_to(print_parameters)?;
        let PrintParameters {
            volume_ml,
            exposure_s,
            bottom_exposure_s,
            stated,
        } = read_print_parameters(&mut reads)?;

        let layers = read_table(&mut reads, table, layer_count, end)?;
        let header = Header {
            stated,
            light_pwm,
            slicer_info,
            bottom_layers,
        };
        let stated = read_stated(&mut reads, &header, &layers)?;
        let preview = read_rgb15_preview(&mut reads, large_preview).ok();
        let codec = machine
            .as_deref()
            .map_or(LayerCodec::WholeImage, LayerCodec::of_model);

        Ok(OpenCxdlpV4 {
            reads,
            pixel_count,
            codec,
            facts: SlicedFile {
                format: "cxdlp",
                version: Some(version),
                machine,
                slicer: None,
                resin: None,
                width_px,
                height_px,
                display_mm: Some(display_mm),
                layer_height_mm,
                exposure_s,
                bottom_exposure_s,
                bottom_layers,
                print_time_s: Some(print_time_s),
                volume_mm3: Some(volume_ml * 1000.0),
                grey_steps: codec.grey_steps(),
                stated,
                layers,
                preview,
            },
        })
    }
}

/// The magic and the revision behind it, refusing a file that is not this one.
fn read_magic<S: ReadSeek>(reads: &mut Reads<S>) -> Result<u32, FormatError> {
    let magic_bytes = reads.u32_be()?;
    if magic_bytes as usize != MAGIC.len() {
        return Err(FormatError::NotThisFormat {
            format: "cxdlp",
            found: magic_bytes,
        });
    }
    let magic = reads.bytes(MAGIC.len())?;
    if !magic.starts_with(b"CXSW3D") {
        return Err(FormatError::NotThisFormat {
            format: "cxdlp",
            found: u32::from_be_bytes([magic[0], magic[1], magic[2], magic[3]]),
        });
    }

    let version = u32::from(reads.u16_be()?);
    if version != u32::from(VERSION) {
        return Err(FormatError::UnsupportedVersion {
            format: "cxdlp",
            version,
        });
    }
    Ok(version)
}

/// What the reader takes from the print parameters block.
struct PrintParameters {
    volume_ml: f32,
    exposure_s: f32,
    bottom_exposure_s: f32,
    /// The buffer, and the motion and light-off delays of every layer.
    stated: PrinterTuning,
}

/// Reads the print parameters block, the cursor at its start; see docs/formats/creality.md.
fn read_print_parameters<S: ReadSeek>(
    reads: &mut Reads<S>,
) -> Result<PrintParameters, FormatError> {
    let mut motion = [0.0; 5];
    for value in &mut motion {
        *value = reads.f32_le()?;
    }
    let [
        bottom_lift,
        bottom_lift_speed,
        lift,
        lift_speed,
        retract_speed,
    ] = motion;
    let volume_ml = reads.f32_le()?;
    reads.skip(4 * 2)?;
    let bottom_light_off_s = reads.f32_le()?;
    let light_off_s = reads.f32_le()?;
    reads.skip(4)?;
    let exposure_s = reads.f32_le()?;
    let bottom_exposure_s = reads.f32_le()?;
    let buffer = Buffer {
        height_mm: reads.f32_le()?,
        speed_mm_min: reads.f32_le()?,
        light_off_delay_s: reads.f32_le()?,
        enabled: reads.u32_le()? != 0,
    };
    Ok(PrintParameters {
        volume_ml,
        exposure_s,
        bottom_exposure_s,
        stated: PrinterTuning {
            bottom_lift_distance_mm: stated_distance_mm(bottom_lift),
            bottom_lift_speed_mm_min: stated_speed_mm_min(bottom_lift_speed),
            lift_distance_mm: stated_distance_mm(lift),
            retract_distance_mm: stated_distance_mm(lift),
            lift_speed_mm_min: stated_speed_mm_min(lift_speed),
            retract_speed_mm_min: stated_speed_mm_min(retract_speed),
            bottom_light_off_delay_s: stated_wait_s(bottom_light_off_s),
            light_off_delay_s: stated_wait_s(light_off_s),
            buffer: Some(buffer),
            ..PrinterTuning::default()
        },
    })
}

/// The layer table, where a row addresses the motion block the data follows.
fn read_table<S: ReadSeek>(
    reads: &mut Reads<S>,
    table: u64,
    layer_count: u32,
    end: u64,
) -> Result<Vec<LayerEntry>, FormatError> {
    let claimed = reads.claim("layer table rows", u64::from(layer_count), LAYER_ROW_BYTES)?;
    let mut layers = Vec::with_capacity(claimed);
    for index in 0..layer_count {
        reads.seek_to(table + u64::from(index) * LAYER_ROW_BYTES)?;
        let z_mm = reads.f32_le()?;
        let exposure_s = reads.f32_le()?;
        reads.skip(4)?;
        let address = u64::from(reads.u32_le()?);
        let size = reads.u32_le()?;

        if size < LAYER_BLOCK_BYTES {
            return Err(FormatError::Missing {
                what: format!("layer {index}'s motion block"),
            });
        }
        let offset = address + u64::from(LAYER_BLOCK_BYTES);
        let size = size - LAYER_BLOCK_BYTES;
        if offset + u64::from(size) > end {
            return Err(FormatError::AddressPastEnd { offset, end });
        }
        layers.push(LayerEntry {
            z_mm,
            exposure_s,
            offset,
            size,
        });
    }
    Ok(layers)
}

/// A length-prefixed, nul-terminated string, counted big-endian as in version 3.
fn read_text<S: ReadSeek>(reads: &mut Reads<S>) -> Result<Option<String>, FormatError> {
    let length = reads.u32_be()?;
    if length == 0 {
        return Ok(None);
    }
    let bytes = reads.bytes(length as usize)?;
    let text = String::from_utf8_lossy(&bytes[..bytes.len() - 1]).into_owned();
    Ok(Some(text).filter(|text| !text.is_empty()))
}

/// A version 4 `.cxdlp` with its tables read and its layers still in it.
pub struct OpenCxdlpV4<S> {
    reads: Reads<S>,
    pixel_count: u32,
    codec: LayerCodec,
    facts: SlicedFile,
}

impl<S: ReadSeek> OpenFile for OpenCxdlpV4<S> {
    fn facts(&self) -> &SlicedFile {
        &self.facts
    }

    fn layer(&mut self, index: u32) -> Result<Vec<Run>, FormatError> {
        layer_in_range(index, self.facts.layer_count())?;
        let entry = self.facts.layers[index as usize];
        self.reads.seek_to(entry.offset)?;
        let data = self.reads.bytes(entry.size as usize)?;
        self.codec
            .decode(&data, self.facts.width_px, self.pixel_count)
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn something_that_is_not_one_of_these_is_refused() {
        let mut source = Cursor::new(vec![0x42; 256]);
        let err = CxdlpV4Reader
            .open(&mut source)
            .err()
            .expect("nothing but a cxdlp is read as one");
        assert!(matches!(
            err,
            FormatError::NotThisFormat {
                format: "cxdlp",
                ..
            }
        ));
    }

    #[test]
    fn version_three_is_not_this_readers_file() {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&(MAGIC.len() as u32).to_be_bytes());
        bytes.extend_from_slice(MAGIC);
        bytes.extend_from_slice(&3u16.to_be_bytes());
        let mut source = Cursor::new(bytes);
        let err = CxdlpV4Reader
            .open(&mut source)
            .err()
            .expect("version 3 is read by the other reader");
        assert!(matches!(
            err,
            FormatError::UnsupportedVersion {
                format: "cxdlp",
                version: 3
            }
        ));
    }
}
