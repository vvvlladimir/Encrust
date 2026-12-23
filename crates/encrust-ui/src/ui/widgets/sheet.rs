//! A phone's sheet: a card standing on the foot of the window that a finger draws up or away.
//! See `docs/design/ui-screens/narrow.md`.

use egui::{Rect, Response, Sense, Ui, vec2};

use crate::ui::theme;

/// The strip the sheet is held by, and the pill drawn in it.
pub const GRIP_H: f32 = 20.0;
const PILL: egui::Vec2 = vec2(36.0, 4.0);

/// The sheet's frame: a card square at its foot, where the window's edge or the tools are.
pub fn sheet_frame() -> egui::Frame {
    let round = theme::R_PANEL;
    super::card()
        .inner_margin(0)
        .corner_radius(egui::CornerRadius {
            nw: round.nw,
            ne: round.ne,
            ..egui::CornerRadius::ZERO
        })
}

/// The stage's own ground behind the rounded corners of a sheet `height` tall at the foot.
pub fn sheet_ground(ui: &Ui, height: f32) {
    let room = ui.available_rect_before_wrap();
    let behind = room.with_min_y(room.bottom() - height);
    ui.painter()
        .rect_filled(behind, 0.0, theme::colors().sunken);
}

/// The strip across the sheet's top that a drag draws it by.
pub fn sheet_grip(ui: &mut Ui) -> Response {
    // Not focusable: a grip has nothing to do from the keyboard, and the cross closes the sheet.
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), GRIP_H), Sense::DRAG);
    let colors = theme::colors();
    let ink = match response.dragged() {
        true => colors.text_low,
        false => colors.line,
    };
    let pill = Rect::from_center_size(rect.center(), PILL);
    ui.painter().rect_filled(pill, theme::R_PILL, ink);
    response
}
