use core_text::BUNDLED_FONT;
use egui::epaint::text::{FontInsert, FontPriority, InsertFontFamily};
use egui::{FontData, FontDefinitions, FontFamily, FontTweak};

use crate::ui::theme::{MEDIUM, SEMIBOLD};

/// The faces are compiled in rather than loaded from disk, so the window looks the same on
/// a machine that has none of them installed and needs no files beside the binary.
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

/// A browser fetches this face when the window turns to Chinese; see docs/decisions/0536.
#[cfg(not(target_arch = "wasm32"))]
static CHINESE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/IBMPlexSansSC-Regular.ttf"
));
const CHINESE_FACE: &str = "plex-sans-sc";

/// Puts Chinese on the Latin baseline, 1.025 em down a 1.3 em row: egui centres a fallback's
/// own row, 2 em with its line gap, which leaves its baseline at 0.53 em.
const CHINESE_DROP_EM: f32 = 0.495;

/// The window's text faces and its private-use glyph fallback.
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();

    for (name, bytes) in [
        ("plex-sans", BUNDLED_FONT),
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

    for family in families() {
        fonts
            .families
            .entry(family)
            .or_default()
            .insert(1, ICON_FACE.into());
    }

    fonts
}

/// The Chinese face, last in every family, for a context to add to its [`definitions`].
pub fn chinese(data: FontData) -> FontInsert {
    let families = families().map(|family| InsertFontFamily {
        family,
        priority: FontPriority::Lowest,
    });
    let data = data.tweak(FontTweak {
        y_offset_factor: CHINESE_DROP_EM,
        ..FontTweak::default()
    });
    FontInsert::new(CHINESE_FACE, data, families.into())
}

/// The Chinese face compiled in.
#[cfg(not(target_arch = "wasm32"))]
pub fn bundled_chinese() -> FontInsert {
    chinese(FontData::from_static(CHINESE))
}

/// Every family the window writes in.
fn families() -> [FontFamily; 4] {
    [
        FontFamily::Proportional,
        FontFamily::Monospace,
        FontFamily::Name(MEDIUM.into()),
        FontFamily::Name(SEMIBOLD.into()),
    ]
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

    /// The height of the middle of `glyph`'s ink in a row that mixes both scripts, points.
    fn middle_of_ink(ctx: &egui::Context, family: &FontFamily, glyph: char) -> f32 {
        let font = egui::FontId::new(40.0, family.clone());
        let galley = ctx
            .fonts_mut(|fonts| fonts.layout_no_wrap("H国".to_owned(), font, egui::Color32::WHITE));
        let drawn = galley.rows[0]
            .glyphs
            .iter()
            .find(|drawn| drawn.chr == glyph);
        let drawn = drawn.expect("the row holds the glyph");
        assert!(drawn.uv_rect.size.y > 0.0, "{glyph} has ink in {family:?}");
        drawn.pos.y + drawn.uv_rect.offset.y + drawn.uv_rect.size.y / 2.0
    }

    #[test]
    fn chinese_stands_level_with_latin_in_every_family() {
        let ctx = egui::Context::default();
        crate::ui::theme::apply(&ctx);
        let mut output = ctx.run_ui(egui::RawInput::default(), |_| {});
        output.textures_delta.clear();
        for family in families() {
            let [latin, chinese] = ['H', '国'].map(|glyph| middle_of_ink(&ctx, &family, glyph));
            // H spans 0 to 0.698 em over the baseline and 国 -0.08 to 0.803: 0.5 pt at 40 pt.
            assert!(
                (latin - chinese).abs() < 1.6,
                "{family:?}: H at {latin}, 国 at {chinese}"
            );
        }
    }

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
