//! The stage of a window too narrow for every card at once: the tools across its top, the
//! plate's figures and Slice across its foot, one card out at a time between (ADR 0514).

use egui::{Align, Align2, Layout, Pos2, Rect, pos2, vec2};

use super::{
    CARD_STROKE, card_at, destination, inspector_w, plate_summary, prepare_row, row_shown,
    scene_panel, slice, stage_notice, tool_rail, view_column,
};
use crate::panels::Window;
use crate::ui::theme::layout::narrow::{FOOT_MARGIN, PREPARE_W, SLICE_W};
use crate::ui::theme::layout::phone;
use crate::ui::{layer_strip_w, theme};
use crate::workspace::{Mode, Tool};

impl Window<'_> {
    /// Places the cards. Answers the room they leave for the stage's own, and the row at the
    /// top.
    pub(super) fn narrow_columns(
        &mut self,
        ctx: &egui::Context,
        stage: Rect,
    ) -> (Rect, Option<Rect>) {
        let gap = theme::FLOAT_GAP;
        let stage = stage.shrink(gap);
        let foot = self.foot_card(ctx, stage);
        let row =
            row_shown(&self.view.options, *self.mode).then(|| self.top_row(ctx, stage, false));
        let top = row.map_or(stage.top(), |row| row.bottom() + gap);
        let bottom = (foot.top() - gap).max(top);
        let max_h = (bottom - top - 2.0 * CARD_STROKE).max(0.0);

        let strip = self.layer_strip(ctx, pos2(stage.right(), top), max_h);
        let (mut left, mut right) = (stage.left(), (strip.left() - gap).max(stage.left()));
        let room = (right - left - 2.0 * CARD_STROKE).max(0.0);
        if let Some(wanted) = inspector_w(&self.view.options, *self.mode) {
            let max_h = (max_h - stage_notice::reserved(ctx)).max(0.0);
            let card = self.inspector_card(ctx, pos2(left, top), max_h, wanted.min(room));
            left = (card.right() + gap).min(right);
        } else if self.models_out() {
            let width = self.view.options.plate_w.min(room);
            let left_edge = right - width - 2.0 * CARD_STROKE;
            // Level with the tools where it clears them, else under them.
            let card_top = match row {
                Some(row) if row.right() + gap <= left_edge => stage.top(),
                _ => top,
            };
            // The view tools stay where they are, under the card.
            let max_h = (max_h + top - card_top - view_column::size(ctx).y - gap).max(0.0);
            let corner = pos2(right, card_top);
            let card = self.models_card(ctx, (corner, Align2::RIGHT_TOP), width, max_h);
            right = (card.left() - gap).max(left);
        }
        (Rect::from_x_y_ranges(left..=right, top..=bottom), row)
    }

    /// The card across the foot of `stage`, as wide as it.
    pub(super) fn foot_card(&mut self, ctx: &egui::Context, stage: Rect) -> Rect {
        let at = stage.left_bottom();
        let width = (stage.width() - 2.0 * CARD_STROKE).max(0.0);
        let pivot = Align2::LEFT_BOTTOM;
        card_at(ctx, "narrow-foot", at, pivot, f32::INFINITY, |ui| {
            ui.set_width(width);
            foot(ui, self);
        })
    }

    /// The models card with its `pivot` corner at a point, `width` wide and `max_h` tall at most.
    pub(super) fn models_card(
        &mut self,
        ctx: &egui::Context,
        (corner, pivot): (Pos2, Align2),
        width: f32,
        max_h: f32,
    ) -> Rect {
        card_at(ctx, "models", corner, pivot, max_h, |ui| {
            ui.set_width(width);
            scene_panel::ui(ui, self, max_h);
        })
    }

    /// Whether the models card is out; Preview has none.
    pub(crate) fn models_out(&self) -> bool {
        *self.mode == Mode::Prepare && self.view.options.narrow.is_some_and(|n| n.models)
    }

    /// Puts the models card out, and the tool in hand down with its own card; or folds it.
    pub(crate) fn show_models(&mut self, out: bool) {
        let options = &mut self.view.options;
        let Some(narrow) = &mut options.narrow else {
            return;
        };
        narrow.models = out;
        if std::mem::take(&mut options.inspector) {
            *self.tool = Tool::Position;
        }
    }

    /// The tool row and, in Prepare, the models' button: over the layer strip, or right after
    /// the tools when `together`. Answers where the tools stand, with the button if `together`.
    pub(super) fn top_row(&mut self, ctx: &egui::Context, stage: Rect, together: bool) -> Rect {
        let strip_w = layer_strip_w(ctx) + theme::FLOAT_GAP;
        let fit = tool_rail::Fit::glyphs(stage.width() - strip_w - 2.0 * CARD_STROKE);
        let at = stage.left_top();
        let tools = card_at(ctx, "tool-row", at, Align2::LEFT_TOP, f32::INFINITY, |ui| {
            tool_rail::fitted(ui, self, &fit);
        });
        if *self.mode != Mode::Prepare {
            return tools;
        }
        let (at, pivot) = match together {
            true => (
                tools.right_top() + vec2(theme::FLOAT_GAP, 0.0),
                Align2::LEFT_TOP,
            ),
            false => (stage.right_top(), Align2::RIGHT_TOP),
        };
        let out = self.models_out();
        let mut pressed = false;
        let button = card_at(ctx, "models-button", at, pivot, f32::INFINITY, |ui| {
            let count = self.doc.scene.objects().len();
            pressed = tool_rail::models_button(ui, &fit, count, out);
        });
        if pressed {
            self.show_models(!out);
        }
        match together {
            true => tools.union(button),
            false => tools,
        }
    }
}

/// The plate's figures, Prepare for print and Slice in a line, over them the printer the file
/// goes to where there is one.
fn foot(ui: &mut egui::Ui, window: &mut Window) {
    egui::Frame::new().inner_margin(FOOT_MARGIN).show(ui, |ui| {
        ui.set_width(ui.available_width());
        let top = ui.cursor().top();
        destination::ui(ui, window);
        let line = vec2(ui.available_width(), theme::PRIMARY_H);
        let on_phone = (window.view.options.narrow).is_some_and(|narrow| narrow.phone);
        let tight = on_phone || line.x < phone::FOOT_TIGHT_W;
        // Slice that sends too has no room beside the figures.
        let stacked = tight && ui.cursor().top() > top;
        if stacked {
            part(ui, line.x, |ui| plate_summary::brief(ui, window));
            ui.add_space(theme::LINE_GAP);
        }
        let layout = Layout::right_to_left(Align::Center);
        ui.allocate_ui_with_layout(line, layout, |ui| {
            ui.spacing_mut().item_spacing.x = theme::LINE_GAP;
            let prepares = *window.mode == Mode::Prepare && !window.doc.scene.is_empty();
            let prepare_w = match tight {
                true => phone::PREPARE_W,
                false => PREPARE_W.of(line.x),
            };
            let slice_w = match (stacked, prepares) {
                (true, true) => line.x - prepare_w - theme::LINE_GAP,
                (true, false) => line.x,
                (false, _) if tight => phone::SLICE_W.of(line.x),
                (false, _) => SLICE_W.of(line.x),
            };
            part(ui, slice_w.max(0.0), |ui| slice::ui(ui, window));
            if prepares {
                part(ui, prepare_w, |ui| prepare_row::ui(ui, window));
            }
            if !stacked {
                let rest = ui.available_width().max(0.0);
                part(ui, rest, |ui| plate_summary::brief(ui, window));
            }
        });
    });
}

/// `add` in `width` points of the foot's line, centred on its height.
fn part(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui)) {
    let layout = Layout::left_to_right(Align::Center);
    ui.allocate_ui_with_layout(vec2(width, theme::PRIMARY_H), layout, |ui| {
        ui.set_width(width);
        add(ui);
    });
}
