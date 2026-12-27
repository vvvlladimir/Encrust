use egui::{FontData, FontDefinitions, FontFamily};

use crate::ui::theme::{MEDIUM, SEMIBOLD};

/// The faces are compiled in rather than loaded from disk, so the window looks the same on
/// a machine that has none of them installed and needs no files beside the binary.
pub const SANS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/IBMPlexSans-Regular.ttf"
));
const SANS_MEDIUM: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/IBMPlexSans-Medium.ttf"
));
const SANS_SEMIBOLD: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/IBMPlexSans-SemiBold.ttf"
));
const MONO: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/IBMPlexMono-Regular.ttf"
));

const ICONS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/icons/encrust-icons.ttf"
));
const ICON_FACE: &str = "encrust-icons";

/// The window's text faces and its private-use glyph fallback.
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    for (name, bytes) in [
        ("plex-sans", SANS),
        (MEDIUM, SANS_MEDIUM),
        (SEMIBOLD, SANS_SEMIBOLD),
        ("plex-mono", MONO),
        (ICON_FACE, ICONS),
    ] {
        fonts
            .font_data
            .insert(name.to_owned(), FontData::from_static(bytes).into());
    }

    put_first(&mut fonts, FontFamily::Proportional, "plex-sans");
    put_first(&mut fonts, FontFamily::Monospace, "plex-mono");
    for weight in [MEDIUM, SEMIBOLD] {
        let family = fonts
            .families
            .entry(FontFamily::Name(weight.into()))
            .or_default();
        family.insert(0, weight.to_owned());
    }

    for family in [
        FontFamily::Proportional,
        FontFamily::Monospace,
        FontFamily::Name(MEDIUM.into()),
        FontFamily::Name(SEMIBOLD.into()),
    ] {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(1, ICON_FACE.into());
    }

    fonts
}

/// Puts `name` ahead of whatever egui ships, keeping the rest as a fallback for the
/// glyphs Plex does not carry.
fn put_first(fonts: &mut FontDefinitions, family: FontFamily, name: &str) {
    fonts
        .families
        .entry(family)
        .or_default()
        .insert(0, name.to_owned());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_family_starts_with_its_bundled_face_and_can_still_draw_an_icon() {
        let fonts = definitions();
        for (family, first) in [
            (FontFamily::Proportional, "plex-sans"),
            (FontFamily::Monospace, "plex-mono"),
            (FontFamily::Name(MEDIUM.into()), MEDIUM),
            (FontFamily::Name(SEMIBOLD.into()), SEMIBOLD),
        ] {
            let names = fonts
                .families
                .get(&family)
                .unwrap_or_else(|| panic!("{family:?} is registered"));
            assert_eq!(names.first().map(String::as_str), Some(first));
            assert!(
                names.iter().any(|name| name == ICON_FACE),
                "{family:?} can fall back to the icon font"
            );
        }
    }
}
