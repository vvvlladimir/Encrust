use egui::{Id, Pos2, Rect, Sense, Stroke, UiBuilder, pos2, vec2};

use crate::panels::{
    Window, clear_of_notch, hint_bar, mask_pane, phone, stage_notice, view_column, view_cube,
    viewport_panel,
};
use crate::ui::theme::layout::stage::{GRAB_W, SIDE_MIN};
use crate::ui::theme::layout::stage_notice::FOOT_RISE;
use crate::ui::{by_fingers, layer_strip_w, small_screen, theme};
use crate::workspace::Mode;

/// The stage: the viewport, the mask beside or instead of the model, and the cards over
/// them within `clear`, the room the side cards leave under the tool `row`.
pub fn ui(ui: &mut egui::Ui, window: &mut Window, clear: Rect, row: Option<Rect>) {
    // The model and the mask run under a phone's notch, the cards stand clear of it.
    let ground = ui.available_rect_before_wrap();
    let stage = clear_of_notch(ui.ctx(), ground);
    let strip_w = layer_strip_w(ui.ctx());

    if *window.mode == Mode::Preview && window.view.options.mask_only {
        return mask_alone(ui, window, ground, clear);
    }

    let seen = match *window.mode {
        Mode::Prepare => ground,
        Mode::Preview => beside_mask(ui, window, ground, clear),
    };
    let viewport = ui
        .scope_builder(UiBuilder::new().max_rect(seen), |ui| {
            viewport_panel::ui(ui, window)
        })
        .inner;
    let fold = Fold::of(window, stage);
    let room = fold.tools_room(stage, clear, strip_w);
    let clear = fold.clear_of_tools(ui.ctx(), clear.intersect(viewport), room);
    let cube = view_cube::ui(ui, window, cube_corner(clear, row), clear);
    let at_foot = by_fingers() && small_screen(ui.ctx());
    if !at_foot {
        hints_on_top(ui, window, (clear, row), cube.left() - theme::FLOAT_GAP);
    }
    let tools_left = match fold.no_tools {
        true => room.right() + theme::FLOAT_GAP,
        false => view_column::ui(ui, window, room).left(),
    };
    let beside = notices_room(ui.ctx(), window, fold, (stage, room), tools_left);
    let centre = match fold.sheet {
        true => stage.center().x,
        false => middle(stage, strip_w),
    };
    if at_foot {
        hints_at_foot(ui, window, beside, fold.short);
    }
    stage_notice::ui(ui, window, beside, centre);
}

/// The stage given to the mask whole, with the notices over it.
fn mask_alone(ui: &mut egui::Ui, window: &mut Window, ground: Rect, clear: Rect) {
    let stage = clear_of_notch(ui.ctx(), ground);
    let strip_w = layer_strip_w(ui.ctx());
    window.view.held = egui::Modifiers::NONE;
    ui.painter()
        .rect_filled(ground, 0.0, theme::colors().sunken);
    let caption = to_strip(stage, clear, clear.left(), strip_w);
    mask(ui, window, ground, caption);
    stage_notice::ui(ui, window, clear, middle(stage, strip_w));
}

/// How the window's size and the card out fold what stands over the stage (ADR 0514).
#[derive(Clone, Copy)]
struct Fold {
    narrow: bool,
    /// A phone's sheet is out, over the layer strip's room and the view tools'.
    sheet: bool,
    /// The stage is too low for its cards one over another.
    short: bool,
    /// The view tools have no room: under the sheet, or beside the card out on a low stage.
    no_tools: bool,
}

impl Fold {
    fn of(window: &Window, stage: Rect) -> Self {
        let narrow = window.view.options.narrow.is_some();
        let sheet = window.sheet_out();
        let short = narrow && phone::short(stage) && !sheet;
        Self {
            narrow,
            sheet,
            short,
            no_tools: sheet || short && window.card_out(),
        }
    }

    /// The view tools' and the notices' room: all of `clear`, the mask's half too, in a narrow
    /// window under the models card, and on a low stage beside the tool row.
    fn tools_room(self, stage: Rect, clear: Rect, strip_w: f32) -> Rect {
        let mut room = clear;
        if self.narrow && !self.sheet {
            room.max.x = strip_left(stage, strip_w).max(clear.left());
        }
        if self.short {
            room.min.y = stage.top() + theme::FLOAT_GAP;
        }
        room
    }

    /// `clear` without the view tools, which on a low stage stand beside the cube.
    fn clear_of_tools(self, ctx: &egui::Context, mut clear: Rect, room: Rect) -> Rect {
        if self.short && !self.no_tools {
            let tools_w = view_column::size(ctx).x + theme::FLOAT_GAP;
            let right = (room.right() - tools_w).min(clear.right());
            clear.max.x = right.max(clear.left());
        }
        clear
    }
}

/// The notices' part of `room`, left of the view tools. A narrow window's tool card ends above
/// them, so they have the foot to themselves; on a low stage they keep only its gap from it.
fn notices_room(
    ctx: &egui::Context,
    window: &Window,
    fold: Fold,
    (stage, room): (Rect, Rect),
    tools_left: f32,
) -> Rect {
    let room = match fold.short {
        true => room.with_max_y(room.bottom() + FOOT_RISE),
        false => room,
    };
    let edge = stage.left() + theme::FLOAT_GAP;
    let left = match fold.narrow {
        true if fold.short => window.short_notices_left(ctx, room, edge),
        true => edge,
        false => room.left(),
    };
    let right = (tools_left - theme::FLOAT_GAP).max(left);
    room.with_min_x(left).with_max_x(right)
}

/// The hint bar at the top of `clear`, under the tool `row` and left of `cube_left`.
fn hints_on_top(
    ui: &egui::Ui,
    window: &mut Window,
    (clear, row): (Rect, Option<Rect>),
    cube_left: f32,
) {
    if window.view.options.narrow.is_some() {
        let hints = clear.with_max_x(cube_left.max(clear.left()));
        hint_bar::ui(ui, window, hints, None, false);
    } else {
        let beside_mask = *window.mode == Mode::Preview;
        let hints = hint_room(clear, row, cube_left);
        hint_bar::ui(ui, window, hints, row, beside_mask);
    }
}

/// The hint bar on the foot of the notices' `room`, over those that stand there; a `short`
/// stage's room reaches lower than the bar does.
fn hints_at_foot(ui: &egui::Ui, window: &mut Window, room: Rect, short: bool) {
    let foot = match short {
        true => room.bottom() - FOOT_RISE,
        false => room.bottom(),
    };
    let over_notices = room.bottom() - stage_notice::stood(ui.ctx());
    hint_bar::at_foot(ui, window, room.with_max_y(foot.min(over_notices)));
}

/// The mask in room of its own right of the model, which keeps the rect answered: a 300 point
/// column cannot show an 8520 pixel panel. See `docs/decisions/0103`.
fn beside_mask(ui: &mut egui::Ui, window: &mut Window, ground: Rect, clear: Rect) -> Rect {
    let stage = clear_of_notch(ui.ctx(), ground);
    let middle = divide(stage, clear, window.view.options.mask_split);
    let pane = ground.with_min_x(middle);
    ui.painter().rect_filled(pane, 0.0, theme::colors().sunken);
    let strip_w = layer_strip_w(ui.ctx());
    mask(ui, window, pane, to_strip(stage, clear, middle, strip_w));
    divider(ui, window, stage, clear, middle);
    ground.with_max_x(middle)
}

/// The hint bar's room in `clear`: centred under the tool `row`, which stays put while the
/// inspector is away, and kept left of `cube_left` on both sides.
fn hint_room(clear: Rect, row: Option<Rect>, cube_left: f32) -> Rect {
    let centre = row.map_or(clear.center().x, |row| row.center().x);
    let half = (centre - clear.left())
        .min(cube_left.min(clear.right()) - centre)
        .max(0.0);
    clear.with_min_x(centre - half).with_max_x(centre + half)
}

/// The middle of the stage the user sees, the layer strip left out: where notices centre.
fn middle(stage: Rect, strip_w: f32) -> f32 {
    (stage.left() + strip_left(stage, strip_w)) / 2.0
}

/// Where the layer strip's card, `strip_w` wide, begins, a gap clear of it.
fn strip_left(stage: Rect, strip_w: f32) -> f32 {
    stage.right() - 2.0 * theme::FLOAT_GAP - strip_w
}

/// Where the view cube's top right stands: centred on the tool row's height while it fits
/// beside it, no higher than the stage's edge; under the row when it does not.
fn cube_corner(clear: Rect, row: Option<Rect>) -> Pos2 {
    match row {
        Some(row) if clear.right() - row.right() - theme::FLOAT_GAP >= view_cube::SIZE => {
            let top = row.center().y - view_cube::SIZE / 2.0;
            pos2(clear.right(), top.max(row.top() - theme::FLOAT_GAP))
        }
        _ => clear.right_top(),
    }
}

/// The mask's room over the stage from `left`: the plate's card stands on the foot, so over
/// it the room runs to the layer strip.
fn to_strip(stage: Rect, clear: Rect, left: f32, strip_w: f32) -> Rect {
    Rect::from_x_y_ranges(left..=strip_left(stage, strip_w), clear.y_range())
}

/// The exposure mask, drawn in `rect`, its caption kept to `clear`.
fn mask(ui: &mut egui::Ui, window: &mut Window, rect: Rect, clear: Rect) {
    ui.scope_builder(UiBuilder::new().max_rect(rect), |ui| {
        mask_pane::ui(ui, window.machine, clear);
    });
}

/// Where the model gives way to the mask: `split` of the stage, kept between the side
/// cards so that the divide can always be taken hold of again.
fn divide(stage: Rect, clear: Rect, split: f32) -> f32 {
    let x = stage.left() + split * stage.width();
    let (low, high) = (clear.left() + SIDE_MIN, clear.right() - SIDE_MIN);
    let x = if low < high {
        x.clamp(low, high)
    } else {
        clear.center().x
    };
    x.floor()
}

/// The rule between the model and the mask, which a drag moves. Its own area, so the camera
/// does not orbit on it, and kept to `clear` so it never lies over a card.
fn divider(ui: &egui::Ui, window: &mut Window, stage: Rect, clear: Rect, middle: f32) {
    let colors = theme::colors();
    ui.painter()
        .vline(middle, stage.y_range(), Stroke::new(1.0, colors.hairline));
    let pointer = egui::Area::new(Id::new("mask-divider"))
        .order(egui::Order::Middle)
        .fixed_pos(pos2(middle - GRAB_W, clear.top()))
        .show(ui.ctx(), |ui| {
            // Not focusable: a grip has nothing to do from the keyboard.
            let (strip, response) =
                ui.allocate_exact_size(vec2(2.0 * GRAB_W, clear.height()), Sense::DRAG);
            if response.hovered() || response.dragged() {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                ui.painter().vline(
                    strip.center().x,
                    strip.y_range(),
                    Stroke::new(1.0, colors.accent),
                );
            }
            response
                .dragged()
                .then(|| response.interact_pointer_pos())
                .flatten()
        })
        .inner;
    if let Some(pointer) = pointer {
        window.view.options.mask_split = split_at(stage, clear, pointer.x);
    }
}

/// The fraction of the stage a divide dragged to `x` leaves the model.
fn split_at(stage: Rect, clear: Rect, x: f32) -> f32 {
    let range = theme::MASK_SPLIT_RANGE;
    let raw = ((x - stage.left()) / stage.width()).clamp(*range.start(), *range.end());
    (divide(stage, clear, raw) - stage.left()) / stage.width()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage() -> Rect {
        Rect::from_min_max(pos2(0.0, 0.0), pos2(1000.0, 600.0))
    }

    #[test]
    fn the_cube_stands_centred_on_the_row_while_it_fits_beside_it() {
        let clear = Rect::from_min_max(pos2(200.0, 70.0), pos2(800.0, 600.0));
        let row = |right: f32| Some(Rect::from_min_max(pos2(400.0, 8.0), pos2(right, 68.0)));
        let fits = 800.0 - theme::FLOAT_GAP - view_cube::SIZE;
        assert_eq!(
            cube_corner(clear, row(fits)),
            pos2(800.0, 0.0),
            "centred, to the edge"
        );
        assert_eq!(cube_corner(clear, row(fits + 1.0)), pos2(800.0, 70.0));
        assert_eq!(cube_corner(clear, None), pos2(800.0, 70.0));
    }

    #[test]
    fn hints_centre_under_the_row_with_the_inspector_put_away() {
        let clear = Rect::from_min_max(pos2(8.0, 70.0), pos2(800.0, 600.0));
        let row = Rect::from_min_max(pos2(300.0, 8.0), pos2(700.0, 68.0));
        let hints = hint_room(clear, Some(row), 780.0);
        assert_eq!(hints.center().x, 500.0, "under the row's centre at 500");
        assert_eq!(hints.right(), 780.0, "clear of the cube at 780");
    }

    #[test]
    fn notices_centre_on_the_stage_the_layer_strip_leaves() {
        let strip = 1000.0 - 2.0 * theme::FLOAT_GAP - theme::LAYER_STRIP_W;
        assert_eq!(
            middle(stage(), theme::LAYER_STRIP_W),
            strip / 2.0,
            "halfway to the strip at {strip}"
        );
    }

    #[test]
    fn the_divide_stands_where_it_was_left() {
        let clear = Rect::from_min_max(pos2(200.0, 0.0), pos2(800.0, 600.0));
        assert_eq!(divide(stage(), clear, 0.4), 400.0);
        assert!((split_at(stage(), clear, 400.0) - 0.4).abs() < 1e-6);
    }

    #[test]
    fn the_divide_stays_clear_of_the_side_cards() {
        let clear = Rect::from_min_max(pos2(200.0, 0.0), pos2(800.0, 600.0));
        assert_eq!(divide(stage(), clear, 0.05), 200.0 + SIDE_MIN);
        assert_eq!(divide(stage(), clear, 0.95), 800.0 - SIDE_MIN);
    }

    #[test]
    fn a_stage_too_narrow_to_divide_is_cut_down_the_middle_of_its_room() {
        let clear = Rect::from_min_max(pos2(400.0, 0.0), pos2(600.0, 600.0));
        assert_eq!(divide(stage(), clear, 0.2), 500.0);
    }
}
