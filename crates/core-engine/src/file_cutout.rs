//! A file's picture cut down to what it shows, for an icon that puts it on a card of its own.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use core_format::{OpenFile, decode_cutout};
use core_thumbnail::Rgb;

use crate::file_picture::{FilePictureError, is_project, project_png, tinted};

/// Brightest channel of a sliced file's background, which makers fill black or nearly so, and
/// the one from which a pixel is all model; between them it fades.
const BACKGROUND: u8 = 40;
const MODEL: u8 = 72;

/// A picture without the empty space around its models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cutout {
    pub width_px: u32,
    pub height_px: u32,
    /// Four bytes a pixel, row by row from the top, the colour multiplied by the coverage.
    pub rgba: Vec<u8>,
}

/// The picture of the file at `path`, cropped to its models and transparent around them, a
/// project's in the resin's colour.
pub fn file_cutout(path: &Path) -> Result<Cutout, FilePictureError> {
    let file = File::open(path).map_err(|source| FilePictureError::Read {
        path: path.to_owned(),
        source,
    })?;
    let source = BufReader::new(file);
    if is_project(path) {
        let png = project_png(source)?.ok_or(FilePictureError::None)?;
        let (picture, coverage) = decode_cutout(&png)?;
        let pixels: Vec<_> = picture.pixels().iter().copied().map(tinted).collect();
        return cropped(picture.width_px(), &pixels, &coverage);
    }
    let opened = core_pipeline::open(path, source)?;
    let picture = opened.facts().preview.as_ref();
    let picture = picture.ok_or(FilePictureError::None)?;
    let (pixels, coverage): (Vec<_>, Vec<_>) = picture.pixels().iter().copied().map(lifted).unzip();
    cropped(picture.width_px(), &pixels, &coverage)
}

/// A pixel of a sliced file's picture off its dark background, with how much it covers.
fn lifted(pixel: Rgb) -> (Rgb, u8) {
    let brightest = pixel.into_iter().max().unwrap_or(0);
    let above = u16::from(brightest.saturating_sub(BACKGROUND));
    let coverage = (above * 255 / u16::from(MODEL - BACKGROUND)).min(255);
    let multiplied = pixel.map(|channel| (u16::from(channel) * coverage / 255) as u8);
    (multiplied, coverage as u8)
}

/// The box around the pixels that cover at least half; a picture with none of them is no picture.
fn cropped(width_px: u32, pixels: &[Rgb], coverage: &[u8]) -> Result<Cutout, FilePictureError> {
    let width = width_px as usize;
    let (mut left, mut top) = (usize::MAX, usize::MAX);
    let (mut right, mut bottom) = (0, 0);
    for index in (0..pixels.len()).filter(|&index| coverage[index] > 127) {
        let (x, y) = (index % width, index / width);
        (left, right) = (left.min(x), right.max(x + 1));
        (top, bottom) = (top.min(y), bottom.max(y + 1));
    }
    if left >= right {
        return Err(FilePictureError::None);
    }
    let rgba = (top..bottom)
        .flat_map(|y| y * width + left..y * width + right)
        .flat_map(|index| {
            let [r, g, b] = pixels[index];
            [r, g, b, coverage[index]]
        })
        .collect();
    Ok(Cutout {
        width_px: (right - left) as u32,
        height_px: (bottom - top) as u32,
        rgba,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cutout_is_the_box_around_what_shows() {
        // Four by three, with the two pixels at (1, 1) and (2, 1) brighter than the background.
        let mut stored = vec![[10; 3]; 12];
        stored[5] = [200; 3];
        stored[6] = [90; 3];
        let (pixels, coverage): (Vec<_>, Vec<_>) = stored.into_iter().map(lifted).unzip();
        let cutout = cropped(4, &pixels, &coverage).expect("two pixels show");
        assert_eq!((cutout.width_px, cutout.height_px), (2, 1));
        assert_eq!(cutout.rgba, [200, 200, 200, 255, 90, 90, 90, 255]);
    }

    #[test]
    fn a_pixel_between_background_and_model_fades() {
        // Half way from 40 to 72 covers half: 16 * 255 / 32 = 127, and 56 * 127 / 255 = 27.
        assert_eq!(lifted([56, 0, 0]), ([27, 0, 0], 127));
        assert_eq!(lifted([40, 8, 41]).1, 7, "a tinted background all but goes");
    }

    #[test]
    fn a_picture_showing_nothing_is_no_picture() {
        let cutout = cropped(4, &[[0; 3]; 12], &[0; 12]);
        assert!(matches!(cutout, Err(FilePictureError::None)));
    }

    #[test]
    fn a_file_that_is_not_there_is_named() {
        let path = Path::new("/nonexistent/a.encrust");
        assert!(
            matches!(file_cutout(path), Err(FilePictureError::Read { path: named, .. }) if named == path)
        );
    }

    #[test]
    fn a_file_of_neither_kind_does_not_open() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        assert!(matches!(file_cutout(&path), Err(FilePictureError::Open(_))));
    }
}
