//! The figure of a box under a finger: a tap types in it, a swipe sideways turns it, and one up
//! or down is left to the panel it stands in. See `docs/design/touch-bar.md`.

use std::ops::RangeInclusive;

use egui::emath::{self, Numeric};
use egui::{Id, LayerId, Order, Rect, Response, Sense, Ui, pos2, vec2};

use crate::ui::theme;

/// How far a finger goes before its way is read, points.
const READ_AFTER: f32 = 6.0;
/// How far over the box the figure being turned stands, clear of the fingertip, and its plate's
/// height and room at either side, points.
const OVER_BOX: f32 = 18.0;
const PLATE_H: f32 = 36.0;
const PLATE_PAD: f32 = 12.0;

/// A finger down on a box, until its way is read or it lifts.
#[derive(Clone, Copy)]
enum Swipe {
    Down { at: egui::Pos2 },
    Sideways { from_x: f32, from: f64 },
}

/// Whether a finger's way over a box is along it, or `None` while it has gone too little to say.
fn sideways(gone: egui::Vec2) -> Option<bool> {
    (gone.length() > READ_AFTER).then(|| gone.x.abs() > gone.y.abs())
}

/// The figure in place of egui's, which takes a drag any way for its own. Its id is the one the
/// typing box has, so a tap turns into that box.
pub(super) fn figure<N: Numeric>(
    ui: &mut Ui,
    value: &mut N,
    (speed, range): (f64, RangeInclusive<N>),
    decimals: Option<usize>,
) -> Response {
    let decimals = decimals.unwrap_or_else(|| decimals_of::<N>(ui, speed));
    let text = |value: f64| {
        ui.style()
            .number_formatter
            .format(value, decimals..=decimals)
    };
    // Clicks alone, so that the panel's own scrolling has the drag until it turns out sideways.
    let shown = text(value.to_f64());
    let button = egui::Button::new(shown.as_str())
        .wrap_mode(egui::TextWrapMode::Extend)
        .sense(Sense::click())
        .min_size(ui.spacing().interact_size);
    let mut response = ui.add(button);
    if response.clicked() {
        ui.memory_mut(|memory| memory.request_focus(response.id));
        select_all(ui, response.id, &shown);
    }
    let Some(turned) = turned_by(ui, &response, value.to_f64(), speed) else {
        return response;
    };
    let turned = emath::round_to_decimals(turned, decimals);
    let turned = turned.clamp(range.start().to_f64(), range.end().to_f64());
    if turned != value.to_f64() {
        *value = N::from_f64(turned);
        response.mark_changed();
    }
    response
}

/// Has the box typed in at `id` open with all of `text` picked, so the first key replaces it.
fn select_all(ui: &Ui, id: Id, text: &str) {
    use egui::text::{CCursor, CCursorRange};
    let whole = CCursorRange::two(CCursor::default(), CCursor::new(text.chars().count()));
    let mut state = egui::text_edit::TextEditState::default();
    state.cursor.set_char_range(Some(whole));
    state.store(ui.ctx(), id);
}

/// The value a sideways swipe over `response` has come to, from `value` as it began.
fn turned_by(ui: &Ui, response: &Response, value: f64, speed: f64) -> Option<f64> {
    let id = response.id.with("swipe");
    let (pressed, down, at, aim) = ui.input(|input| {
        let pointer = &input.pointer;
        let (pressed, down) = (pointer.any_pressed(), pointer.primary_down());
        (pressed, down, pointer.latest_pos(), input.aim_radius())
    });
    let Some(at) = at.filter(|_| down) else {
        ui.data_mut(|data| data.remove::<Swipe>(id));
        return None;
    };
    if pressed && response.is_pointer_button_down_on() {
        ui.data_mut(|data| data.insert_temp(id, Swipe::Down { at }));
        return None;
    }
    match ui.data(|data| data.get_temp::<Swipe>(id))? {
        Swipe::Down { at: from } => {
            match sideways(at - from) {
                Some(true) => {
                    let swipe = Swipe::Sideways {
                        from_x: at.x,
                        from: value,
                    };
                    ui.data_mut(|data| data.insert_temp(id, swipe));
                    ui.ctx().set_dragged_id(response.id);
                }
                Some(false) => ui.data_mut(|data| data.remove::<Swipe>(id)),
                None => {}
            }
            None
        }
        Swipe::Sideways { from_x, from } => {
            let to = from + f64::from(at.x - from_x) * speed;
            let near = f64::from(aim) * speed.abs();
            // The roundest figure a fingertip can mean, as egui's own drag has it.
            Some(match at.x == from_x {
                true => from,
                false => emath::smart_aim::best_in_range_f64(to - near, to + near),
            })
        }
    }
}

/// As many digits as a drag at `speed` can set.
fn decimals_of<N: Numeric>(ui: &Ui, speed: f64) -> usize {
    if N::INTEGRAL {
        return 0;
    }
    let aim = f64::from(ui.input(egui::InputState::aim_radius));
    (aim / speed.abs()).log10().ceil().clamp(0.0, 15.0) as usize
}

/// The figure being turned in `boxed`, large and over the finger that hides it.
pub(super) fn show_over(ui: &Ui, id: Id, boxed: Rect, text: String) {
    let colors = theme::colors();
    // No area of its own, which would be taken for a tooltip being read.
    let layer = LayerId::new(Order::Tooltip, id.with("swiped"));
    let painter = ui.ctx().layer_painter(layer);
    let figure = painter.layout_no_wrap(text, theme::figures(18.0), colors.text_high);
    let plate = placed(boxed, figure.size().x, ui.ctx().content_rect());
    let ring = egui::Stroke::new(1.0, colors.line);
    let kind = egui::StrokeKind::Inside;
    painter.rect(plate, theme::R_CONTROL, colors.raised, ring, kind);
    let at = plate.center() - figure.size() / 2.0;
    painter.galley(at, figure, colors.text_high);
}

/// The plate of a figure `wide` over `boxed`, moved in to stay on the `screen`.
fn placed(boxed: Rect, wide: f32, screen: Rect) -> Rect {
    let size = vec2(wide + 2.0 * PLATE_PAD, PLATE_H);
    let left = (boxed.center().x - size.x / 2.0).min(screen.right() - size.x);
    let top = boxed.top() - OVER_BOX - size.y;
    let corner = pos2(left.max(screen.left()), top.max(screen.top()));
    Rect::from_min_size(corner, size)
}

#[cfg(test)]
mod tests {
    use egui_kittest::Harness;
    use egui_kittest::kittest::Queryable as _;

    use super::*;
    use crate::ui::fixtures::dressed;
    use crate::ui::widgets::number_field;
    use crate::ui::{Hands, set_hands};

    /// A tall panel that scrolls, its first field 20 mm, how far it is scrolled beside it.
    fn panel() -> Harness<'static, (f32, f32)> {
        set_hands(Hands {
            fingers: true,
            keyboard: false,
        });
        let builder = Harness::builder().with_size(vec2(320.0, 200.0));
        let mut harness = dressed(builder, (20.0_f32, 0.0_f32), |ui, (value, scrolled)| {
            let shown = egui::ScrollArea::vertical().show(ui, |ui| {
                ui.add_space(120.0);
                number_field(ui, "Wall", value, 0.05, 0.0..=50.0, Some(2), 80.0);
                ui.add_space(900.0);
            });
            *scrolled = shown.state.offset.y;
        });
        // What tells egui that the screen is touched, so that a drag scrolls.
        harness.event(egui::Event::Touch {
            device_id: egui::TouchDeviceId(0),
            id: egui::TouchId(1),
            phase: egui::TouchPhase::Start,
            pos: pos2(0.0, 0.0),
            force: None,
        });
        harness.run_steps(3);
        harness
    }

    fn button(harness: &mut Harness<'_, (f32, f32)>, pos: egui::Pos2, pressed: bool) {
        harness.event(egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        });
        harness.run_steps(1);
    }

    /// A finger down on the field, `by` in ten steps, and lifted.
    fn swipe(harness: &mut Harness<'_, (f32, f32)>, by: egui::Vec2) {
        let from = harness.get_by_label("Wall").rect().center();
        harness.event(egui::Event::PointerMoved(from));
        harness.run_steps(2);
        button(harness, from, true);
        for step in 1..=10 {
            let at = from + by * step as f32 / 10.0;
            harness.event(egui::Event::PointerMoved(at));
            harness.run_steps(1);
        }
        button(harness, from + by, false);
        harness.run_steps(2);
    }

    /// BUG: a finger drawing the panel up or down by a field changed its figure instead.
    #[test]
    fn a_swipe_up_over_a_field_scrolls_the_panel_and_leaves_the_figure() {
        let mut harness = panel();
        swipe(&mut harness, vec2(8.0, -60.0));
        let (value, scrolled) = *harness.state();
        assert_eq!(value, 20.0);
        assert!(scrolled > 40.0, "scrolled {scrolled}");
    }

    #[test]
    fn a_swipe_sideways_turns_the_figure_and_leaves_the_panel() {
        let mut harness = panel();
        swipe(&mut harness, vec2(100.0, 9.0));
        let (value, scrolled) = *harness.state();
        // 100 points at 0.05 each, less the few its way is read by.
        assert!((23.5..=25.0).contains(&value), "turned to {value}");
        assert!(scrolled < 10.0, "scrolled {scrolled}");
    }

    #[test]
    fn a_tap_on_a_field_types_in_it() {
        let mut harness = panel();
        harness.get_by_label("Wall").click();
        harness.run_steps(3);
        harness.get_by_label("Wall").type_text("12");
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        assert_eq!(harness.state().0, 12.0, "what was typed takes the place");
    }

    #[test]
    fn the_figure_turned_stands_clear_of_the_finger_and_on_the_screen() {
        let screen = Rect::from_min_size(egui::Pos2::ZERO, vec2(400.0, 700.0));
        let boxed = Rect::from_min_size(pos2(340.0, 500.0), vec2(56.0, 28.0));
        let plate = placed(boxed, 80.0, screen);
        assert!(plate.bottom() < boxed.top() && screen.contains_rect(plate));
        let highest = placed(boxed.translate(vec2(0.0, -495.0)), 80.0, screen);
        assert!(screen.contains_rect(highest), "{highest:?}");
    }
}
