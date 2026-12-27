//! The picture a file manager shows a file by: the one a sliced file or a project already
//! carries, for every system's previews and the command line alike (ADR 0532).

use std::fs::File;
use std::io::{BufReader, Read};
use std::path::{Path, PathBuf};

use core_format::{FormatError, OpenFile, ReadSeek, decode_colour};
use core_thumbnail::{RESIN, Rgb, Thumbnail};

use crate::project;

/// Extension of a project, without the dot.
const PROJECT: &str = "encrust";
/// Most bytes a project's picture may expand to; one is tens of kilobytes.
const MOST_BYTES: u64 = 16 << 20;

/// Extensions of the files with a picture, as a system is told of them. Not `.zip`, which some
/// printers read: every other archive is one too.
pub fn picture_extensions() -> impl Iterator<Item = &'static str> {
    let sliced = core_pipeline::SLICED_EXTENSIONS.into_iter();
    [PROJECT]
        .into_iter()
        .chain(sliced.filter(|&extension| extension != "zip"))
}

/// Why a file has no picture to show.
#[derive(Debug, thiserror::Error)]
pub enum FilePictureError {
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    /// Neither a project nor a sliced file, or a damaged one.
    #[error("the file does not open")]
    Open(#[from] FormatError),
    #[error("the file carries no picture")]
    None,
}

/// The picture the file at `path` carries, its longest side at most `longest_px`.
pub fn file_picture(path: &Path, longest_px: u32) -> Result<Thumbnail, FilePictureError> {
    let file = File::open(path).map_err(|source| FilePictureError::Read {
        path: path.to_owned(),
        source,
    })?;
    picture_of(path, BufReader::new(file), longest_px)
}

/// [`file_picture`] of a file already open, `name` telling its container by the extension.
pub fn picture_of<S: ReadSeek>(
    name: &Path,
    source: S,
    longest_px: u32,
) -> Result<Thumbnail, FilePictureError> {
    let picture = if is_project(name) {
        of_project(source)?
    } else {
        let opened = core_pipeline::open(name, source)?;
        opened.facts().preview.clone()
    };
    let picture = picture.ok_or(FilePictureError::None)?;
    Ok(within(&picture, longest_px))
}

/// Whether a file of this name is a project rather than a sliced file.
pub fn is_project(name: &Path) -> bool {
    name.extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case(PROJECT))
}

/// The plate's picture in the resin's colour: a project keeps it as shade alone (ADR 0385).
fn of_project<S: ReadSeek>(source: S) -> Result<Option<Thumbnail>, FormatError> {
    let Some(png) = project_png(source)? else {
        return Ok(None);
    };
    let shades = decode_colour(&png)?;
    let pixels = shades.pixels().iter().map(|&pixel| tinted(pixel)).collect();
    Ok(Thumbnail::from_pixels(
        shades.width_px(),
        shades.height_px(),
        pixels,
    ))
}

/// The PNG a project keeps of its plate, grey and transparent around the models.
pub(crate) fn project_png<S: ReadSeek>(source: S) -> Result<Option<Vec<u8>>, FormatError> {
    let mut zip = zip::ZipArchive::new(source).map_err(|_| FormatError::UnknownContainer)?;
    let Ok(entry) = zip.by_name(project::PREVIEW) else {
        return Ok(None);
    };
    let mut png = Vec::new();
    entry.take(MOST_BYTES).read_to_end(&mut png)?;
    Ok(Some(png))
}

/// A shade in the resin's colour; a pixel that has a colour of its own keeps it.
pub(crate) fn tinted(pixel: Rgb) -> Rgb {
    let [level, g, b] = pixel;
    if g != level || b != level {
        return pixel;
    }
    RESIN.map(|channel| (u16::from(channel) * u16::from(level) / 255) as u8)
}

/// `picture` reduced until its longest side is `longest_px`, and never enlarged.
fn within(picture: &Thumbnail, longest_px: u32) -> Thumbnail {
    let (width, height) = (picture.width_px(), picture.height_px());
    let longest = width.max(height);
    if longest <= longest_px {
        return picture.clone();
    }
    let side = |px: u32| {
        let scaled = u64::from(px) * u64::from(longest_px) / u64::from(longest);
        (scaled as u32).max(1)
    };
    picture.fitted_to(side(width), side(height), [0; 3])
}

#[cfg(test)]
mod tests {
    use std::io::{Cursor, Write};

    use core_format::encode_colour;

    use super::*;

    fn a_project(entry: &str, picture: &[u8]) -> Cursor<Vec<u8>> {
        let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
        zip.start_file(entry, zip::write::SimpleFileOptions::default())
            .expect("an entry starts");
        zip.write_all(picture).expect("and is written");
        zip.finish().expect("the archive closes")
    }

    fn png(width: u32, height: u32, colour: Rgb) -> Vec<u8> {
        encode_colour(&Thumbnail::filled(width, height, colour)).expect("a picture encodes")
    }

    #[test]
    fn a_projects_shades_come_back_in_the_resins_colour() {
        let file = a_project(project::PREVIEW, &png(480, 320, [255; 3]));
        let picture = picture_of(Path::new("a.ENCRUST"), file, 1024).expect("it has one");
        assert_eq!((picture.width_px(), picture.height_px()), (480, 320));
        assert!(picture.pixels().iter().all(|&pixel| pixel == RESIN));
    }

    #[test]
    fn a_picture_with_colours_of_its_own_keeps_them() {
        let file = a_project(project::PREVIEW, &png(4, 4, [200, 10, 30]));
        let picture = picture_of(Path::new("a.encrust"), file, 64).expect("it has one");
        assert_eq!(picture.pixels()[0], [200, 10, 30]);
    }

    #[test]
    fn a_picture_is_reduced_to_the_side_asked_for_in_its_own_shape() {
        let file = a_project(project::PREVIEW, &png(480, 320, [255; 3]));
        let picture = picture_of(Path::new("a.encrust"), file, 96).expect("it has one");
        assert_eq!((picture.width_px(), picture.height_px()), (96, 64), "3:2");
    }

    #[test]
    fn a_project_saved_without_a_picture_says_so() {
        let file = a_project("manifest.json", b"{}");
        let picture = picture_of(Path::new("a.encrust"), file, 64);
        assert!(matches!(picture, Err(FilePictureError::None)));
    }

    #[test]
    fn a_file_of_neither_kind_does_not_open() {
        for name in ["a.encrust", "a.goo", "a"] {
            let picture = picture_of(Path::new(name), Cursor::new(vec![0x42; 512]), 64);
            assert!(matches!(picture, Err(FilePictureError::Open(_))), "{name}");
        }
    }

    #[test]
    fn a_file_that_is_not_there_is_named() {
        let path = Path::new("/nonexistent/a.goo");
        let picture = file_picture(path, 64);
        assert!(
            matches!(picture, Err(FilePictureError::Read { path: named, .. }) if named == path)
        );
    }

    /// What stands between every `before` and `after` in `text`, sorted.
    fn listed<'a>(text: &'a str, before: &str, after: &str) -> Vec<&'a str> {
        let mut found: Vec<_> = text
            .split(before)
            .skip(1)
            .filter_map(|rest| Some(rest.split_once(after)?.0))
            .collect();
        found.sort_unstable();
        found
    }

    #[test]
    fn macos_and_linux_are_told_of_every_file_with_a_picture() {
        let mut every: Vec<_> = picture_extensions().collect();
        every.sort_unstable();

        let mime = include_str!("../../../assets/linux/encrust.xml");
        // The models' types are there to be opened by, and have no picture.
        let types = mime.split("<mime-type type=\"").skip(1);
        let mut pictured: Vec<_> = types
            .filter(|described| !described.starts_with("model/"))
            .flat_map(|described| listed(described, "<glob pattern=\"*.", "\"/>"))
            .collect();
        pictured.sort_unstable();
        assert_eq!(pictured, every);

        let plist = include_str!("../../../assets/macos/Info.plist");
        let mut types = Vec::new();
        for list in plist.split("<key>public.filename-extension</key>").skip(1) {
            let (list, _) = list.split_once("</array>").expect("the list ends");
            types.extend(listed(list, "<string>", "</string>"));
        }
        types.sort_unstable();
        assert_eq!(types, every);
    }
}
