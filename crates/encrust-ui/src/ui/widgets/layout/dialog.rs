use egui::{Align2, Frame, RichText, Ui, vec2};

use crate::i18n::tr;
use crate::ui::icon;
use crate::ui::theme;
use crate::ui::theme::layout::dialog_head::DOT_GAP;
use crate::ui::theme::motion;
use crate::ui::widgets::button::close_dot;
use crate::ui::widgets::icon_button;

/// The title row of a window over the plate: its glyph if any, its name, and the way out.
/// Answers whether the way out was taken.
pub fn dialog_head(ui: &mut Ui, glyph: &str, title: &str) -> bool {
    titled(ui, (glyph, title), false).closed
}

/// What a window's title row was asked for: to close, or back from a page to its list.
pub(in crate::ui::widgets) struct HeadAsked {
    pub closed: bool,
    pub back: bool,
}

/// The title row, with the way back before the name where `back`. An Apple device closes
/// at the row's left end, as its own windows do; any other at the right.
pub(in crate::ui::widgets) fn titled(
    ui: &mut Ui,
    (glyph, title): (&str, &str),
    back: bool,
) -> HeadAsked {
    let apple = ui.ctx().os().is_mac();
    ui.horizontal(|ui| {
        let mut closed = apple && close_dot(ui, &close_tip()).clicked();
        if apple {
            ui.add_space(DOT_GAP);
        }
        let went_back = back && icon_button(ui, icon::BACK, &tr!("dialog-back")).clicked();
        let after = if apple {
            0.0
        } else {
            theme::ICON_SIZE + ui.spacing().item_spacing.x
        };
        name(ui, (glyph, title), back, after);
        if !apple {
            closed = ui
                .with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    icon_button(ui, icon::CANCEL, &close_tip()).clicked()
                })
                .inner;
        }
        HeadAsked {
            closed,
            back: went_back,
        }
    })
    .inner
}

/// The window's glyph, where it has one, and its name, wrapped to leave `after` points free.
fn name(ui: &mut Ui, (glyph, title): (&str, &str), back: bool, after: f32) {
    let colors = theme::colors();
    // After the way back the name keeps the place a glyph would take.
    if !glyph.is_empty() || back {
        ui.label(
            RichText::new(glyph)
                .font(theme::icon(theme::glyph::SQUARE))
                .color(colors.text_low),
        );
        ui.add_space(2.0);
    }
    let room = (ui.available_width() - after).max(0.0);
    let fits = super::text_w(ui.painter(), title, theme::dialog_title()) <= room;
    let title = RichText::new(title)
        .font(theme::dialog_title())
        .color(colors.text_high);
    if fits {
        ui.label(title);
    } else {
        ui.allocate_ui(vec2(room, 0.0), |ui| ui.add(egui::Label::new(title).wrap()));
    }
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
    let below = dialog_room(ctx).center().y - ctx.content_rect().center().y;
    placed(
        ctx,
        id,
        margin,
        (Align2::CENTER_CENTER, below),
        theme::SCRIM_SHARE,
    )
}

/// Keeps windows over the plate out of the `band_h` points at the window's top where the
/// system's own window buttons stand: the Mac app's top bar, out of full screen (ADR 0217).
pub fn keep_clear_of_system_buttons(ctx: &egui::Context, band_h: f32) {
    ctx.data_mut(|data| data.insert_temp(band_id(), band_h));
}

/// The part of the screen a window over the plate is laid out in.
pub fn dialog_room(ctx: &egui::Context) -> egui::Rect {
    let band_h = ctx.data(|data| data.get_temp::<f32>(band_id()));
    let screen = ctx.content_rect();
    let clear = ctx.viewport_rect().top() + band_h.unwrap_or(0.0);
    screen.with_min_y(screen.top().max(clear))
}

fn band_id() -> egui::Id {
    egui::Id::new("system-buttons-band")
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

#[cfg(test)]
mod tests {
    use egui::os::OperatingSystem::{self, Android, IOS, Mac, Nix, Windows};
    use egui_kittest::kittest::Queryable as _;

    use super::*;
    use crate::ui::fixtures::dressed;

    fn head_on(os: OperatingSystem) -> egui_kittest::Harness<'static, bool> {
        let builder = egui_kittest::Harness::builder()
            .with_size(vec2(480.0, 48.0))
            .with_os(os);
        let mut harness = dressed(builder, false, |ui, closed| {
            *closed |= dialog_head(ui, "", "Settings");
        });
        harness.run_steps(2);
        harness
    }

    /// Whether the way out stands left of the title on `os`.
    fn closes_left_on(os: OperatingSystem) -> bool {
        let harness = head_on(os);
        let close = harness.get_by_label(&close_tip()).rect();
        close.right() <= harness.get_by_label("Settings").rect().left()
    }

    fn page_row(os: OperatingSystem) -> egui_kittest::Harness<'static, (bool, bool)> {
        let builder = egui_kittest::Harness::builder()
            .with_size(vec2(375.0, 48.0))
            .with_os(os);
        let mut harness = dressed(builder, (false, false), |ui, asked| {
            let row = titled(ui, ("", "Settings"), true);
            *asked = (asked.0 | row.closed, asked.1 | row.back);
        });
        harness.run_steps(2);
        harness
    }

    #[test]
    fn an_apple_device_closes_a_window_left_of_its_title() {
        for os in [Mac, IOS] {
            assert!(closes_left_on(os), "{os:?}");
        }
    }

    #[test]
    fn other_systems_close_a_window_right_of_its_title() {
        for os in [Windows, Nix, Android] {
            assert!(!closes_left_on(os), "{os:?}");
        }
    }

    #[test]
    fn the_way_out_closes_the_window_on_every_system() {
        for os in [Mac, IOS, Windows, Nix, Android] {
            let mut harness = head_on(os);
            harness.get_by_label(&close_tip()).click();
            harness.run_steps(2);
            assert!(*harness.state(), "{os:?}");
        }
    }

    #[test]
    fn on_a_page_the_way_back_stands_before_the_title() {
        let harness = page_row(Nix);
        let back = harness.get_by_label(&tr!("dialog-back")).rect();
        assert!(back.right() <= harness.get_by_label("Settings").rect().left());
    }

    #[test]
    fn on_a_page_the_way_back_does_not_close() {
        for os in [Mac, Nix] {
            let mut harness = page_row(os);
            harness.get_by_label(&tr!("dialog-back")).click();
            harness.run_steps(2);
            assert_eq!(*harness.state(), (false, true), "{os:?}");
        }
    }

    #[test]
    fn on_a_page_an_apple_device_closes_before_the_way_back() {
        let harness = page_row(IOS);
        let close = harness.get_by_label(&close_tip()).rect();
        let back = harness.get_by_label(&tr!("dialog-back")).rect();
        assert!(close.right() <= back.left(), "the dot first, then back");
    }

    #[test]
    fn a_long_title_wraps_within_its_row_and_clear_of_the_way_out() {
        let title = "Tempo não contabilizado de uma impressão concluída";
        for os in [Mac, Nix] {
            let builder = egui_kittest::Harness::builder()
                .with_size(vec2(400.0, 120.0))
                .with_os(os);
            let mut harness = dressed(builder, (), |ui, ()| {
                ui.set_width(200.0);
                dialog_head(ui, "", title);
            });
            harness.run_steps(2);
            let name = harness.get_by_label(title).rect();
            let close = harness.get_by_label(&close_tip()).rect();
            assert!(name.right() <= 200.0, "{os:?}: {name:?} within the row");
            assert!(
                !name.intersects(close),
                "{os:?}: {name:?} clear of {close:?}"
            );
        }
    }

    #[test]
    fn a_window_over_the_plate_keeps_clear_of_the_system_buttons() {
        use crate::ui::window_frame::{Pane, show};
        for size in [vec2(402.0, 780.0), vec2(1000.0, 600.0)] {
            let builder = egui_kittest::Harness::builder().with_size(size);
            let mut harness = dressed(builder, (), |ui, ()| {
                keep_clear_of_system_buttons(ui.ctx(), 44.0);
                show(
                    ui.ctx(),
                    "settings",
                    ("", "Settings"),
                    Pane::List,
                    |_, _, _| {},
                );
            });
            harness.run();
            let id = egui::Id::new("settings");
            let window = harness.ctx.memory(|memory| memory.area_rect(id));
            let window = window.expect("the window is drawn");
            assert!(window.top() >= 44.0, "{size:?}: {window:?} under the band");
            assert!(
                window.bottom() <= size.y,
                "{size:?}: {window:?} on the screen"
            );
        }
    }
}
