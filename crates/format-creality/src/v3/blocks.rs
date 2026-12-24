//! Everything of a `.cxdlp` that is not a layer: the header, the three previews, the two
//! settings blocks and the footer. Field by field in `docs/formats/creality.md`.

use std::io;

use core_format::{CHITU_ANTI_ALIAS_CAP, Fields, PrintJob, RGB565_BITS, Rgb, Thumbnail, rgb565};

use crate::family::MAGIC;

/// The revision we write. Version 2 differs only in its checksum and is not written.
pub(crate) const VERSION: u16 = 3;

/// The two bytes that close a preview, the area table and every layer.
pub(crate) const PAGE_BREAK: [u8; 2] = [0x0D, 0x0A];

/// The previews the container holds, in the order it holds them.
pub(crate) const PREVIEW_SIZES_PX: [(u32, u32); 3] = [(116, 116), (290, 290), (290, 290)];

/// Colour a preview is padded with where the square thumbnail does not reach.
const PREVIEW_BACKGROUND: Rgb = [0, 0, 0];

/// What names us in the settings block, which a reader shows and a machine ignores.
const SLICER: &str = concat!("Encrust-", env!("CARGO_PKG_VERSION"));

/// Writes the header. The panel and the layer count are what a reader decodes layers with.
pub(crate) fn write_header(fields: &mut Fields<'_>, job: &PrintJob, model: &str) -> io::Result<()> {
    fields.u32_be(MAGIC.len() as u32)?;
    fields.bytes(MAGIC)?;
    fields.u16_be(VERSION)?;
    write_text(fields, model)?;
    fields.u16_be(job.layer_count() as u16)?;
    fields.u16_be(job.raster.width_px as u16)?;
    fields.u16_be(job.raster.height_px as u16)?;
    fields.zeros(64)
}

/// Writes the three previews as raw big-endian RGB565, each closed by a page break.
pub(crate) fn write_previews(
    fields: &mut Fields<'_>,
    thumbnail: Option<&Thumbnail>,
) -> io::Result<()> {
    for (width, height) in PREVIEW_SIZES_PX {
        let image = Thumbnail::fitted_or_filled(thumbnail, width, height, PREVIEW_BACKGROUND)
            .dithered(RGB565_BITS);
        for &pixel in image.pixels() {
            fields.u16_be(rgb565(pixel))?;
        }
        fields.bytes(&PAGE_BREAK)?;
    }
    Ok(())
}

/// Writes the settings the firmware prints by.
///
/// Three of them are text in UTF-16 rather than numbers, and the exposure is in tenths of
/// a second while the bottom exposure beside it is in whole seconds — both are the
/// container's, not a choice of ours.
pub(crate) fn write_settings(fields: &mut Fields<'_>, job: &PrintJob) -> io::Result<()> {
    let (material, display) = (&job.material, &job.printer.display);

    write_utf16(fields, &as_text(display.width_mm))?;
    write_utf16(fields, &as_text(display.height_mm))?;
    write_utf16(fields, &as_text(job.nominal_height_mm()))?;

    fields.u16_be(tenths(job.header_exposure_s()))?;
    fields.u16_be(whole_seconds(material.light_off_s()))?;
    fields.u16_be(seconds(material.bottom_exposure_s))?;
    fields.u16_be(material.bottom_layers as u16)?;
    fields.u16_be(whole_mm(material.bottom_lift_distance_mm))?;
    fields.u16_be(mm_per_second(material.bottom_lift_speed_mm_min))?;
    fields.u16_be(whole_mm(material.lift_distance_mm))?;
    fields.u16_be(mm_per_second(material.lift_speed_mm_min))?;
    fields.u16_be(mm_per_second(material.retract_speed_mm_min))?;
    fields.u16_be(u16::from(material.bottom_light_pwm))?;
    fields.u16_be(u16::from(material.light_pwm))
}

/// Writes the block version 3 added: what sliced the file, the resin, and the corrections
/// the firmware may apply. Every correction is written off, because ours are already in
/// the masks (`docs/design/compensation.md`).
pub(crate) fn write_slicer_info(fields: &mut Fields<'_>, job: &PrintJob) -> io::Result<()> {
    write_text(fields, SLICER)?;
    write_text(fields, &job.material.name)?;

    // Distortion, XY and Z compensation, each off with a zero value.
    fields.zeros(15)?;
    fields.u8(job.raster.anti_alias_level(CHITU_ANTI_ALIAS_CAP) as u8)?;
    fields.zeros(2)?;
    fields.u8(1)?;
    fields.u8(job.raster.stated_blur_px())?;
    fields.bytes(&PAGE_BREAK)
}

/// Writes the footer, which is the header's magic again.
pub(crate) fn write_footer(fields: &mut Fields<'_>) -> io::Result<()> {
    fields.u32_be(MAGIC.len() as u32)?;
    fields.bytes(MAGIC)
}

/// Writes a length-prefixed, nul-terminated string: the length counts the nul.
pub(crate) fn write_text(fields: &mut Fields<'_>, value: &str) -> io::Result<()> {
    fields.u32_be(value.len() as u32 + 1)?;
    fields.bytes(value.as_bytes())?;
    fields.u8(0)
}

/// Writes a length-prefixed UTF-16 string, big-endian, with the length in bytes.
pub(crate) fn write_utf16(fields: &mut Fields<'_>, value: &str) -> io::Result<()> {
    let units: Vec<u16> = value.encode_utf16().collect();
    fields.u32_be((units.len() * 2) as u32)?;
    for unit in units {
        fields.u16_be(unit)?;
    }
    Ok(())
}

/// A number as the format states it, six decimals of the single-precision value.
pub(crate) fn as_text(value: f32) -> String {
    format!("{:.6}", f64::from(value))
}

/// A wait as the format states it, in whole seconds with the fraction dropped.
pub(crate) fn whole_seconds(value: f32) -> u16 {
    value.floor().clamp(0.0, f32::from(u16::MAX)) as u16
}

pub(crate) fn tenths(seconds: f32) -> u16 {
    (seconds * 10.0).round().clamp(0.0, f32::from(u16::MAX)) as u16
}

/// The normal and the bottom exposure, seconds, as the container keeps `normal_s` and
/// `bottom_s`: tenths of a second and whole seconds.
pub fn stated_exposures_s(normal_s: f32, bottom_s: f32) -> (f32, f32) {
    (
        f32::from(tenths(normal_s)) / 10.0,
        f32::from(seconds(bottom_s)),
    )
}

pub(crate) fn seconds(value: f32) -> u16 {
    value.round().clamp(0.0, f32::from(u16::MAX)) as u16
}

pub(crate) fn whole_mm(value: f32) -> u16 {
    value.round().clamp(0.0, f32::from(u16::MAX)) as u16
}

/// A speed the container states in millimetres a second, where our profiles use a minute.
pub(crate) fn mm_per_second(mm_min: f32) -> u16 {
    (mm_min / 60.0).round().clamp(0.0, f32::from(u16::MAX)) as u16
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use super::*;
    use crate::fixtures::sample_job;

    fn written(write: impl FnOnce(&mut Fields<'_>) -> io::Result<()>) -> Vec<u8> {
        let mut buffer = Cursor::new(Vec::new());
        {
            let mut fields = Fields::new(&mut buffer);
            write(&mut fields).expect("in memory");
        }
        buffer.into_inner()
    }

    #[test]
    fn the_header_states_the_panel_and_the_layer_count() {
        let job = sample_job(7);
        let bytes = written(|fields| write_header(fields, &job, "CL-60"));

        assert_eq!(&bytes[4..13], MAGIC);
        assert_eq!(u16::from_be_bytes([bytes[13], bytes[14]]), VERSION);
        let tail = bytes.len() - 64;
        assert_eq!(u16::from_be_bytes([bytes[tail - 6], bytes[tail - 5]]), 7);
        assert_eq!(u16::from_be_bytes([bytes[tail - 4], bytes[tail - 3]]), 8);
        assert_eq!(u16::from_be_bytes([bytes[tail - 2], bytes[tail - 1]]), 4);
    }

    #[test]
    fn a_preview_is_two_raw_bytes_a_pixel_and_a_page_break() {
        let bytes = written(|fields| write_previews(fields, None));
        let expected: usize = PREVIEW_SIZES_PX
            .iter()
            .map(|(width, height)| (width * height * 2) as usize + PAGE_BREAK.len())
            .sum();
        assert_eq!(bytes.len(), expected);
        assert_eq!(&bytes[bytes.len() - 2..], &PAGE_BREAK);
    }

    #[test]
    fn the_exposure_is_in_tenths_and_the_bottom_exposure_in_seconds() {
        let mut job = sample_job(4);
        job.material.exposure_s = 2.6;
        job.material.bottom_exposure_s = 32.0;
        job.material.light_off_delay_s = 0.9;
        let bytes = written(|fields| write_settings(fields, &job));

        // Behind the three text fields: exposure, the wait, then the bottom exposure.
        let numbers = &bytes[bytes.len() - 22..];
        assert_eq!(u16::from_be_bytes([numbers[0], numbers[1]]), 26);
        assert_eq!(
            u16::from_be_bytes([numbers[2], numbers[3]]),
            0,
            "a wait is stated without its fraction"
        );
        assert_eq!(u16::from_be_bytes([numbers[4], numbers[5]]), 32);
    }

    #[test]
    fn a_speed_in_millimetres_a_minute_is_written_per_second() {
        assert_eq!(mm_per_second(60.0), 1);
        assert_eq!(mm_per_second(180.0), 3);
        assert_eq!(mm_per_second(0.0), 0);
    }

    #[test]
    fn a_number_is_written_as_text_to_six_decimals() {
        assert_eq!(as_text(81.0), "81.000000");
        assert_eq!(as_text(0.05), "0.050000");
    }

    #[test]
    fn the_corrections_are_written_off_with_anti_aliasing_off() {
        let mut job = sample_job(1);
        job.raster.shading = core_raster::Shading::Binary;
        let bytes = written(|fields| write_slicer_info(fields, &job));
        assert_eq!(
            &bytes[bytes.len() - 22..],
            &[
                0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 4, 0, 0, 1, 2, 0x0D, 0x0A
            ]
        );
    }
}
