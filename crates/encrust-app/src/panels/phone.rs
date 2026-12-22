//! The window at a phone's width: the tools along its foot, the plate's figures and Slice over
//! them, a tool's or the models' card as a sheet drawn up from there (ADR 0514).

use egui::{Align2, Id, Rect, UiBuilder, pos2, vec2};

use super::{
    CARD_STROKE, card_at, clear_of_notch, exactly_wide, inspector, inspector_w, row_shown,
    scene_panel,
};
use super::{stage_notice, strip_frame, tool_rail};
use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::theme::layout::phone::{HALF, MODELS_LEAST_H, TALL_LEAVES};
use crate::ui::theme::layout::stage_notice::FOOT_RISE;
use crate::ui::{
    GRIP_H, Inline, icon, inline_button, is_short, sheet_frame, sheet_grip, sheet_ground, theme,
};

/// The sheet's panel, and under the same id the height a finger has drawn it to.
const SHEET: &str = "phone-sheet";
/// How fast a finger leaves the sheet for a flick rather than a drag, points a second.
const FLICK: f32 = 700.0;
/// The share of the half sheet it is drawn under to be put away.
const AWAY: f32 = 0.6;

/// Whether `stage` is too low for the layer strip to stand between the tools and the foot.
pub(super) fn short(stage: Rect) -> bool {
    is_short(stage.height())
}

impl Window<'_> {
    /// Places the tools and, over them, the sheet out or the foot with the stage's own cards.
    /// Answers the room they leave for the stage's own.
    pub(super) fn phone_columns(&mut self, ui: &mut egui::Ui) -> (Rect, Option<Rect>) {
        if row_shown(&self.view.options, *self.mode) {
            // The row's ground runs on under the home indicator.
            let under = ui.ctx().viewport_rect().bottom() - ui.ctx().content_rect().bottom();
            egui::Panel::bottom("phone-tools")
                .exact_size(theme::RAIL_BUTTON_H + 2.0 * theme::TOOLBAR_PAD + under)
                .frame(strip_frame().inner_margin(0))
                .show(ui, |ui| tool_rail::scrolled(ui, self));
        }
        let gap = theme::FLOAT_GAP;
        if self.sheet_out() {
            self.sheet(ui);
        }
        let stage = clear_of_notch(ui.ctx(), ui.available_rect_before_wrap()).shrink(gap);
        if self.sheet_out() {
            return (stage, None);
        }
        let whole = (stage.height() - 2.0 * CARD_STROKE).max(0.0);
        // Too low for the strip over the foot, it stands beside it.
        let (foot, strip) = if short(stage) {
            let strip = self.layer_strip(ui.ctx(), stage.right_top(), whole);
            let beside = stage.with_max_x((strip.left() - gap).max(stage.left()));
            (self.foot_card(ui.ctx(), beside), strip)
        } else {
            let foot = self.foot_card(ui.ctx(), stage);
            let over = (whole - foot.height() - gap).max(0.0);
            (foot, self.layer_strip(ui.ctx(), stage.right_top(), over))
        };
        let row = self.models_chip(ui.ctx(), stage);
        let top = row.map_or(stage.top(), |row| row.bottom() + gap);
        let right = (strip.left() - gap).max(stage.left());
        let bottom = (foot.top() - gap).max(top);
        let clear = Rect::from_x_y_ranges(stage.left()..=right, top..=bottom);
        (clear, row)
    }

    /// Places the cards of a stage too low to stack them, a phone's on its side: the layer
    /// strip its whole height, the card out down the left, the foot between them.
    pub(super) fn short_columns(
        &mut self,
        ctx: &egui::Context,
        stage: Rect,
    ) -> (Rect, Option<Rect>) {
        let gap = theme::FLOAT_GAP;
        let stage = stage.shrink(gap);
        let max_h = (stage.height() - 2.0 * CARD_STROKE).max(0.0);
        let strip = self.layer_strip(ctx, stage.right_top(), max_h);
        let stage = stage.with_max_x((strip.left() - gap).max(stage.left()));
        let row = row_shown(&self.view.options, *self.mode).then(|| self.top_row(ctx, stage, true));
        let top = row.map_or(stage.top(), |row| row.bottom() + gap);
        let corner = pos2(stage.left(), top);
        let mut left = stage.left();
        if let Some(wanted) = inspector_w(&self.view.options, *self.mode) {
            let max_h = (stage.bottom() - top - 2.0 * CARD_STROKE).max(0.0);
            let room = (stage.width() - 2.0 * CARD_STROKE).max(0.0);
            let card = self.inspector_card(ctx, corner, max_h, wanted.min(room));
            left = (card.right() + gap).min(stage.right());
        }
        let foot = self.foot_card(ctx, stage.with_min_x(left));
        let bottom = (foot.top() - gap).max(top);
        if self.models_out() {
            let room = Rect::from_x_y_ranges(stage.x_range(), top..=bottom);
            let card = self.short_models(ctx, room);
            left = (card.right() + gap).min(stage.right());
        }
        (
            Rect::from_x_y_ranges(left..=stage.right(), top..=bottom),
            row,
        )
    }

    /// The models' card in the top left of `room`, over the foot and a notice on it where that
    /// leaves the card its least.
    fn short_models(&mut self, ctx: &egui::Context, room: Rect) -> Rect {
        let width = (self.view.options.plate_w).min((room.width() - 2.0 * CARD_STROKE).max(0.0));
        let whole = (room.height() - 2.0 * CARD_STROKE).max(0.0);
        let over_notice = whole + FOOT_RISE - stage_notice::ONE_H;
        let max_h = match over_notice >= MODELS_LEAST_H {
            true => over_notice,
            false => whole,
        };
        let corner = room.left_top();
        card_at(ctx, "models", corner, Align2::LEFT_TOP, max_h, |ui| {
            ui.set_width(width);
            scene_panel::ui(ui, self, max_h);
        })
    }

    /// Where the notices of a low stage begin over `room`, which starts right of the card out:
    /// at `edge` where they stand clear under the models' card.
    pub(super) fn short_notices_left(&self, ctx: &egui::Context, room: Rect, edge: f32) -> f32 {
        let card = ctx.memory(|memory| memory.area_rect(Id::new("models")));
        let under = card.is_some_and(|card| {
            card.bottom() + stage_notice::reserved(ctx) <= room.bottom() + CARD_STROKE
        });
        match self.models_out() && under {
            true => edge,
            false => room.left(),
        }
    }

    /// Whether the tool in hand or the models have the sheet.
    pub(super) fn sheet_out(&self) -> bool {
        let phone = self.view.options.narrow.is_some_and(|narrow| narrow.phone);
        phone && self.card_out()
    }

    /// Whether a narrow window has the tool's card or the models' out.
    pub(super) fn card_out(&self) -> bool {
        inspector_w(&self.view.options, *self.mode).is_some() || self.models_out()
    }

    /// The button in the stage's top left that brings the models' sheet; Preview has none.
    fn models_chip(&mut self, ctx: &egui::Context, stage: Rect) -> Option<Rect> {
        if *self.mode != crate::workspace::Mode::Prepare {
            return None;
        }
        let name = tr!("models-count", count = self.doc.scene.objects().len());
        let mut pressed = false;
        let at = stage.left_top();
        let chip = card_at(
            ctx,
            "models-chip",
            at,
            Align2::LEFT_TOP,
            f32::INFINITY,
            |ui| {
                pressed = inline_button(ui, Inline::new(&name).glyph(icon::MODEL)).clicked();
            },
        );
        if pressed {
            self.show_models(true);
        }
        Some(chip)
    }

    /// The sheet over the tools, as tall as what it holds up to the height it was drawn to.
    fn sheet(&mut self, ui: &mut egui::Ui) {
        let room = ui.available_height();
        let tall = (self.view.options.narrow).is_some_and(|narrow| narrow.tall);
        let sizes = Sizes::of(room);
        let id = Id::new(SHEET);
        let drawn_to = ui.data(|data| data.get_temp::<f32>(id));
        let most = drawn_to.unwrap_or(match tall {
            true => sizes.tall,
            false => sizes.half,
        });
        let holds = id.with((format!("{:?}", self.tool.card()), self.models_out()));
        let held = ui.data(|data| data.get_temp::<f32>(holds)).unwrap_or(most);
        let height = held.min(most);
        sheet_ground(ui, height);
        let mut used = height;
        let grip = egui::Panel::bottom(id)
            .exact_size(height)
            .resizable(false)
            .show_separator_line(false)
            .frame(sheet_frame())
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 0.0;
                let grip = sheet_grip(ui);
                used = GRIP_H + self.sheet_holds(ui, (most - GRIP_H).max(0.0));
                grip
            })
            .inner;
        // Under a drag the card is cut to the finger, which says nothing of what it holds.
        if drawn_to.is_none() && (used - held).abs() > 0.5 {
            ui.data_mut(|data| data.insert_temp(holds, used));
            ui.ctx().request_discard("the sheet holds more or less");
        }
        self.draw_sheet(ui, &grip, height, sizes.holding(held, tall));
    }

    /// The tool's card or the models' within `max_h`; answers how tall it is.
    fn sheet_holds(&mut self, ui: &mut egui::Ui, max_h: f32) -> f32 {
        let width = ui.available_width();
        let room = Rect::from_min_size(ui.cursor().min, vec2(width, max_h));
        let mut inside = ui.new_child(UiBuilder::new().max_rect(room));
        inside.set_clip_rect(room.intersect(ui.clip_rect()));
        exactly_wide(&mut inside, width, |ui| match self.models_out() {
            true => scene_panel::ui(ui, self, max_h),
            false => inspector::ui(ui, self, max_h),
        });
        inside.min_rect().height()
    }

    /// Follows the finger on the `grip`, and once it lifts leaves the sheet where it was
    /// heading.
    fn draw_sheet(&mut self, ui: &egui::Ui, grip: &egui::Response, height: f32, sizes: Sizes) {
        let id = Id::new(SHEET);
        // A tap is a drag to the grip too, and moves nothing.
        if grip.dragged() && ui.input(|input| input.pointer.is_decidedly_dragging()) {
            let drawn = ui.data(|data| data.get_temp::<f32>(id)).unwrap_or(height);
            let to = (drawn - grip.drag_delta().y).clamp(GRIP_H, sizes.most.max(GRIP_H));
            ui.data_mut(|data| data.insert_temp(id, to));
        }
        if !grip.drag_stopped() {
            return;
        }
        let Some(drawn) = ui.data_mut(|data| data.remove_temp::<f32>(id)) else {
            return;
        };
        let speed = ui.input(|input| input.pointer.velocity().y);
        let settled = sizes.settle(drawn, speed);
        let tool = self.tool.card();
        match settled {
            Some(tall) => {
                if let Some(narrow) = &mut self.view.options.narrow {
                    narrow.tall = tall;
                }
            }
            None if self.models_out() => self.show_models(false),
            None => crate::shortcuts::pick(self, tool),
        }
        ui.ctx().request_repaint();
    }
}

/// The two heights a sheet rests at and the most it is drawn to, points.
#[derive(Clone, Copy, Debug)]
struct Sizes {
    half: f32,
    tall: f32,
    most: f32,
}

impl Sizes {
    /// Those of a sheet with `room` over the tools.
    fn of(room: f32) -> Self {
        let half = (room * HALF).max(0.0);
        let tall = (room - TALL_LEAVES).max(half);
        Self {
            half,
            tall,
            most: tall,
        }
    }

    /// Those of a sheet whose card is `held` tall, which it rests no higher than. A sheet not
    /// `tall` yet has cut its card at the half, so how far that one would go is not known.
    fn holding(self, held: f32, tall: bool) -> Self {
        let half = self.half.min(held);
        let rests = if tall { self.tall.min(held) } else { self.tall };
        Self {
            half,
            tall: rests.max(half),
            ..self
        }
    }

    /// Whether a sheet let go of at `height` rests tall, or `None` to put it away: a flick at
    /// `speed`, downwards positive, goes a step its way, else the nearer height takes it.
    fn settle(self, height: f32, speed: f32) -> Option<bool> {
        let above_half = height > self.half;
        if speed > FLICK {
            return above_half.then_some(false);
        }
        if speed < -FLICK {
            return Some(true);
        }
        match height {
            height if height < AWAY * self.half => None,
            height => Some(height > (self.half + self.tall) / 2.0),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SIZES: Sizes = Sizes {
        half: 400.0,
        tall: 700.0,
        most: 700.0,
    };

    #[test]
    fn a_sheet_let_go_of_rests_at_the_nearer_height() {
        assert_eq!(SIZES.settle(500.0, 0.0), Some(false));
        assert_eq!(SIZES.settle(600.0, 0.0), Some(true));
    }

    #[test]
    fn a_sheet_drawn_well_under_half_goes_away() {
        assert_eq!(SIZES.settle(300.0, 0.0), Some(false));
        assert_eq!(SIZES.settle(200.0, 0.0), None);
    }

    #[test]
    fn a_sheet_shorter_than_the_half_is_measured_against_its_own_height() {
        let short = SIZES.holding(150.0, false);
        assert_eq!(short.settle(140.0, 0.0), Some(false));
        assert_eq!(short.settle(80.0, 0.0), None);
        assert_eq!(short.settle(150.0, 900.0), None, "a flick down");
    }

    #[test]
    fn a_tall_sheet_its_card_does_not_fill_stays_tall_at_a_nudge() {
        let sizes = SIZES.holding(450.0, true);
        assert_eq!(sizes.settle(440.0, 0.0), Some(true));
        assert_eq!(sizes.settle(410.0, 0.0), Some(false));
    }

    #[test]
    fn a_flick_takes_the_sheet_a_step_its_way() {
        assert_eq!(SIZES.settle(420.0, -900.0), Some(true));
        assert_eq!(SIZES.settle(650.0, 900.0), Some(false));
        assert_eq!(SIZES.settle(390.0, 900.0), None);
    }

    #[test]
    fn a_window_with_no_room_still_has_its_sheet_in_order() {
        let sizes = Sizes::of(20.0);
        assert!(sizes.half >= 0.0 && sizes.tall >= sizes.half, "{sizes:?}");
    }
}
