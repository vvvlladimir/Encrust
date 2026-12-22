use egui::Color32;

use crate::i18n::tr;
use crate::panels::{CARD_STROKE, Window};
use crate::shortcuts::{self, Action};
use crate::ui::theme::layout::phone::TOOL_W;
use crate::ui::theme::layout::tool_rail::{NAMED_MAX_W, NAMED_MIN_W};
use crate::ui::{RailButton, icon, rail_button, theme, vertical_hairline};
use crate::workspace::Tool;

/// What the row takes besides its buttons: its padding, the gaps and the rules.
fn chrome() -> f32 {
    let tools: usize = Tool::RAIL.iter().map(|group| group.len()).sum();
    let rules = Tool::RAIL.len() - 1;
    2.0 * theme::TOOLBAR_PAD
        + (tools - 1 - rules) as f32 * theme::ICON_GAP
        + rules as f32 * (2.0 * theme::BUTTON_GAP + 1.0)
}

/// How the row fits `width`: named buttons share it up to `NAMED_MAX_W` each; under
/// `NAMED_MIN_W` each, the glyphs stand alone in squares.
#[derive(Debug, Clone, PartialEq)]
pub struct Fit {
    buttons_w: Vec<f32>,
    button_h: f32,
    labelled: bool,
    /// Whether the row is swiped, so the tool in hand has to be brought into view.
    scrolls: bool,
}

impl Fit {
    /// The row's glyphs alone, whatever `width` it has.
    pub fn glyphs(width: f32) -> Self {
        let count = Tool::on_rail().count();
        let share = ((width - chrome()) / count as f32).max(0.0);
        Self::squares(share, count)
    }

    /// Buttons named however little room there is, for a row that scrolls: as wide as leaves
    /// the last one in `width` cut through its middle, so that the row shows it goes on.
    fn named(width: f32) -> Self {
        let room = width - theme::TOOLBAR_PAD - 2.0 * theme::BUTTON_GAP - 1.0;
        let step = TOOL_W + theme::ICON_GAP;
        let whole = (room / step - 0.5).floor().max(1.0);
        let button_w = (room / (whole + 0.5) - theme::ICON_GAP).max(TOOL_W);
        Self {
            buttons_w: vec![button_w; Tool::on_rail().count()],
            button_h: theme::RAIL_BUTTON_H,
            labelled: true,
            scrolls: true,
        }
    }

    fn into(width: f32, count: usize) -> Self {
        let share = ((width - chrome()) / count as f32).max(0.0);
        if share < NAMED_MIN_W {
            return Self::squares(share, count);
        }
        Self {
            buttons_w: vec![share.min(NAMED_MAX_W); count],
            button_h: theme::RAIL_BUTTON_H,
            labelled: true,
            scrolls: false,
        }
    }

    fn squares(share: f32, count: usize) -> Self {
        let side = share.min(theme::RAIL_ICON_H);
        Self {
            buttons_w: vec![side; count],
            button_h: side,
            labelled: false,
            scrolls: false,
        }
    }

    /// The row's width with its buttons standing, padding included.
    fn width(&self) -> f32 {
        chrome() + self.buttons_w.iter().sum::<f32>()
    }
}

/// How wide the tool row is given `room`: as wide as its buttons, never wider than `room`.
fn width(room: f32) -> f32 {
    Fit::into(room, Tool::on_rail().count()).width().min(room)
}

/// The tool row over the stage, at most `room` points wide: every tool in the order a
/// plate is worked, a rule between each group (ADR 0382).
pub fn ui(ui: &mut egui::Ui, window: &mut Window, room: f32) {
    let fit = Fit::into(room, Tool::on_rail().count());
    ui.set_width(width(room));
    fitted(ui, window, &fit);
}

/// The row along a phone's foot, its names kept and what does not fit reached by a swipe, a
/// drag of the mouse or its wheel.
pub fn scrolled(ui: &mut egui::Ui, window: &mut Window) {
    let width = ui.available_width();
    ui.style_mut().always_scroll_the_only_direction = true;
    egui::ScrollArea::horizontal()
        .scroll_source(egui::scroll_area::ScrollSource::ALL)
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| fitted(ui, window, &Fit::named(width)));
}

/// The row with its buttons as `fit` sizes them.
pub fn fitted(ui: &mut egui::Ui, window: &mut Window, fit: &Fit) {
    // The row's rect is last frame's: the digits show while the pointer is anywhere on it.
    let row_id = ui.id().with("tool-row");
    let last_row = ui.data(|data| data.get_temp::<egui::Rect>(row_id));
    let keys = last_row.is_some_and(|row| ui.rect_contains_pointer(row));
    let row = egui::Frame::new()
        .inner_margin(theme::TOOLBAR_PAD)
        .show(ui, |ui| tools(ui, window, fit, keys))
        .response
        .rect;
    ui.data_mut(|data| data.insert_temp(row_id, row));
}

fn tools(ui: &mut egui::Ui, window: &mut Window, fit: &Fit, keys: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let mut widths = fit.buttons_w.iter();
        for (index, group) in Tool::RAIL.into_iter().enumerate() {
            if index > 0 {
                ui.add_space(theme::BUTTON_GAP);
                vertical_hairline(ui, fit.button_h);
                ui.add_space(theme::BUTTON_GAP);
            }
            for (place, (tool, &w)) in group.iter().zip(&mut widths).enumerate() {
                if place > 0 {
                    ui.add_space(theme::ICON_GAP);
                }
                let size = egui::vec2(w, fit.button_h);
                ui.allocate_ui(size, |ui| button(ui, window, *tool, fit, keys));
            }
        }
    });
}

/// The button that puts the models card out over a narrow stage, as tall as the row's own in
/// `fit` and as wide as the layer strip; lit while the card is `out`. Answers whether it was
/// pressed.
pub fn models_button(ui: &mut egui::Ui, fit: &Fit, count: usize, out: bool) -> bool {
    let name = tr!("models-title");
    let button = RailButton {
        glyph: icon::MODEL,
        name: &name,
        tooltip: &tr!("models-button", count = count),
        labelled: false,
        active: out,
        badge: None,
        key: None,
    };
    let width = theme::LAYER_STRIP_W - 2.0 * (theme::TOOLBAR_PAD + CARD_STROKE);
    egui::Frame::new()
        .inner_margin(theme::TOOLBAR_PAD)
        .show(ui, |ui| {
            let size = egui::vec2(width, fit.button_h);
            ui.allocate_ui(size, |ui| rail_button(ui, &button)).inner
        })
        .inner
        .clicked()
}

fn button(ui: &mut egui::Ui, window: &mut Window, tool: Tool, fit: &Fit, keys: bool) {
    let (name, tooltip) = (tool.label(), shortcuts::tooltip(Action::Pick(tool)));
    let key = keys.then(|| shortcuts::text(Action::Pick(tool)));
    let button = RailButton {
        glyph: tool.glyph(),
        name: &name,
        tooltip: &tooltip,
        labelled: fit.labelled,
        active: window.tool.card() == tool && in_use(window),
        badge: badge(ui.ctx(), window, tool),
        key: key.as_deref(),
    };
    let response = rail_button(ui, &button);
    if fit.scrolls && button.active {
        follow(&response, tool);
    }
    if response.clicked() {
        shortcuts::pick(window, tool);
    }
}

/// Brings the button of a `tool` just taken in hand into the view of a row that scrolls.
fn follow(response: &egui::Response, tool: Tool) {
    let id = egui::Id::new("tool-row-shown");
    let shown = response.ctx.data(|data| data.get_temp::<Tool>(id));
    if shown != Some(tool) {
        response.scroll_to_me(None);
        response.ctx.data_mut(|data| data.insert_temp(id, tool));
    }
}

/// Whether the tool in hand counts as chosen: a narrow window with its card away has none.
fn in_use(window: &Window) -> bool {
    window.view.options.narrow.is_none() || window.view.options.inspector
}

/// The dot a tool carries while it has something the user must deal with. Only Repair,
/// Drain and Check carry one, so a dot is never noise; see `docs/decisions/0218`, `0354`.
fn badge(ctx: &egui::Context, window: &Window, tool: Tool) -> Option<Color32> {
    let colors = theme::colors();
    match tool {
        Tool::Repair => {
            (crate::repair::broken_on_the_plate(&window.doc.scene) > 0).then_some(colors.warn)
        }
        Tool::Drain => window
            .doc
            .scene
            .targets()
            .any(|object| !object.traps.found().is_empty())
            .then_some(colors.danger),
        Tool::Check => super::inspector::check_badge(ctx, window),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The row's width at which each of nine buttons gets `share`.
    fn row_w(share: f32) -> f32 {
        chrome() + 9.0 * share
    }

    #[test]
    fn a_row_short_of_room_shares_it_equally_among_named_buttons() {
        let share = (NAMED_MIN_W + NAMED_MAX_W) / 2.0;
        let fit = Fit::into(row_w(share), 9);
        assert!(fit.labelled);
        assert!(
            fit.buttons_w.iter().all(|&w| (w - share).abs() < 1e-3),
            "{:?}",
            fit.buttons_w
        );
        assert_eq!(fit.button_h, theme::RAIL_BUTTON_H);
    }

    #[test]
    fn under_fifty_six_points_a_tool_the_names_go() {
        let fit = Fit::into(row_w(NAMED_MIN_W - 1.0), 9);
        assert!(!fit.labelled);
        assert!(
            fit.buttons_w
                .iter()
                .all(|&w| (w - theme::RAIL_ICON_H).abs() < 1e-4),
            "every button a {} square, got {:?}",
            theme::RAIL_ICON_H,
            fit.buttons_w
        );
    }

    #[test]
    fn a_row_short_of_nine_squares_shrinks_them_and_never_below_nought() {
        let squeezed = Fit::into(row_w(theme::RAIL_ICON_H - 2.0), 9);
        assert!((squeezed.button_h - (theme::RAIL_ICON_H - 2.0)).abs() < 1e-4);
        assert_eq!(Fit::into(0.0, 9).button_h, 0.0);
    }

    #[test]
    fn glyphs_alone_stay_small_squares_however_wide_the_window() {
        for width in [500.0, 800.0] {
            let fit = Fit::glyphs(width);
            assert!(!fit.labelled);
            assert!((fit.width() - row_w(theme::RAIL_ICON_H)).abs() < 1e-3);
        }
        assert!(Fit::glyphs(300.0).width() <= 300.0 + 1e-3);
    }

    /// BUG: a phone's row ended flush with a tool's edge, as if there were no more of them.
    #[test]
    fn a_row_that_scrolls_shows_half_of_the_next_tool() {
        for width in [320.0, 375.0, 402.0, 440.0] {
            let button_w = Fit::named(width).buttons_w[0];
            assert!(button_w >= TOOL_W, "{button_w} at {width}");
            let before = theme::TOOLBAR_PAD + 2.0 * theme::BUTTON_GAP + 1.0;
            let shown = (width - before) / (button_w + theme::ICON_GAP);
            let cut = shown.fract();
            assert!((0.4..0.6).contains(&cut), "{shown} tools at {width}");
        }
    }

    #[test]
    fn named_buttons_grow_no_wider_than_their_cap() {
        let room = row_w(NAMED_MAX_W) + 400.0;
        let fit = Fit::into(room, 9);
        assert!(
            fit.buttons_w
                .iter()
                .all(|&w| (w - NAMED_MAX_W).abs() < 1e-4),
            "every button {NAMED_MAX_W} wide, got {:?}",
            fit.buttons_w
        );
        assert!((width(room) - row_w(NAMED_MAX_W)).abs() < 1e-3);
    }

    #[test]
    fn glyphs_with_room_to_spare_take_only_their_squares() {
        let room = row_w(theme::RAIL_ICON_H) + 20.0;
        assert!(!Fit::into(room, 9).labelled);
        assert!((width(room) - row_w(theme::RAIL_ICON_H)).abs() < 1e-3);
    }

    /// What the row is given in a window of `width`: the stage between the inspector and
    /// the models card at their defaults, less the layer strip, the gaps and the outlines.
    fn row_in_window(width: f32) -> f32 {
        let cards = theme::INSPECTOR_W + theme::SCENE_W + theme::LAYER_STRIP_W;
        width - cards - 5.0 * theme::FLOAT_GAP - 6.0
    }

    #[test]
    fn the_names_show_in_a_window_of_1280_and_go_in_the_least_one() {
        assert!(Fit::into(row_in_window(1280.0), 9).labelled);
        assert!(!Fit::into(row_in_window(theme::WIDE_W), 9).labelled);
    }

    /// BUG: Check's dot waited for the layers, read only with Check open, so two models
    /// standing into each other left the rail quiet.
    #[test]
    fn check_carries_a_dot_while_two_models_meet_and_drops_it_once_they_part() {
        use core_geometry::Vec3;

        use crate::scene::fixtures::scene_of_boxes;
        use crate::state::{Doc, Machine, Tools, View};
        use crate::workspace::Mode;

        let mut doc = Doc {
            scene: scene_of_boxes(&[
                (Vec3::ZERO, Vec3::splat(10.0)),
                (Vec3::new(5.0, 2.0, 0.0), Vec3::new(15.0, 8.0, 10.0)),
            ]),
            ..Doc::default()
        };
        let (mut mode, mut tool) = (Mode::default(), Tool::Position);
        let (mut view, mut tools, mut machine) = (
            View::framing(&doc.plate),
            Tools::default(),
            Machine::default(),
        );
        let ctx = egui::Context::default();
        let mut dot = |doc: &mut Doc| {
            doc.meeting.settle(&doc.scene);
            let window = Window {
                mode: &mut mode,
                tool: &mut tool,
                doc,
                view: &mut view,
                tools: &mut tools,
                machine: &mut machine,
            };
            badge(&ctx, &window, Tool::Check)
        };
        assert_eq!(dot(&mut doc), Some(theme::colors().danger));
        doc.scene.objects_mut()[1].transform.translation.x += 20.0;
        assert_eq!(dot(&mut doc), None, "the boxes stand 10 mm apart");
    }
}
