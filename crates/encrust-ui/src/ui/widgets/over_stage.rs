//! The notices stacked over the stage's foot. See `docs/design/ui-screens.md`, Over the stage.

use egui::{Align, Layout, Response, RichText, Sense, Ui, vec2};

use super::button::{Skin, filled_button};
use super::{card, icon_button, progress_bar, quiet_button, small_icon_button};
use crate::i18n::tr;
use crate::ui::theme::layout::stage_notice::HEIGHT as NOTICE_H;
use crate::ui::{icon, theme, theme::motion};

/// What was pressed on a [`notice_card`] or a [`notice_card_beside`].
#[derive(Default)]
pub struct NoticeReply {
    /// Its one action.
    pub acted: bool,
    /// The glyph beside that action.
    pub beside: bool,
    /// Its close square.
    pub closed: bool,
}

/// A notice over the stage's foot in a card of its own: the glyph in `tint`, the words over
/// any `detail`, at most one `action` washed in the accent, and a close square given `close`.
pub fn notice_card(
    ui: &mut Ui,
    glyph: &str,
    tint: egui::Color32,
    text: &str,
    detail: Option<&str>,
    action: Option<&str>,
    close: Option<&str>,
) -> NoticeReply {
    notice_card_beside(ui, (glyph, tint), (text, detail), action, None, close)
}

/// A [`notice_card`] with a second way to answer it `beside` its action: a glyph and its tooltip.
pub fn notice_card_beside(
    ui: &mut Ui,
    (glyph, tint): (&str, egui::Color32),
    (text, detail): (&str, Option<&str>),
    action: Option<&str>,
    beside: Option<(&str, &str)>,
    close: Option<&str>,
) -> NoticeReply {
    let mut reply = NoticeReply::default();
    notice_frame(ui, NOTICE_MIN_W, |ui| {
        ui.label(
            RichText::new(glyph)
                .font(theme::icon(theme::glyph::BUTTON))
                .color(tint),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if let Some(close) = close {
                reply.closed = icon_button(ui, icon::CANCEL, close).clicked();
            }
            if let Some((glyph, tooltip)) = beside {
                reply.beside = icon_button(ui, glyph, tooltip).clicked();
            }
            if let Some(action) = action {
                reply.acted = washed_button(ui, action).clicked();
            }
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                // Level with the glyph and the buttons, one line or two.
                let line = |font| {
                    ui.painter()
                        .layout_no_wrap(" ".into(), font, egui::Color32::WHITE)
                };
                let mut used = line(theme::label()).size().y;
                if detail.is_some() {
                    used += 1.0 + line(theme::small()).size().y;
                }
                let inner_h = NOTICE_H - theme::NOTICE_MARGIN.sum().y;
                ui.add_space(((inner_h - used) / 2.0).max(0.0));
                words(ui, text);
                if let Some(detail) = detail {
                    let detail = RichText::new(detail)
                        .font(theme::small())
                        .color(theme::colors().text_low);
                    ui.add(egui::Label::new(detail).truncate());
                }
            });
        });
    });
    reply
}

/// What a [`job_notice`] tells of a running job.
pub struct JobLine<'a> {
    /// What it is doing.
    pub label: &'a str,
    /// The share done, where the job can count its work.
    pub fraction: Option<f32>,
    /// Whether Cancel stands, greyed out while the job is stopping.
    pub cancel: Option<Stoppable>,
}

/// Whether a job's Cancel can still be pressed.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Stoppable {
    Yes,
    Stopping,
}

/// A message over the stage's foot in a notice's card: the glyph in `tint`, `body` beside it
/// wrapping rather than cut, and a close square given `close`. Answers whether it was closed.
pub fn message_notice(
    ui: &mut Ui,
    glyph: &str,
    tint: egui::Color32,
    close: Option<&str>,
    body: impl FnOnce(&mut Ui),
) -> bool {
    let mut closed = false;
    notice_frame_top(ui, |ui| {
        let line_h = |ui: &Ui, font| {
            let galley = ui
                .painter()
                .layout_no_wrap(" ".into(), font, egui::Color32::WHITE);
            galley.size().y
        };
        let glyph_font = theme::icon(theme::glyph::BUTTON);
        let glyph_h = line_h(ui, glyph_font.clone());
        level(ui, glyph_h, |ui| {
            ui.label(RichText::new(glyph).font(glyph_font).color(tint));
        });
        let close_w = close.map_or(0.0, |_| theme::ICON_SIZE + NOTICE_GAP);
        let words_w = (ui.available_width() - close_w).max(0.0);
        let words_h = line_h(ui, theme::label());
        ui.allocate_ui(vec2(words_w, 0.0), |ui| {
            ui.set_min_width(words_w);
            level(ui, words_h, |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                body(ui);
            });
        });
        if let Some(close) = close {
            level(ui, theme::ICON_SIZE, |ui| {
                closed = icon_button(ui, icon::CANCEL, close).clicked();
            });
        }
    });
    closed
}

/// Lays out `add` top down, its first line `first_h` tall level with a one-line notice's middle.
fn level(ui: &mut Ui, first_h: f32, add: impl FnOnce(&mut Ui)) {
    let inner_h = NOTICE_H - theme::NOTICE_MARGIN.sum().y;
    ui.vertical(|ui| {
        ui.add_space(((inner_h - first_h) / 2.0).max(0.0));
        add(ui);
    });
}

/// A running job over the stage's foot: its glyph, what it is doing, the share done and a
/// quiet Cancel where it can be stopped, its bar under them. Answers whether to stop.
pub fn job_notice(ui: &mut Ui, job: &JobLine) -> bool {
    let mut cancel = false;
    notice_frame(ui, JOB_MIN_W, |ui| {
        cancel = job_lines(ui, job);
    });
    cancel
}

fn job_lines(ui: &mut Ui, job: &JobLine) -> bool {
    let colors = theme::colors();
    let mut cancel = false;
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = theme::NOTE_GAP;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = NOTICE_GAP;
            spinner(ui);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(stoppable) = job.cancel {
                    let (text, free) = (tr!("common-cancel"), stoppable == Stoppable::Yes);
                    cancel = quiet_button(ui, "", &text, false, free).clicked();
                }
                if let Some(fraction) = job.fraction {
                    let share = tr!("value-percent", value = format!("{:.0}", fraction * 100.0));
                    let share = RichText::new(share).font(theme::figures(11.5));
                    ui.label(share.color(colors.text_mid));
                }
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    words(ui, job.label)
                });
            });
        });
        // A job that cannot count its work runs its bar rather than lie.
        progress_bar(ui, job.fraction);
    });
    cancel
}

/// A running job's glyph, turning unless motion is reduced.
pub fn spinner(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(SPINNER_PT, SPINNER_PT), Sense::hover());
    paint_spinner(ui, rect.center());
}

/// The same glyph painted turning about `center`, for a control that lays itself out.
fn paint_spinner(ui: &Ui, center: egui::Pos2) {
    let ink = theme::colors().accent_soft;
    let galley = ui
        .painter()
        .layout_no_wrap(icon::JOB.to_owned(), theme::icon(SPINNER_PT), ink);
    let turn = motion::spin(ui.ctx()).unwrap_or(0.0) * std::f32::consts::TAU;
    let corner = center - galley.size() / 2.0;
    let shape = egui::epaint::TextShape::new(corner, galley, ink)
        .with_angle_and_anchor(turn, egui::Align2::CENTER_CENTER);
    ui.painter().add(shape);
}

/// A spinner's glyph, points.
const SPINNER_PT: f32 = theme::glyph::BUTTON;

fn notice_frame(ui: &mut Ui, min_w: f32, add: impl FnOnce(&mut Ui)) {
    notice_card_frame(ui, min_w, |ui| {
        ui.set_min_height(NOTICE_H - theme::NOTICE_MARGIN.sum().y);
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing.x = NOTICE_GAP;
            add(ui);
        });
    });
}

/// The same card for words that may run to several lines: laid out from its top, since a
/// row centred in an area grows with the area each frame.
fn notice_frame_top(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    notice_card_frame(ui, NOTICE_MIN_W, |ui| {
        ui.set_min_height(NOTICE_H - theme::NOTICE_MARGIN.sum().y);
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = NOTICE_GAP;
            add(ui);
        });
    });
}

fn notice_card_frame(ui: &mut Ui, min_w: f32, add: impl FnOnce(&mut Ui)) {
    // A stage notice clips to its room, the half of a split stage too: never wider than that.
    let max_w = NOTICE_MAX_W.min(ui.clip_rect().width());
    card().inner_margin(theme::NOTICE_MARGIN).show(ui, |ui| {
        // The card's margin and stroke stand outside what is set here.
        let inner_max = (max_w - theme::NOTICE_MARGIN.sum().x - 2.0).max(0.0);
        let width = ui.available_width().clamp(min_w.min(inner_max), inner_max);
        ui.set_width(width);
        add(ui);
    });
}

fn words(ui: &mut Ui, text: &str) {
    let words = RichText::new(text)
        .font(theme::label())
        .color(theme::colors().text_high);
    ui.add(egui::Label::new(words).truncate());
}

/// The small button a notice offers its action in, washed in the accent.
fn washed_button(ui: &mut Ui, text: &str) -> Response {
    let colors = theme::colors();
    let text_w = ui
        .painter()
        .layout_no_wrap(text.to_owned(), theme::label(), colors.accent_soft)
        .size()
        .x;
    let skin = Skin {
        fill: colors.accent_wash,
        foreground: colors.accent_soft,
        border: None,
        hovered: colors.accent_wash,
        pressed: colors.active,
    };
    let size = vec2(text_w + 20.0, theme::ICON_SIZE);
    filled_button(ui, "", text, size, &skin, true)
}

/// The most a notice is wide, and the least a plain one and a job's are.
const NOTICE_MAX_W: f32 = 440.0;
const NOTICE_MIN_W: f32 = 200.0;
const JOB_MIN_W: f32 = 340.0;
const NOTICE_GAP: f32 = 10.0;

/// `title` over a `detail`, both cut to the room given, pressed as one button.
pub fn two_line_button(ui: &mut Ui, title: &str, detail: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, title));
    let colors = theme::colors();
    let ground = crate::ui::hover_mix(ui, &response, egui::Color32::TRANSPARENT, colors.hover);
    ui.painter().rect_filled(rect, theme::R_CONTROL, ground);
    let lines = [
        (title, theme::label(), colors.text_high),
        (detail, theme::small(), colors.text_low),
    ]
    .map(|(text, font, ink)| {
        let mut job = egui::text::LayoutJob::simple_singleline(text.to_owned(), font, ink);
        job.wrap = egui::text::TextWrapping::truncate_at_width(rect.width());
        (ui.painter().layout_job(job), ink)
    });
    let height: f32 = lines.iter().map(|(line, _)| line.size().y).sum();
    let mut at = rect.left_center() - vec2(0.0, height / 2.0);
    for (line, ink) in lines {
        let line_h = line.size().y;
        ui.painter().galley(at, line, ink);
        at.y += line_h;
    }
    super::focus_ring(ui, &response, theme::R_CONTROL);
    response
}

/// What was pressed on a [`zoom_bar`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ZoomPress {
    Out,
    In,
    Whole,
}

/// Zoom out, the zoom in percent, zoom in and *show the whole*, in a row; drawn inside the
/// card the caller places. `zoom` is 1 at the whole picture.
pub fn zoom_bar(ui: &mut Ui, zoom: f32) -> Option<ZoomPress> {
    ui.spacing_mut().item_spacing.x = 2.0;
    let mut pressed = None;
    if small_icon_button(ui, icon::ZOOM_OUT, &tr!("zoom-out")).clicked() {
        pressed = Some(ZoomPress::Out);
    }
    let percent = tr!("value-percent", value = format!("{:.0}", zoom * 100.0));
    ui.add_space(ZOOM_TEXT_PAD);
    ui.label(
        RichText::new(percent)
            .font(theme::small())
            .color(theme::colors().text_mid),
    );
    ui.add_space(ZOOM_TEXT_PAD);
    if small_icon_button(ui, icon::ZOOM_IN, &tr!("zoom-in")).clicked() {
        pressed = Some(ZoomPress::In);
    }
    if small_icon_button(ui, icon::FIT, &tr!("zoom-whole")).clicked() {
        pressed = Some(ZoomPress::Whole);
    }
    pressed
}

/// Room either side of the zoom's percent, points.
const ZOOM_TEXT_PAD: f32 = 6.0;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::widgets::fixtures;

    fn run(add: impl FnMut(&mut Ui)) {
        fixtures::frame(&fixtures::context(), egui::RawInput::default(), add);
    }

    #[test]
    fn a_notice_is_never_wider_than_its_limit() {
        let mut width = 0.0;
        run(|ui| {
            let long = "A model on the plate will not print as it stands ".repeat(8);
            let shown = ui.scope(|ui| {
                notice_card(
                    ui,
                    icon::WARNING,
                    theme::colors().warn,
                    &long,
                    None,
                    None,
                    Some("Put away"),
                )
            });
            let _ = shown.inner;
            width = shown.response.rect.width();
        });
        assert!(
            width <= NOTICE_MAX_W + 1.0,
            "at most {NOTICE_MAX_W} wide, got {width}"
        );
    }

    #[test]
    fn a_job_notice_keeps_inside_a_room_narrower_than_its_least_width() {
        let room_w = JOB_MIN_W - 60.0;
        let mut width = 0.0;
        run(|ui| {
            let room = egui::Rect::from_min_size(ui.max_rect().min, vec2(room_w, 200.0));
            ui.set_clip_rect(room);
            let job = JobLine {
                label: "Connecting to the printer",
                fraction: None,
                cancel: Some(Stoppable::Yes),
            };
            let shown = ui.scope(|ui| job_notice(ui, &job));
            width = shown.response.rect.width();
        });
        assert!(width <= room_w, "at most the room's {room_w}, got {width}");
    }
}
