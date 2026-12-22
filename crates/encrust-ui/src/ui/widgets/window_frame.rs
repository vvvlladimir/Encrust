//! The frame the Settings and Machine and resin windows share: title row, list at the left,
//! header, page and action bar. See `docs/decisions/0233`.

use egui::{Align, Color32, Layout, Rect, Sense, Ui, UiBuilder, pos2, vec2};

use super::dropdown::cut_to;
use crate::i18n::tr;
use crate::ui::theme::motion;
use crate::ui::{dialog, dialog_head, focus_ring, hover_mix, icon, icon_button, on_phone, theme};

/// The most of the screen a window takes, where the screen has it.
const MOST: egui::Vec2 = vec2(1080.0, 720.0);
/// The page's name over the right side, and the action bar under it.
pub const HEADER_H: f32 = 64.0;
/// The header with its tabs under the page's name, on a phone.
pub const HEADER_TWO_LINES_H: f32 = 88.0;
/// The action bar, and the foot of the list beside it at the same height so the two
/// hairlines over them meet.
const FOOTER_H: f32 = theme::DIALOG_BAR_H;
pub const LIST_FOOT_H: f32 = FOOTER_H;
/// Room either side of what the right side shows.
pub const SIDE_PAD: f32 = 20.0;

/// Which half of the window a phone shows; a wider one shows both.
#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub enum Pane {
    #[default]
    List,
    Page,
}

/// What the title row was asked for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Asked {
    Close,
    /// A step back from the page, on a phone: out of what is open on it, or to the list.
    Back,
}

/// Shows a window over the plate under `title`, and hands `add` the list's rect down the
/// left and the side's beside it; on a phone it fills the screen with the half `pane` names.
/// Answers what its title row was asked for.
pub fn show(
    ctx: &egui::Context,
    id: &str,
    (glyph, title): (&str, &str),
    pane: Pane,
    add: impl FnOnce(&mut Ui, Rect, Rect),
) -> Option<Asked> {
    let single = on_phone(ctx).then_some(pane);
    let screen = ctx.content_rect().size();
    let size = match single {
        // The frame's own hairline stays on the screen.
        Some(_) => screen - egui::Vec2::splat(2.0),
        None => (screen - egui::Vec2::splat(2.0 * theme::DIALOG_MARGIN)).min(MOST),
    };
    let mut asked = None;
    let modal = dialog(ctx, egui::Id::new(id), 0).show(ctx, |ui| {
        let (rect, _) = ui.allocate_exact_size(size.max(egui::Vec2::ZERO), Sense::hover());
        if single.is_some() {
            ground_to_the_edge(ui, rect);
        }
        let head = rect.with_max_y(rect.top() + theme::DIALOG_HEAD_H);
        let (list, side) = halves(rect.with_min_y(head.bottom()), single);
        let list_corner = egui::CornerRadius {
            sw: theme::R_PANEL.sw,
            ..egui::CornerRadius::ZERO
        };
        ui.painter()
            .rect_filled(list, list_corner, theme::colors().base);
        let mut title_row = ui.new_child(
            UiBuilder::new()
                .max_rect(head.shrink2(vec2(16.0, 0.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let back = single == Some(Pane::Page);
        if back && icon_button(&mut title_row, icon::BACK, &tr!("dialog-back")).clicked() {
            asked = Some(Asked::Back);
        }
        if dialog_head(&mut title_row, if back { "" } else { glyph }, title) {
            asked = Some(Asked::Close);
        }
        let painter = ui.painter();
        painter.hline(rect.x_range(), head.bottom(), stroke());
        painter.vline(list.right(), list.y_range(), stroke());
        // A ui of its own: the half past the screen's edge must not widen the window.
        let mut halves = ui.new_child(UiBuilder::new().max_rect(rect));
        add(&mut halves, list, side);
    });
    if modal.should_close() {
        asked = Some(Asked::Close);
    }
    asked
}

/// The ground of a phone's window at `rect` run on under the home indicator.
fn ground_to_the_edge(ui: &Ui, rect: Rect) {
    let (whole, clear) = (ui.ctx().viewport_rect(), ui.ctx().content_rect());
    if whole.bottom() > clear.bottom() {
        let corner = f32::from(theme::R_PANEL.sw);
        let ground = clear.with_min_y(rect.bottom() - corner);
        let painter = ui.painter().with_clip_rect(whole);
        let ground = ground.with_max_y(whole.bottom());
        painter.rect_filled(ground, 0.0, theme::colors().base);
    }
}

/// The list and the side in `room`: side by side, or the one a phone shows over all of it with
/// the other laid out past its edge.
fn halves(room: Rect, single: Option<Pane>) -> (Rect, Rect) {
    let away = room.translate(vec2(2.0 * room.width(), 0.0));
    match single {
        Some(Pane::List) => (room, away),
        Some(Pane::Page) => (away, room),
        None => {
            let list_w = theme::DIALOG_LIST_W.min(room.width() * theme::DIALOG_LIST_SHARE);
            let list = room.with_max_x(room.left() + list_w);
            (list, room.with_min_x(list.right() + 1.0))
        }
    }
}

/// A child laid out top down inside `rect`, and clipped to it.
pub fn child(ui: &mut Ui, rect: Rect) -> Ui {
    let mut child = ui.new_child(
        UiBuilder::new()
            .max_rect(rect)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

pub fn stroke() -> egui::Stroke {
    egui::Stroke::new(1.0, theme::colors().hairline)
}

/// The side split into its header and the rest under it.
pub fn with_header(ui: &mut Ui, side: Rect) -> (Ui, Rect) {
    with_header_of(ui, side, HEADER_H)
}

/// The same with the header `height` tall, for one that holds more than a line.
pub fn with_header_of(ui: &mut Ui, side: Rect, height: f32) -> (Ui, Rect) {
    let header = side.with_max_y(side.top() + height);
    ui.painter()
        .hline(side.x_range(), header.bottom(), stroke());
    let head = child(ui, header.shrink2(vec2(SIDE_PAD, 0.0)));
    let content = Rect::from_min_max(pos2(side.left(), header.bottom() + 1.0), side.max);
    (head, content)
}

/// `content` split into what scrolls and the action bar along its foot.
pub fn with_footer(ui: &mut Ui, content: Rect) -> (Ui, Ui) {
    let split = content.bottom() - FOOTER_H;
    let bar = Rect::from_min_max(pos2(content.left(), split + 1.0), content.max);
    let bar_corner = egui::CornerRadius {
        se: theme::R_PANEL.se,
        ..egui::CornerRadius::ZERO
    };
    ui.painter()
        .rect_filled(bar, bar_corner, theme::colors().base);
    ui.painter().hline(content.x_range(), split, stroke());
    let mut bar = ui.new_child(
        UiBuilder::new()
            .max_rect(bar.shrink2(vec2(SIDE_PAD, 0.0)))
            .layout(Layout::left_to_right(Align::Center)),
    );
    bar.spacing_mut().item_spacing.x = 4.0;
    (child(ui, content.with_max_y(split)), bar)
}

/// A form, scrolled, with the window's own room either side of it.
pub fn scrolled(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(SIDE_PAD);
                ui.vertical(|ui| {
                    ui.set_width((ui.available_width() - SIDE_PAD).max(0.0));
                    ui.spacing_mut().item_spacing.y = theme::ITEM_GAP;
                    add(ui);
                    ui.add_space(12.0);
                });
            });
        });
}

/// One tab: its name, with the accent under it while it is the one open.
pub fn tab_button(ui: &mut Ui, label: &str, open: bool) -> egui::Response {
    let colors = theme::colors();
    let galley = ui
        .painter()
        .layout_no_wrap(label.to_owned(), theme::label(), colors.text_high);
    let size = vec2(galley.size().x, theme::BUTTON_H + 4.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, open, label));
    let text = match open {
        true => colors.text_high,
        false => hover_mix(ui, &response, colors.text_low, colors.text_high),
    };
    let at = pos2(rect.left(), rect.center().y - galley.size().y / 2.0);
    ui.painter().galley(at, galley, text);
    // The underline grows out from the middle of the tab coming open.
    let how_open = motion::toggle(ui.ctx(), response.id.with("open"), open, motion::FAST);
    if how_open > 0.0 {
        let half = rect.width() * how_open / 2.0;
        let x = rect.center().x;
        let line = Rect::from_min_max(
            pos2(x - half, rect.bottom() - 2.0),
            pos2(x + half, rect.bottom()),
        );
        ui.painter().rect_filled(line, 0.0, colors.accent);
    }
    focus_ring(ui, &response, theme::R_CONTROL);
    response
}

/// A section tab's height, and the room either side of its words.
const SECTION_TAB_H: f32 = 28.0;
const SECTION_TAB_PAD: f32 = 12.0;

/// One of the tabs over a form that scroll it to a section: its name, a quiet `off` after
/// it while the section is switched off, washed in the accent while it is the one in view.
pub fn section_tab(ui: &mut Ui, label: &str, off: Option<&str>, lit: bool) -> egui::Response {
    let colors = theme::colors();
    let painter = ui.painter();
    let name = painter.layout_no_wrap(label.to_owned(), theme::label(), colors.text_high);
    let off =
        off.map(|off| painter.layout_no_wrap(off.to_owned(), theme::small(), colors.text_low));
    let off_w = off.as_ref().map_or(0.0, |off| off.size().x + 5.0);
    let size = vec2(name.size().x + off_w + 2.0 * SECTION_TAB_PAD, SECTION_TAB_H);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, lit, label));
    let (fill, text) = match lit {
        true => (colors.accent_wash, colors.accent_soft),
        false if response.hovered() => (
            hover_mix(ui, &response, Color32::TRANSPARENT, colors.hover),
            colors.text_high,
        ),
        false => (
            hover_mix(ui, &response, Color32::TRANSPARENT, colors.hover),
            colors.text_mid,
        ),
    };
    let round = theme::R_PILL;
    ui.painter().rect_filled(rect, round, fill);
    let at = |galley: &egui::Galley, x: f32| pos2(x, rect.center().y - galley.size().y / 2.0);
    let name_at = at(&name, rect.left() + SECTION_TAB_PAD);
    let name_right = name_at.x + name.size().x;
    ui.painter().galley(name_at, name, text);
    if let Some(off) = off {
        ui.painter()
            .galley(at(&off, name_right + 5.0), off, colors.text_low);
    }
    focus_ring(ui, &response, round);
    response
}

/// The mark down the left edge of the picked row, points.
const PICKED_MARK_W: f32 = 2.0;
/// A table narrower than this leaves out the columns a phone does.
const ALL_COLUMNS_W: f32 = 520.0;
/// Room between a cut name and the column after it, points.
const NAME_CLEAR: f32 = 4.0;
/// How much of the name column the box a name is typed in takes.
const NAME_BOX_SHARE: f32 = 0.6;

/// The columns of a table: names, each start as a share of the width, how many lead with
/// words before figures, and the room before the first, where a row may draw a mark.
pub struct Table {
    /// The column names, in the window's language.
    pub heads: fn() -> Vec<String>,
    pub columns: &'static [f32],
    pub words: usize,
    pub lead: f32,
    /// The columns a phone or as narrow a table has room for, by index, and where each starts there.
    pub on_phone: &'static [(usize, f32)],
}

impl Table {
    /// The columns drawn, by index, and where each starts.
    fn drawn(&self, width: f32) -> Vec<(usize, f32)> {
        match width < ALL_COLUMNS_W {
            true => self.on_phone.to_vec(),
            false => self.columns.iter().copied().enumerate().collect(),
        }
    }

    /// The row of column names, over a hairline.
    pub fn head_row(&self, ui: &mut Ui) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let colors = theme::colors();
        let heads = (self.heads)();
        let drawn = self.drawn(rect.width());
        for (place, (index, _)) in drawn.iter().enumerate() {
            let (at, align) = self.cell(rect, &drawn, place);
            let head = heads.get(*index).map_or("", String::as_str);
            ui.painter()
                .text(at, align, head, theme::small(), colors.text_low);
        }
        ui.painter().hline(rect.x_range(), rect.bottom(), stroke());
    }

    /// Where the cell at `place` of the `drawn` ones of a row in `rect` is drawn from: words
    /// from their left, figures from their right, flush against the start of the next column.
    fn cell(&self, rect: Rect, drawn: &[(usize, f32)], place: usize) -> (egui::Pos2, egui::Align2) {
        let x = |share: f32| rect.left() + rect.width() * share;
        let y = rect.center().y;
        let (index, start) = drawn[place];
        if index == 0 {
            return (pos2(rect.left() + self.lead, y), egui::Align2::LEFT_CENTER);
        }
        if index < self.words {
            return (pos2(x(start), y), egui::Align2::LEFT_CENTER);
        }
        let right = drawn
            .get(place + 1)
            .map_or(rect.right() - 30.0, |(_, next)| x(*next) - 12.0);
        (pos2(right, y), egui::Align2::RIGHT_CENTER)
    }

    /// Where the name of a row in `rect` is typed in: from the name's start over most of its
    /// column.
    pub fn name_box(&self, rect: Rect) -> Rect {
        let column = rect.width() * self.columns.get(1).copied().unwrap_or(1.0) - self.lead;
        let left = rect.left() + self.lead;
        Rect::from_center_size(
            pos2(left + column * NAME_BOX_SHARE / 2.0, rect.center().y),
            vec2(column * NAME_BOX_SHARE, theme::FIELD_H),
        )
    }

    /// One row named `name`, washed and marked at its left edge while `picked`, with `cells`
    /// drawn in their columns: the name in full, the other words dimmer, the figures in the
    /// figure face, dimmer too but on the picked row.
    pub fn row(&self, ui: &mut Ui, name: &str, picked: bool, cells: &[String]) -> egui::Response {
        let colors = theme::colors();
        let size = vec2(ui.available_width(), theme::TABLE_ROW_H);
        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::SelectableLabel, true, picked, name)
        });
        let fill = match picked {
            true => colors.picked_wash,
            false => hover_mix(ui, &response, Color32::TRANSPARENT, colors.hover),
        };
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, theme::R_CONTROL, fill);
        if picked {
            let mark = rect.with_max_x(rect.left() + PICKED_MARK_W);
            painter.rect_filled(mark, 0.0, colors.accent);
        }
        let figures = match picked {
            true => colors.text_high,
            false => colors.text_mid,
        };
        let drawn = self.drawn(rect.width());
        for (place, (index, _)) in drawn.iter().copied().enumerate() {
            let (at, align) = self.cell(rect, &drawn, place);
            let text = cells.get(index).map_or("", String::as_str);
            let (font, tint) = match index {
                0 => (theme::label(), colors.text_high),
                _ if index < self.words => (theme::label(), colors.text_mid),
                _ => (theme::figures(12.5), figures),
            };
            if index == 0 {
                let next = drawn.get(1).map_or(1.0, |(_, start)| *start);
                let room = rect.left() + rect.width() * next - NAME_CLEAR - at.x;
                let name = cut_to(&painter, text, room.max(0.0), tint);
                painter.galley(at - vec2(0.0, name.size().y / 2.0), name, tint);
                continue;
            }
            painter.text(at, align, text, font, tint);
        }
        painter.hline(rect.x_range(), rect.bottom() - 0.5, stroke());
        focus_ring(ui, &response, theme::R_CONTROL);
        response
    }

    /// Marks a row already drawn: a swatch of `swatch` before its name, and `end`, a glyph
    /// in its tint, at its right edge.
    pub fn mark_row(
        &self,
        ui: &Ui,
        row: &egui::Response,
        swatch: Color32,
        end: Option<(&str, Color32)>,
    ) {
        let rect = row.rect;
        let painter = ui.painter_at(rect);
        let at = pos2(rect.left() + ROW_SWATCH_X, rect.center().y);
        let chip = Rect::from_center_size(at, vec2(ROW_SWATCH, ROW_SWATCH));
        painter.rect_filled(chip, theme::R_MARK, swatch);
        if let Some((glyph, tint)) = end {
            let at = pos2(rect.right() - ROW_END_INSET, rect.center().y);
            let font = theme::icon(theme::glyph::ASIDE);
            painter.text(at, egui::Align2::RIGHT_CENTER, glyph, font, tint);
        }
    }
}

/// Where a table row's swatch is centred from its left and how big it is, and how far its
/// end mark stands from its right, points.
const ROW_SWATCH_X: f32 = 12.0;
const ROW_SWATCH: f32 = 9.0;
const ROW_END_INSET: f32 = 10.0;
