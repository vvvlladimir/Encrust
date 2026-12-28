//! The window's named glyphs, and the tone a control that is on fills them with.

mod glyphs;
pub use glyphs::*;

use egui::text::{LayoutJob, TextFormat};
use egui::{Align2, Color32, FontId, Painter, Pos2};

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

/// The glyph with its quieter planes beneath it, every tone taken from the control's ink.
fn toned(glyph: &str, font: FontId, ink: Color32) -> LayoutJob {
    let mut job = LayoutJob {
        break_on_newline: false,
        ..Default::default()
    };
    let (index, count) = supporting_planes(glyph).unwrap_or_default();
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

/// Paints the glyph of a control that can be on, centred at `center`: an outline at rest,
/// its quieter planes filled in while `on`.
pub fn paint_state(
    painter: &Painter,
    center: Pos2,
    glyph: &str,
    (font, ink): (FontId, Color32),
    on: bool,
) {
    let job = match on {
        true => toned(glyph, font, ink),
        false => LayoutJob::simple_singleline(glyph.to_owned(), font, ink),
    };
    let galley = painter.layout_job(job);
    let rect = Align2::CENTER_CENTER.anchor_size(center, galley.size());
    painter.galley(rect.min, galley, ink);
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
                let layered = ui.painter().layout_job(toned(glyph, font.clone(), ink));
                assert_eq!(single.size(), layered.size());
                let glyphs = &layered.rows[0].glyphs;
                assert_eq!(glyphs.len(), count);
                for pair in glyphs.windows(2) {
                    assert_eq!(pair[0].pos, pair[1].pos);
                    assert_ne!(pair[0].uv_rect, pair[1].uv_rect);
                }
            }
            assert_eq!(toned(BACK, theme::icon(16.0), ink).text, BACK);
        });
        frame.textures_delta.clear();
    }
}
