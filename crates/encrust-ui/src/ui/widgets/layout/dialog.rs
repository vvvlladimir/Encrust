use egui::{Align2, Frame, RichText, Ui, vec2};

use crate::i18n::tr;
use crate::ui::theme;
use crate::ui::theme::motion;

/// The title row of a window over the plate: its glyph, its name, and the way out.
/// Answers whether the way out was taken.
pub fn dialog_head(ui: &mut Ui, glyph: &str, title: &str) -> bool {
    let colors = theme::colors();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(glyph)
                .font(theme::icon(theme::glyph::SQUARE))
                .color(colors.text_low),
        );
        ui.add_space(2.0);
        ui.label(
            RichText::new(title)
                .font(theme::dialog_title())
                .color(colors.text_high),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            crate::ui::widgets::icon_button(ui, crate::ui::icon::CANCEL, &close_tip()).clicked()
        })
        .inner
    })
    .inner
}

/// What the cross of a window says, with its key where there is one to press.
pub fn close_tip() -> String {
    match crate::ui::has_keys() {
        true => tr!("dialog-close"),
        false => tr!("dialog-close-touch"),
    }
}

/// A window over the plate: on the panel's fill, ringed in `line`, `margin` inside it, over
/// the stage dimmed by the scrim; both come in by `OPEN`, the window rising as it does.
pub fn dialog(ctx: &egui::Context, id: egui::Id, margin: i8) -> egui::Modal {
    placed(
        ctx,
        id,
        margin,
        (Align2::CENTER_CENTER, 0.0),
        theme::SCRIM_SHARE,
    )
}

/// The same hanging `top` points under the window's top over a lighter scrim, as Find does.
pub fn palette_dialog(ctx: &egui::Context, id: egui::Id, top: f32) -> egui::Modal {
    placed(
        ctx,
        id,
        0,
        (Align2::CENTER_TOP, top),
        theme::FIND_SCRIM_SHARE,
    )
}

fn placed(
    ctx: &egui::Context,
    id: egui::Id,
    margin: i8,
    (anchor, top): (Align2, f32),
    scrim_share: f32,
) -> egui::Modal {
    let came_in = motion::appear(ctx, id.with("dialog"));
    let lift = vec2(0.0, top + motion::LIFT_PT * (1.0 - came_in));
    let scrim = theme::scrim(scrim_share * came_in);
    let area = egui::Modal::default_area(id).anchor(anchor, lift);
    scrim_under_notch(ctx, area.layer(), scrim);
    egui::Modal::new(id)
        .area(area)
        .frame(dialog_frame().inner_margin(egui::Margin::same(margin)))
        .backdrop_color(scrim)
}

/// The scrim over what a phone's notch takes of the sides and the home indicator of
/// the foot, which egui's own stops short of.
fn scrim_under_notch(ctx: &egui::Context, layer: egui::LayerId, scrim: egui::Color32) {
    let (whole, clear) = (ctx.viewport_rect(), ctx.content_rect());
    let painter = egui::Painter::new(ctx.clone(), layer, whole);
    let sides = [
        whole.with_max_x(clear.left()),
        whole.with_min_x(clear.right()),
        clear.with_min_y(clear.bottom()).with_max_y(whole.bottom()),
    ];
    for side in sides.into_iter().filter(|side| side.is_positive()) {
        painter.rect_filled(side, 0.0, scrim);
    }
}

fn dialog_frame() -> Frame {
    Frame::new()
        .fill(theme::colors().panel)
        .stroke(egui::Stroke::new(1.0, theme::colors().line))
        .corner_radius(theme::R_PANEL)
        .shadow(theme::window_shadow())
}
