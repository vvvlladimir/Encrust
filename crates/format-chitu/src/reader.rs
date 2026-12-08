use core_format::{
    ChituPeel, FormatError, LayerEntry, OpenFile, PrinterTuning, ReadSeek, Reads, SlicedFile,
    SlicedFileReader, layer_in_range, panel_in_range, read_rgb15_preview, stated_pwm, stated_rests,
    stated_rests_by_block, stated_speed_mm_min, stated_wait_s,
};
use core_raster::Run;

use crate::cbddlp::CbddlpFlavour;
use crate::layer::{LAYER_DEF_BYTES, LAYER_DEF_EX_BYTES};
use crate::rle1;

/// The magics of the family, and what each says the layers are coded as.
const MAGIC_CBDDLP: u32 = 0x12FD_0019;
const MAGIC_CTB: u32 = 0x12FD_0086;
const MAGIC_CTB_V4: u32 = 0x12FD_0106;

/// Fields of the header, by their offset. The whole list is in `docs/formats/chitu.md`.
const LAYER_HEIGHT: u64 = 0x20;
const RESOLUTION: u64 = 0x34;
const LARGE_PREVIEW: u64 = 0x3C;
const LAYER_TABLE: u64 = 0x40;
const PRINT_TIME: u64 = 0x4C;
const PRINT_PARAMETERS: u64 = 0x54;
const GREY_PASSES: u64 = 0x5C;
const ENCRYPTION_KEY: u64 = 0x64;
const SLICER_INFO: u64 = 0x68;

/// Which container a magic names, which is what decides the layer codec.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Family {
    /// `.cbddlp` and `.photon`: one bit a pixel, one pass per grey step.
    Cbddlp,
    /// `.ctb`: seven bits a pixel in one pass.
    Ctb,
}

impl Family {
    /// The container a file's leading magic names.
    fn of_magic(magic: u32) -> Result<Self, FormatError> {
        match magic {
            MAGIC_CBDDLP => Ok(Self::Cbddlp),
            MAGIC_CTB | MAGIC_CTB_V4 => Ok(Self::Ctb),
            found => Err(FormatError::NotThisFormat {
                format: "ctb",
                found,
            }),
        }
    }

    /// The passes a layer is read in, of the `stated` ones the header gives.
    fn passes(self, stated: u32) -> Result<u32, FormatError> {
        // A `.cbddlp` holds one row per pass per layer, laid out pass-major, so the table
        // is that many times longer than the stack; see docs/formats/chitu.md.
        let passes = match self {
            Self::Cbddlp => stated,
            Self::Ctb => 1,
        };
        if passes > rle1::GREY_PASSES {
            return Err(FormatError::Encoding {
                what: "the layer passes",
                reason: format!(
                    "the header states {passes}, more than the {} the codec carries",
                    rle1::GREY_PASSES
                ),
            });
        }
        Ok(passes)
    }
}

/// Reads the Chitu container family. Layout is in `docs/formats/chitu.md`.
#[derive(Debug, Default, Clone, Copy)]
pub struct ChituReader {
    /// Which name the older container was opened under, which is all that tells a
    /// `.cbddlp` from a `.photon`: the bytes are the same either way.
    pub flavour: CbddlpFlavour,
}

impl ChituReader {
    pub fn new(flavour: CbddlpFlavour) -> Self {
        Self { flavour }
    }
}

impl SlicedFileReader for ChituReader {
    type Open<S: ReadSeek> = OpenChitu<S>;

    fn extension(&self) -> &'static str {
        "ctb"
    }

    fn open<S: ReadSeek>(&self, source: S) -> Result<Self::Open<S>, FormatError> {
        let mut reads = Reads::new(source);

        let family = Family::of_magic(reads.u32_le()?)?;
        let version = reads.u32_le()?;
        // The bed's X and Y, which every writer of the family fills with the panel's size.
        let bed = (reads.f32_le()?, reads.f32_le()?);
        let display_mm = (bed.0 > 0.0 && bed.1 > 0.0).then_some(bed);

        reads.seek_to(LAYER_HEIGHT)?;
        let layer_height_mm = reads.f32_le()?;
        let exposure_s = reads.f32_le()?;
        let bottom_exposure_s = reads.f32_le()?;
        reads.skip(4)?;
        let bottom_layers = reads.u32_le()?;

        reads.seek_to(RESOLUTION)?;
        let width_px = reads.u32_le()?;
        let height_px = reads.u32_le()?;
        let pixel_count = panel_in_range(width_px, height_px)?;

        reads.seek_to(LARGE_PREVIEW)?;
        let large_preview = u64::from(reads.u32_le()?);
        reads.seek_to(LAYER_TABLE)?;
        let table = u64::from(reads.u32_le()?);
        let layer_count = reads.u32_le()?;

        reads.seek_to(PRINT_TIME)?;
        let print_time_s = reads.u32_le()?;

        reads.seek_to(GREY_PASSES)?;
        let passes = reads.u32_le()?.max(1);
        let light_pwm = stated_pwm(reads.u16_le()?);
        let bottom_light_pwm = stated_pwm(reads.u16_le()?);

        // Other writers cover a `.ctb`'s runs with a cipher keyed here, so a
        // reader that ignored it would decode noise; see docs/formats/chitu.md.
        reads.seek_to(ENCRYPTION_KEY)?;
        let key = reads.u32_le()?;

        let (volume_mm3, peel) = read_print_parameters(&mut reads)?;
        let machine = read_machine_name(&mut reads, family)?;
        let stated = PrinterTuning {
            light_pwm,
            bottom_light_pwm,
            ..read_slicer_info(&mut reads, peel)?
        };

        let passes = family.passes(passes)?;
        let rows = read_table(&mut reads, table, layer_count, passes)?;
        let stated = with_bottom_rests(&mut reads, stated, table, &rows, bottom_layers)?;
        let preview = read_rgb15_preview(&mut reads, large_preview).ok();

        Ok(OpenChitu {
            reads,
            facts: SlicedFile {
                format: match family {
                    Family::Cbddlp => self.flavour.extension(),
                    Family::Ctb => "ctb",
                },
                version: Some(version),
                machine,
                slicer: None,
                resin: None,
                width_px,
                height_px,
                display_mm,
                layer_height_mm,
                exposure_s,
                bottom_exposure_s,
                bottom_layers,
                print_time_s: Some(print_time_s),
                volume_mm3: Some(volume_mm3),
                grey_steps: match family {
                    Family::Cbddlp => (passes + 1) as u16,
                    Family::Ctb => 128,
                },
                stated,
                layers: rows.iter().take(layer_count as usize).copied().collect(),
                preview,
            },
            family,
            passes,
            key,
            rows,
            pixel_count,
        })
    }
}

/// The resin volume, which the print parameters block states in millilitres, and the peel
/// and light-off delays it states beside it.
fn read_print_parameters<S: ReadSeek>(
    reads: &mut Reads<S>,
) -> Result<(f32, PrintParameters), FormatError> {
    reads.seek_to(PRINT_PARAMETERS)?;
    let at = u64::from(reads.u32_le()?);
    if at == 0 {
        return Ok((0.0, PrintParameters::default()));
    }
    reads.seek_to(at)?;
    let mut block = [0.0; 10];
    for value in &mut block {
        *value = reads.f32_le()?;
    }
    let [
        bottom_lift,
        bottom_lift_speed,
        lift,
        lift_speed,
        retract_speed,
        volume_ml,
        _,
        _,
        bottom_light_off,
        light_off,
    ] = block;
    let peel = ChituPeel {
        bottom_lift_total_mm: bottom_lift,
        lift_total_mm: lift,
        ..ChituPeel::default()
    };
    let tuning = PrinterTuning {
        bottom_lift_speed_mm_min: stated_speed_mm_min(bottom_lift_speed),
        lift_speed_mm_min: stated_speed_mm_min(lift_speed),
        retract_speed_mm_min: stated_speed_mm_min(retract_speed),
        light_off_delay_s: stated_wait_s(light_off),
        bottom_light_off_delay_s: stated_wait_s(bottom_light_off),
        ..peel.stated()
    };
    Ok((volume_ml * 1000.0, PrintParameters { tuning, peel }))
}

/// What the print parameters block states: the tuning it holds alone, and the summed climbs
/// a second stage from the slicer info is split off.
#[derive(Default)]
struct PrintParameters {
    tuning: PrinterTuning,
    peel: ChituPeel,
}

/// What the `.ctb` slicer info block and the parameters it points at add to the print
/// parameters: the second stage, the transition, the rests and the bottom retract speed. A
/// file without the block adds none.
fn read_slicer_info<S: ReadSeek>(
    reads: &mut Reads<S>,
    parameters: PrintParameters,
) -> Result<PrinterTuning, FormatError> {
    let PrintParameters { tuning, mut peel } = parameters;
    reads.seek_to(SLICER_INFO)?;
    let at = u64::from(reads.u32_le()?);
    let size = reads.u32_le()?;
    if at == 0 || size == 0 {
        return Ok(tuning);
    }
    reads.seek_to(at)?;
    for value in &mut peel.second_stage {
        *value = reads.f32_le()?;
    }
    reads.seek_to(at + 0x3C)?;
    let transition_layers = u16::try_from(reads.u32_le()?).ok();
    let parameters_at = u64::from(reads.u32_le()?);
    let mut tuning = PrinterTuning {
        transition_layers,
        ..tuning
    };
    if parameters_at != 0 {
        reads.seek_to(parameters_at)?;
        tuning.bottom_retract_speed_mm_min = stated_speed_mm_min(reads.f32_le()?);
        let stage_bottom_retract_speed = reads.f32_le()?;
        reads.seek_to(parameters_at + 0x18)?;
        let after_retract_s = reads.f32_le()?;
        let after_lift_s = reads.f32_le()?;
        let before_lift_s = reads.f32_le()?;
        tuning.waits = stated_rests(before_lift_s, after_lift_s, after_retract_s);
        peel.bottom_retract = [reads.f32_le()?, stage_bottom_retract_speed];
    }
    let split = peel.stated();
    Ok(PrinterTuning {
        bottom_lift_distance_mm: split.bottom_lift_distance_mm,
        lift_distance_mm: split.lift_distance_mm,
        retract_distance_mm: split.retract_distance_mm,
        second_stage: split.second_stage,
        ..tuning
    })
}

/// The machine name, which only the `.ctb` slicer info block carries and which it addresses
/// separately from itself.
fn read_machine_name<S: ReadSeek>(
    reads: &mut Reads<S>,
    family: Family,
) -> Result<Option<String>, FormatError> {
    if family != Family::Ctb {
        return Ok(None);
    }
    reads.seek_to(SLICER_INFO)?;
    let at = u64::from(reads.u32_le()?);
    if at == 0 {
        return Ok(None);
    }
    reads.seek_to(at + 0x1C)?;
    let name_at = u64::from(reads.u32_le()?);
    let length = reads.u32_le()? as usize;
    if name_at == 0 || length == 0 {
        return Ok(None);
    }
    reads.seek_to(name_at)?;
    Ok(Some(reads.text(length)?))
}

/// Every row of the layer table, which is how a reader reaches a layer at all.
fn read_table<S: ReadSeek>(
    reads: &mut Reads<S>,
    table: u64,
    layer_count: u32,
    passes: u32,
) -> Result<Vec<LayerEntry>, FormatError> {
    let rows = u64::from(layer_count) * u64::from(passes);
    let mut entries = Vec::with_capacity(reads.claim("layer table rows", rows, LAYER_DEF_BYTES)?);

    for row in 0..rows {
        reads.seek_to(table + row * LAYER_DEF_BYTES)?;
        let z_mm = reads.f32_le()?;
        let exposure_s = reads.f32_le()?;
        reads.skip(4)?;
        let offset = u64::from(reads.u32_le()?);
        let size = reads.u32_le()?;
        entries.push(LayerEntry {
            z_mm,
            exposure_s,
            offset,
            size,
        });
    }
    Ok(entries)
}

/// `stated` with the bottom block's rests, where its first layer states its own.
fn with_bottom_rests<S: ReadSeek>(
    reads: &mut Reads<S>,
    mut stated: PrinterTuning,
    table: u64,
    rows: &[LayerEntry],
    bottom_layers: u32,
) -> Result<PrinterTuning, FormatError> {
    if bottom_layers > 0
        && let (Some(waits), Some(first)) = (stated.waits, rows.first())
        && let Some(bottom_s) = read_layer_rests(reads, table, first.offset)?
    {
        stated.waits = stated_rests_by_block(bottom_s, waits.rests_s()).or(Some(waits));
    }
    Ok(stated)
}

/// The rests the first layer's extended block states, which is where a `.ctb` keeps the
/// bottom block's own; `None` where the table row says the layer has no such block.
fn read_layer_rests<S: ReadSeek>(
    reads: &mut Reads<S>,
    table: u64,
    data_at: u64,
) -> Result<Option<[f32; 3]>, FormatError> {
    reads.seek_to(table + 0x18)?;
    if reads.u32_le()? != LAYER_DEF_EX_BYTES {
        return Ok(None);
    }
    let Some(block_at) = data_at.checked_sub(u64::from(LAYER_DEF_EX_BYTES)) else {
        return Ok(None);
    };
    reads.seek_to(block_at + 0x44)?;
    Ok(Some([reads.f32_le()?, reads.f32_le()?, reads.f32_le()?]))
}

/// A Chitu file with its table read and its masks still in it.
pub struct OpenChitu<S> {
    reads: Reads<S>,
    facts: SlicedFile,
    family: Family,
    passes: u32,
    /// Key the layer runs are covered with, or zero when they are in the clear.
    key: u32,
    /// Every row, which for a `.cbddlp` is more than one per layer.
    rows: Vec<LayerEntry>,
    pixel_count: u32,
}

impl<S: ReadSeek> OpenFile for OpenChitu<S> {
    fn facts(&self) -> &SlicedFile {
        &self.facts
    }

    fn layer(&mut self, index: u32) -> Result<Vec<Run>, FormatError> {
        let layer_count = self.facts.layer_count();
        layer_in_range(index, layer_count)?;

        match self.family {
            Family::Ctb => {
                let entry = self.rows[index as usize];
                self.reads.seek_to(entry.offset)?;
                let mut data = self.reads.bytes(entry.size as usize)?;
                core_format::chitu_layer_crypt(self.key, index, &mut data);
                core_format::decode_rle7(&data)
            }
            Family::Cbddlp => {
                // The rows run pass-major, so a layer's passes are a stride apart.
                let mut passes = Vec::with_capacity(self.passes as usize);
                for pass in 0..self.passes as usize {
                    let entry = self.rows[pass * layer_count as usize + index as usize];
                    self.reads.seek_to(entry.offset)?;
                    passes.push(self.reads.bytes(entry.size as usize)?);
                }
                rle1::decode_passes(&passes, self.pixel_count)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;

    #[test]
    fn a_file_of_another_family_is_refused_by_its_magic() {
        let mut source = Cursor::new(0x1234_5678u32.to_le_bytes().to_vec());
        let err = ChituReader::default()
            .open(&mut source)
            .err()
            .expect("the magic does not match");
        assert!(matches!(
            err,
            FormatError::NotThisFormat {
                format: "ctb",
                found: 0x1234_5678
            }
        ));
    }

    #[test]
    fn a_header_that_stops_short_is_an_error_rather_than_a_guess() {
        let mut source = Cursor::new(MAGIC_CTB_V4.to_le_bytes().to_vec());
        assert!(ChituReader::default().open(&mut source).is_err());
    }

    #[test]
    fn the_layer_table_is_not_past_the_end_of_the_file() {
        let mut header = vec![0u8; crate::HEADER_BYTES as usize];
        header[..4].copy_from_slice(&MAGIC_CTB_V4.to_le_bytes());
        header[4..8].copy_from_slice(&4u32.to_le_bytes());
        // A table address well past a file this size, and one layer to look for in it.
        header[0x40..0x44].copy_from_slice(&900_000u32.to_le_bytes());
        header[0x44..0x48].copy_from_slice(&1u32.to_le_bytes());

        let mut source = Cursor::new(header);
        let err = ChituReader::default()
            .open(&mut source)
            .err()
            .expect("the table is not in the file");
        assert!(matches!(err, FormatError::AddressPastEnd { .. }));
    }

    #[test]
    fn more_table_rows_than_the_file_has_bytes_is_refused_before_they_are_reserved() {
        let mut header = vec![0u8; crate::HEADER_BYTES as usize];
        header[..4].copy_from_slice(&MAGIC_CTB_V4.to_le_bytes());
        header[4..8].copy_from_slice(&4u32.to_le_bytes());
        header[0x34..0x38].copy_from_slice(&16u32.to_le_bytes());
        header[0x38..0x3C].copy_from_slice(&8u32.to_le_bytes());
        // A table inside the file, and four billion rows to read out of it.
        header[0x40..0x44].copy_from_slice(&100u32.to_le_bytes());
        header[0x44..0x48].copy_from_slice(&u32::MAX.to_le_bytes());

        let mut source = Cursor::new(header);
        let err = ChituReader::default()
            .open(&mut source)
            .err()
            .expect("a header-sized file holds no such table");
        assert!(matches!(err, FormatError::ImpossibleCount { .. }), "{err}");
    }
}
