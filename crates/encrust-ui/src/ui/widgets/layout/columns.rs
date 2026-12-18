use egui::{Align, Layout, Ui, vec2};

use crate::ui::theme;

/// `count` groups of fields side by side, as many to a row as the width holds at `min_w`
/// each and spread evenly over the rows, each at most a form block's width; one under
/// another where only one fits. `add` draws group `index`, in order.
pub fn group_columns(ui: &mut Ui, count: usize, min_w: f32, mut add: impl FnMut(&mut Ui, usize)) {
    let gap = theme::BLOCK_GAP;
    let width = ui.available_width();
    let per_row = columns_for(width, min_w, count);
    let column_w =
        ((width - gap * (per_row - 1) as f32) / per_row as f32).min(theme::BLOCK_FIELDS_W);
    let spacing = ui.spacing().item_spacing;
    for first in (0..count).step_by(per_row) {
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            for index in first..(first + per_row).min(count) {
                ui.allocate_ui_with_layout(
                    vec2(column_w, 0.0),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(column_w);
                        ui.spacing_mut().item_spacing = spacing;
                        add(ui, index);
                    },
                );
            }
        });
    }
}

/// How many of `count` groups at least `min_w` wide stand in a row `width` wide: as many as
/// fit, then evened out so no row is left short (four in two rows of two, not 3 + 1).
fn columns_for(width: f32, min_w: f32, count: usize) -> usize {
    let gap = theme::BLOCK_GAP;
    let fit = ((width + gap) / (min_w + gap)).floor().max(1.0) as usize;
    let rows = count.div_ceil(fit).max(1);
    count.div_ceil(rows).max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The width `columns` groups take side by side.
    fn room_for(columns: usize) -> f32 {
        theme::GROUP_MIN_W * columns as f32 + theme::BLOCK_GAP * (columns - 1) as f32
    }

    #[test]
    fn a_narrow_form_stacks_its_groups() {
        assert_eq!(columns_for(room_for(2) - 1.0, theme::GROUP_MIN_W, 4), 1);
    }

    #[test]
    fn four_groups_with_room_for_three_stand_two_by_two() {
        assert_eq!(columns_for(room_for(3), theme::GROUP_MIN_W, 4), 2);
    }

    #[test]
    fn groups_with_room_for_all_stand_in_one_row() {
        assert_eq!(columns_for(room_for(4), theme::GROUP_MIN_W, 4), 4);
        assert_eq!(columns_for(room_for(9), theme::GROUP_MIN_W, 4), 4);
    }

    #[test]
    fn no_groups_take_one_column() {
        assert_eq!(columns_for(room_for(3), theme::GROUP_MIN_W, 0), 1);
    }
}
