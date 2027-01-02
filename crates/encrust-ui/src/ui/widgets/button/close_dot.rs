//! The red dot an Apple device closes a window by, as its own windows wear it.

use egui::{Pos2, Response, Sense, Stroke, Ui, WidgetInfo, WidgetType, vec2};

use super::focus_ring;
use crate::ui::theme;
use crate::ui::theme::layout::dialog_head::{DOT_D, DOT_HIT_W};

/// The mark's half length and stroke, points: the system's cross inside a 12-point dot.
const MARK_HALF: f32 = 2.4;
const MARK_W: f32 = 1.3;

/// A red dot that closes a window: its mark shows on hover or under a finger, and it greys
/// while the window is not in front.
pub fn close_dot(ui: &mut Ui, tooltip: &str) -> Response {
    let size = vec2(DOT_HIT_W, theme::ICON_SIZE);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, tooltip));
    let dot = &theme::colors().close_dot;
    let in_front = ui.input(|input| input.viewport().focused.unwrap_or(true));
    let near = response.hovered() || response.has_focus();
    let (fill, ring) = match (response.is_pointer_button_down_on(), in_front || near) {
        (true, _) => (dot.pressed, dot.ring),
        (false, true) => (dot.fill, dot.ring),
        (false, false) => (dot.idle, dot.idle_ring),
    };
    let painter = ui.painter();
    painter.circle(rect.center(), DOT_D / 2.0, fill, Stroke::new(0.5, ring));
    if near || crate::ui::by_fingers() {
        paint_mark(ui, rect.center(), Stroke::new(MARK_W, dot.mark));
    }
    focus_ring(ui, &response, theme::R_CONTROL);
    response.on_hover_text(tooltip)
}

fn paint_mark(ui: &Ui, centre: Pos2, stroke: Stroke) {
    let (a, b) = (vec2(MARK_HALF, MARK_HALF), vec2(MARK_HALF, -MARK_HALF));
    ui.painter().line_segment([centre - a, centre + a], stroke);
    ui.painter().line_segment([centre - b, centre + b], stroke);
}
