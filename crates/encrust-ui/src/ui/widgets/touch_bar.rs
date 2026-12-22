//! The hint bar where fingers work the window: what a tap does, and a chip for each thing a
//! mouse would need a key for. See `docs/design/ui-screens.md`, Over the stage.

use egui::{Galley, ScrollArea, Sense, Ui, WidgetInfo, WidgetType, pos2, vec2};
use std::sync::Arc;

use super::help_mark;
use crate::ui::{hover_mix, theme};

/// The bar's height, a chip's, the room at the ends of each and between two, points.
const BAR_H: f32 = 40.0;
const CHIP_H: f32 = 32.0;
const CHIP_PAD: f32 = 12.0;
const GAP: f32 = 4.0;
const WORDS_PAD: f32 = 12.0;
const WORD_GAP: f32 = 5.0;
/// A held chip's plate: the room over and under its words, and the most it is wide, points.
const SAID_PAD: f32 = 8.0;
const SAID_W: f32 = 300.0;

/// One chip: its name, what it does in full, and whether it is held.
pub struct TouchChip<'a> {
    pub name: &'a str,
    pub what: &'a str,
    pub held: bool,
}

/// What a gesture is called and what it does, such as *Tap* and *the model to cut a hole*.
pub type Gesture<'a> = (&'a str, &'a str);

/// A bar of `chips` within `room` points, before them what the `plain` gestures do: the first
/// in words where it fits whole and the bar is not `brief`, else all of them behind a question
/// mark. More chips than fit are swiped to. Answers the chip tapped.
pub fn touch_bar(
    ui: &mut Ui,
    plain: &[Gesture<'_>],
    chips: &[TouchChip<'_>],
    room: f32,
    brief: bool,
) -> Option<usize> {
    let colors = theme::colors();
    let frame = egui::Frame::new()
        .fill(colors.panel)
        .stroke(egui::Stroke::new(1.0, colors.hairline))
        .corner_radius(theme::R_PILL)
        .inner_margin(egui::Margin::symmetric(GAP as i8, 0));
    // The area it stands in offers last frame's width, which would keep the last chip cut.
    ui.set_max_width(room);
    let room = (room - 2.0 * GAP - 2.0).max(0.0);
    let names: Vec<Arc<Galley>> = chips.iter().map(|chip| name_of(ui, chip)).collect();
    let widths = names.iter().map(|name| name.size().x + 2.0 * CHIP_PAD);
    let chips_w: f32 = widths.map(|width| width + GAP).sum();
    let in_words = !brief && fits(ui, plain, room - chips_w);
    let mark_w = match plain.is_empty() || in_words {
        true => 0.0,
        false => CHIP_H + GAP,
    };
    let chips_w = (chips_w - GAP).min(room - mark_w).max(0.0);
    frame
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(GAP, 0.0);
            ui.horizontal(|ui| {
                ui.set_height(BAR_H);
                match plain {
                    [first, ..] if in_words => words(ui, *first),
                    [] => {}
                    _ => mark(ui, plain),
                }
                match chips.is_empty() {
                    true => None,
                    false => chip_row(ui, chips, names, chips_w),
                }
            })
            .inner
        })
        .inner
}

/// The chips in `width` points, swiped along where they want more.
fn chip_row(
    ui: &mut Ui,
    chips: &[TouchChip<'_>],
    names: Vec<Arc<Galley>>,
    width: f32,
) -> Option<usize> {
    ScrollArea::horizontal()
        .id_salt("touch-chips")
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .min_scrolled_width(width)
        .max_width(width)
        .show(ui, |ui| {
            let row = ui.horizontal_centered(|ui| {
                let mut tapped = None;
                for (index, (chip, name)) in chips.iter().zip(names).enumerate() {
                    if touch_chip(ui, chip, name) {
                        tapped = Some(index);
                    }
                }
                tapped
            });
            row.inner
        })
        .inner
}

/// What a held chip makes of a tap or a drag, on a plate of its own beside the bar, wrapped at
/// `most` points.
pub fn touch_said(ui: &mut Ui, what: &str, most: f32) {
    let colors = theme::colors();
    let width = (most.min(SAID_W) - 2.0 * WORDS_PAD).max(0.0);
    let said = (ui.painter()).layout(what.to_owned(), theme::label(), colors.text_high, width);
    let size = said.size() + 2.0 * vec2(WORDS_PAD, SAID_PAD);
    let (rect, response) = ui.allocate_exact_size(size, Sense::hover());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Label, true, what));
    let ring = egui::Stroke::new(1.0, colors.hairline);
    let kind = egui::StrokeKind::Inside;
    (ui.painter()).rect(rect, theme::R_GROUP, colors.panel, ring, kind);
    let at = rect.min + vec2(WORDS_PAD, SAID_PAD);
    ui.painter().galley(at, said, colors.text_high);
}

/// The question mark what the gestures do is read from.
fn mark(ui: &mut Ui, plain: &[Gesture<'_>]) {
    let said: Vec<String> = (plain.iter())
        .map(|(gesture, what)| format!("{gesture} {what}"))
        .collect();
    let cell = egui::Layout::centered_and_justified(egui::Direction::LeftToRight);
    ui.allocate_ui_with_layout(vec2(CHIP_H, BAR_H), cell, |ui| help_mark(ui, &said));
}

fn name_of(ui: &Ui, chip: &TouchChip<'_>) -> Arc<Galley> {
    let colors = theme::colors();
    let ink = match chip.held {
        true => colors.accent_soft,
        false => colors.text_high,
    };
    (ui.painter()).layout_no_wrap(chip.name.to_owned(), theme::label(), ink)
}

/// The first of `plain` in words, its gesture and what it does.
fn laid_out(ui: &Ui, (gesture, what): Gesture<'_>) -> [Arc<Galley>; 2] {
    let colors = theme::colors();
    [
        (gesture, theme::hint_key(), colors.text_high),
        (what, theme::label(), colors.text_mid),
    ]
    .map(|(text, font, ink)| (ui.painter()).layout_no_wrap(text.to_owned(), font, ink))
}

fn words_w(words: &[Arc<Galley>; 2]) -> f32 {
    2.0 * WORDS_PAD + WORD_GAP + words.iter().map(|word| word.size().x).sum::<f32>()
}

fn fits(ui: &Ui, plain: &[Gesture<'_>], room: f32) -> bool {
    (plain.first()).is_some_and(|first| words_w(&laid_out(ui, *first)) <= room)
}

fn words(ui: &mut Ui, gesture: Gesture<'_>) {
    let words = laid_out(ui, gesture);
    let (rect, _) = ui.allocate_exact_size(vec2(words_w(&words), BAR_H), Sense::hover());
    let mut left = rect.left() + WORDS_PAD;
    for word in words {
        let size = word.size();
        let top = rect.center().y - size.y / 2.0;
        (ui.painter()).galley(pos2(left, top), word, theme::colors().text_mid);
        left += size.x + WORD_GAP;
    }
}

fn touch_chip(ui: &mut Ui, chip: &TouchChip<'_>, name: Arc<Galley>) -> bool {
    let colors = theme::colors();
    let size = vec2(name.size().x + 2.0 * CHIP_PAD, CHIP_H);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, chip.held, chip.name));
    let fill = match chip.held {
        true => colors.accent_wash,
        false => hover_mix(ui, &response, colors.raised, colors.hover),
    };
    ui.painter().rect_filled(rect, theme::R_PILL, fill);
    let at = rect.center() - name.size() / 2.0;
    ui.painter().galley(at, name, colors.text_high);
    response.on_hover_text(chip.what).clicked()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::widgets::fixtures;

    const CHIPS: [TouchChip<'static>; 2] = [
        TouchChip {
            name: "Remove",
            what: "remove",
            held: false,
        },
        TouchChip {
            name: "Steps",
            what: "in steps",
            held: true,
        },
    ];

    const TAP: [Gesture<'static>; 1] = [("Tap", "the model to cut a hole")];

    fn width(plain: &[Gesture<'_>], chips: &[TouchChip<'_>], room: f32, brief: bool) -> f32 {
        let mut width = 0.0;
        fixtures::frame(&fixtures::context(), egui::RawInput::default(), |ui| {
            let shown = ui.scope(|ui| touch_bar(ui, plain, chips, room, brief));
            width = shown.response.rect.width();
        });
        width
    }

    #[test]
    fn a_touch_bar_says_what_a_tap_does_in_words_only_where_they_fit_whole() {
        let marked = width(&TAP, &CHIPS, 1000.0, true);
        let in_words = width(&TAP, &CHIPS, 1000.0, false);
        assert!(in_words > marked + 50.0, "{in_words} against {marked}");
        let short = width(&TAP, &CHIPS, in_words - 10.0, false);
        assert!((short - marked).abs() < 1.0, "{short} against {marked}");
    }

    #[test]
    fn a_touch_bar_never_outgrows_its_room() {
        for (chips, room) in [(&CHIPS[..], 100.0), (&CHIPS[..], 250.0), (&[][..], 60.0)] {
            let drawn = width(&TAP, chips, room, false);
            assert!(drawn <= room + 0.5, "{drawn} in {room}");
        }
    }
}
