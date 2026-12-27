//! The window's named glyphs and their layered layout.

mod glyphs;
pub use glyphs::*;

use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, FontId, Label, Painter, Pos2, Rect, Response, Ui};

use super::theme;

fn supporting_planes(glyph: &str) -> Option<(u32, u8)> {
    let mut chars = glyph.chars();
    let code = u32::from(chars.next()?);
    let index = code.checked_sub(glyphs::FIRST)?;
    if chars.next().is_some() {
        return None;
    }
    let count = *glyphs::SUPPORTING_PLANES.get(index as usize)?;
    (count != 0).then_some((index, count))
}

/// A glyph layout that derives every tone from the control's ink.
pub fn layout(glyph: &str, font: FontId, ink: Color32) -> LayoutJob {
    let Some((index, count)) = supporting_planes(glyph) else {
        return LayoutJob::simple_singleline(glyph.to_owned(), font, ink);
    };
    let mut job = LayoutJob {
        break_on_newline: false,
        ..Default::default()
    };
    for (required, start, opacity) in [
        (2, glyphs::FAINT, theme::glyph::FAINT_INK),
        (1, glyphs::TONE, theme::glyph::SECONDARY_INK),
    ] {
        if count >= required
            && let Some(tone) = char::from_u32(start + index)
        {
            job.append(
                tone.encode_utf8(&mut [0; 4]),
                0.0,
                TextFormat::simple(font.clone(), ink.gamma_multiply(opacity)),
            );
        }
    }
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
    fn icon_planes_share_one_position_in_egui() {
        let ctx = egui::Context::default();
        theme::apply(&ctx);
        let mut frame = ctx.run_ui(Default::default(), |ui| {
            let font = theme::icon(theme::glyph::RAIL);
            let ink = Color32::WHITE;
            for (glyph, count) in [(HOLLOW, 2), (CUT, 3)] {
                let single = ui
                    .painter()
                    .layout_no_wrap(glyph.to_owned(), font.clone(), ink);
                let layered = ui.painter().layout_job(layout(glyph, font.clone(), ink));
                assert_eq!(single.size(), layered.size());
                let glyphs = &layered.rows[0].glyphs;
                assert_eq!(glyphs.len(), count);
                for pair in glyphs.windows(2) {
                    assert_eq!(pair[0].pos, pair[1].pos);
                    assert_ne!(pair[0].uv_rect, pair[1].uv_rect);
                }
            }
            assert_eq!(layout(BACK, theme::icon(16.0), ink).text, BACK);
        });
        frame.textures_delta.clear();
    }
}
