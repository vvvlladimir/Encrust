//! The primary with a menu of its other runs at its right, one control on the accent.

use egui::{Align2, CornerRadius, Rect, Response, Ui, WidgetInfo, WidgetType, vec2};

use super::{Skin, focus_ring, hover_mix, sense_for};
use crate::ui::{icon, theme};

/// How wide the part holding the caret stands.
const MENU_W: f32 = 32.0;

/// How far the rule between the two parts stops short of the top and the foot.
const RULE_INSET: f32 = 9.0;

/// Space kept clear either side of the label.
const LABEL_PAD: f32 = 10.0;

/// The one action of a screen, `(text, enabled)`, and at its right a caret in its look opening
/// the other ways to run it, `(tip, menu_enabled)`. Answers the primary's response and the caret's.
pub fn split_primary(
    ui: &mut Ui,
    (text, enabled): (&str, bool),
    (tip, menu_enabled): (&str, bool),
) -> (Response, Response) {
    let size = vec2(ui.available_width(), theme::PRIMARY_H);
    let (rect, whole) = ui.allocate_exact_size(size, egui::Sense::hover());
    let (main_rect, menu_rect) = rect.split_left_right_at_x(rect.right() - MENU_W);
    let main = ui.interact(main_rect, whole.id.with("primary"), sense_for(enabled));
    let menu = ui.interact(menu_rect, whole.id.with("menu"), sense_for(menu_enabled));
    main.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, text));
    menu.widget_info(|| WidgetInfo::labeled(WidgetType::Button, menu_enabled, tip));
    let left = CornerRadius {
        ne: 0,
        se: 0,
        ..theme::R_CONTROL
    };
    let right = CornerRadius {
        nw: 0,
        sw: 0,
        ..theme::R_CONTROL
    };
    let main_ink = paint_part(ui, &main, left, enabled);
    // The caret wears the primary's look, so the control never reads as two buttons.
    let menu_ink = paint_part(ui, &menu, right, enabled);
    paint_label(ui, main_rect, text, main_ink);
    icon::paint(
        ui.painter(),
        menu_rect.center(),
        Align2::CENTER_CENTER,
        icon::CARET_DOWN,
        theme::icon(theme::glyph::CARET),
        menu_ink,
    );
    paint_rule(ui, rect, main_rect.right(), enabled);
    focus_ring(ui, &main, left);
    focus_ring(ui, &menu, right);
    (main, menu.on_hover_text(tip))
}

/// The rule at `x` between the two parts, short of `rect`'s top and foot.
fn paint_rule(ui: &Ui, rect: Rect, x: f32, enabled: bool) {
    let y = egui::Rangef::new(rect.top() + RULE_INSET, rect.bottom() - RULE_INSET);
    let colors = theme::colors();
    let colour = if enabled {
        colors.accent_deep
    } else {
        colors.line
    };
    ui.painter().vline(x, y, egui::Stroke::new(1.0, colour));
}

/// Fills one part on the accent, or in the raised button's off look where it cannot be used;
/// answers the ink to write on it.
fn paint_part(ui: &Ui, response: &Response, radius: CornerRadius, enabled: bool) -> egui::Color32 {
    let skin = if enabled {
        Skin::accent()
    } else {
        Skin::raised_or_off(false)
    };
    let fill = match (enabled, response.is_pointer_button_down_on()) {
        (false, _) => skin.fill,
        (true, true) => skin.pressed,
        (true, false) => hover_mix(ui, response, skin.fill, skin.hovered),
    };
    let stroke = skin
        .border
        .map_or(egui::Stroke::NONE, |border| egui::Stroke::new(1.0, border));
    let painter = ui.painter();
    painter.rect(
        response.rect,
        radius,
        fill,
        stroke,
        egui::StrokeKind::Inside,
    );
    skin.foreground
}

/// `text` in the primary's face, centred in `rect` and cut where it is wider.
fn paint_label(ui: &Ui, rect: Rect, text: &str, ink: egui::Color32) {
    let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), theme::primary(), ink);
    job.wrap =
        egui::text::TextWrapping::truncate_at_width((rect.width() - 2.0 * LABEL_PAD).max(0.0));
    let galley = ui.painter().layout_job(job);
    let at = rect.center() - galley.size() / 2.0;
    ui.painter().galley(at, galley, ink);
}
