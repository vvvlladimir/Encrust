//! The window's named glyphs and their two-tone layout.

mod glyphs;
pub use glyphs::*;

use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, FontId, Label, Painter, Pos2, Rect, Response, Ui};

use super::theme;

fn secondary(glyph: &str) -> Option<char> {
    let mut chars = glyph.chars();
    let code = u32::from(chars.next()?);
    let index = code.checked_sub(glyphs::FIRST)?;
    if chars.next().is_none() && *glyphs::HAS_TONE.get(index as usize)? {
        char::from_u32(glyphs::TONE + index)
    } else {
        None
    }
}

/// A glyph layout that uses the control's ink for both tones.
pub fn layout(glyph: &str, font: FontId, ink: Color32) -> LayoutJob {
    let Some(tone) = secondary(glyph) else {
        return LayoutJob::simple_singleline(glyph.to_owned(), font, ink);
    };
    let mut job = LayoutJob {
        break_on_newline: false,
        ..Default::default()
    };
    job.append(
        tone.encode_utf8(&mut [0; 4]),
        0.0,
        TextFormat::simple(
            font.clone(),
            ink.gamma_multiply(theme::glyph::SECONDARY_INK),
        ),
    );
    job.append(glyph, 0.0, TextFormat::simple(font, ink));
    job
}

/// Paints a named icon in the same slot as a text glyph.
pub fn paint(
    painter: &Painter,
    pos: Pos2,
    anchor: Align2,
    glyph: &str,
    font: FontId,
    ink: Color32,
) -> Rect {
    let galley = painter.layout_job(layout(glyph, font, ink));
    let rect = anchor.anchor_size(pos, galley.size());
    painter.galley(rect.min, galley, ink);
    rect
}

/// Adds a named glyph as a label in a layout row.
pub fn label(ui: &mut Ui, glyph: &str, font: FontId, ink: Color32) -> Response {
    ui.add(Label::new(layout(glyph, font, ink)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_icon_tones_share_one_position_in_egui() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut frame = ctx.run_ui(Default::default(), |ui| {
            let font = theme::icon(theme::glyph::RAIL);
            let ink = Color32::WHITE;
            let single = ui
                .painter()
                .layout_no_wrap(HOLLOW.to_owned(), font.clone(), ink);
            let dual = ui.painter().layout_job(layout(HOLLOW, font, ink));
            assert_eq!(single.size(), dual.size());
            let glyphs = &dual.rows[0].glyphs;
            assert_eq!(glyphs.len(), 2);
            assert_eq!(glyphs[0].pos, glyphs[1].pos);
            assert_ne!(glyphs[0].uv_rect, glyphs[1].uv_rect);
            assert_eq!(layout(BACK, theme::icon(16.0), ink).text, BACK);
        });
        frame.textures_delta.clear();
    }
}
