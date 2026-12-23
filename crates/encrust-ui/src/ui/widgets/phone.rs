//! What a window over the plate draws otherwise with little width: buttons that keep their
//! glyph alone, their words in the tooltip. See `docs/design/ui-screens/narrow.md`.

use egui::{Context, Response, Ui};

use super::{
    Confirm, Inline, SquareLook, bin_button, confirm_button, icon_button, inline_button,
    quiet_button,
};
use crate::ui::theme;

/// Room a dialog leaves at either side of the screen, its own margin counted in.
const DIALOG_SIDE: f32 = 30.0;

/// Whether the window is a phone's width.
pub fn on_phone(ctx: &Context) -> bool {
    ctx.content_rect().width() < theme::PHONE_W
}

/// Whether the window is a phone's, upright or on its side.
pub fn small_screen(ctx: &Context) -> bool {
    let screen = ctx.content_rect();
    on_phone(ctx) || is_short(screen.height() - theme::TOP_BAR_H)
}

/// Whether a stage `height` points tall is too low for its cards one over another.
pub fn is_short(height: f32) -> bool {
    height < theme::layout::phone::SHORT_H
}

/// How wide the layer strip's card is.
pub fn layer_strip_w(ctx: &Context) -> f32 {
    match small_screen(ctx) {
        true => theme::LAYER_STRIP_SMALL_W,
        false => theme::LAYER_STRIP_W,
    }
}

/// How wide a dialog wanting `wanted` points is drawn: the screen may have less.
pub fn dialog_width(ctx: &Context, wanted: f32) -> f32 {
    let screen = ctx.content_rect().width();
    wanted.min(screen - 2.0 * DIALOG_SIDE).max(0.0)
}

/// Whether a window's bar has room for its actions in words, in any language.
fn has_room(ctx: &Context) -> bool {
    ctx.content_rect().width() >= theme::WIDE_W
}

/// A lesser action of a window's bar, a glyph alone in a narrow window.
pub fn bar_button(ui: &mut Ui, glyph: &str, text: &str, enabled: bool) -> Response {
    if has_room(ui.ctx()) {
        return quiet_button(ui, glyph, text, false, enabled);
    }
    ui.add_enabled_ui(enabled, |ui| icon_button(ui, glyph, text))
        .inner
}

/// A bar's action that cannot be undone, taken by a second press. Answers that press.
pub fn bar_confirm(ui: &mut Ui, confirm: &Confirm<'_>) -> bool {
    if has_room(ui.ctx()) {
        return confirm_button(ui, confirm);
    }
    let tooltip = match confirm.tooltip {
        "" => confirm.text,
        cost => cost,
    };
    let look = SquareLook::Quiet;
    bin_button(ui, theme::BUTTON_H, look, tooltip, confirm.enabled)
}

/// A button beside a page's name, a glyph alone on a phone.
pub fn heading_button(ui: &mut Ui, glyph: &str, text: &str) -> Response {
    match on_phone(ui.ctx()) {
        true => icon_button(ui, glyph, text),
        false => inline_button(ui, Inline::new(text).glyph(glyph)),
    }
}
