//! A verdict in a block on a wash of its state's colour, and the same verdict as a way to
//! what it is about.

use egui::{Frame, RichText, Ui};

use super::text::paragraph;
use crate::ui::theme;

/// A verdict that has to be seen before anything else in its block, on a wash of `tint`:
/// a glyph in `tint`, the verdict in plain ink, and a line saying what to do about it.
pub fn notice(ui: &mut Ui, glyph: &str, tint: egui::Color32, title: &str, why: &str) {
    _ = notice_frame(ui, glyph, tint, (title, why));
}

/// The same verdict as a way to what it is about: a click on it goes there.
pub fn notice_go(
    ui: &mut Ui,
    glyph: &str,
    tint: egui::Color32,
    title: &str,
    why: &str,
) -> egui::Response {
    let shown = notice_frame(ui, glyph, tint, (title, why));
    let response = ui.interact(shown.rect, shown.id, egui::Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    crate::ui::widgets::focus_ring(ui, &response, theme::R_CONTROL);
    response.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn notice_frame(
    ui: &mut Ui,
    glyph: &str,
    tint: egui::Color32,
    (title, why): (&str, &str),
) -> egui::Response {
    let colors = theme::colors();
    Frame::new()
        .fill(wash_of(tint))
        .corner_radius(theme::R_CONTROL)
        .inner_margin(egui::Margin::symmetric(10, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                ui.label(
                    RichText::new(glyph)
                        .font(theme::icon(theme::glyph::BUTTON))
                        .color(tint),
                );
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    paragraph(
                        ui,
                        RichText::new(title)
                            .font(theme::label())
                            .color(colors.text_high),
                    );
                    paragraph(
                        ui,
                        RichText::new(why)
                            .font(theme::small())
                            .color(colors.text_mid),
                    );
                });
            });
        })
        .response
}

/// The palette's wash of a state colour, so a verdict reads in its state at a glance.
fn wash_of(tint: egui::Color32) -> egui::Color32 {
    let colors = theme::colors();
    [
        (colors.warn, colors.warn_wash),
        (colors.danger, colors.danger_wash),
        (colors.ok, colors.ok_wash),
        (colors.accent, colors.accent_wash),
    ]
    .into_iter()
    .find_map(|(state, wash)| (state == tint).then_some(wash))
    .unwrap_or(colors.raised)
}
