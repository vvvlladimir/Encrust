//! The Encrust design layer: the tokens the window is painted with and the widgets built
//! from them. See `docs/design/ui-design-system.md`.
//!
//! No colour, radius, gap or font size is written anywhere else in the window.

pub mod fonts;
mod garland;
mod hands;
pub mod icon;
pub mod kept;
mod snow;
pub mod theme;
mod wake;
mod widgets;

#[cfg(test)]
pub(crate) use widgets::fixtures;

pub use garland::Garland;
pub use hands::{Hands, by_fingers, by_hand, has_keys, on_touch, set_hands};
pub use snow::Snow;
pub use widgets::colour_field;
pub use widgets::window_frame;
pub use widgets::{
    Aside, ChooserRow, Lead, chooser_foot, chooser_frame, chooser_group, chooser_row,
    chooser_row_with, chooser_switch, group_name,
};
pub use widgets::{BindingPress, BindingRow, Recording, binding_row};
pub use widgets::{CardLook, StepState, boxed, bullet, release_hero, steps, tag_label, theme_card};
pub use widgets::{
    Carried, FlowButton, Held, Inline, IssueHead, JobLine, ListRow, NoticeReply, PairSide,
    RailButton, Segment, Segmented, SquareLook, Stoppable, address_field, ago, answered_row,
    axis_label, bar_pill, bare_switch, bin_button, blocked_hover, body_and_foot, card, card_foot,
    card_title, carried_row, choice_row, close_tip, compact_button, companion_button,
    companion_square, confirm_bin, count_row, describe, described, describing, dialog, dialog_head,
    dialog_room, duration, empty_state, field_label, field_note, filter_chip, flow_buttons,
    focus_ring, found_row, group_columns, hairline, heading, help_mark, hint, hint_bar,
    hint_bar_names, hover_mix, icon_button, icon_toggle, inline_button, inset, is_renaming,
    issue_card, issue_line, issue_lines, issue_list, issue_row, job_notice,
    keep_clear_of_system_buttons, limit_verdict, limited_pair_row, limited_row, list, list_row,
    message_notice, meta, mode_column, mode_group, nested, notice, notice_card, notice_card_beside,
    notice_go, number_field, number_row, numbered_square, offered_row, page_trail, pair_head,
    palette_dialog, picker_row, picture_square, primary_button, primary_with_companion,
    progress_bar, progress_bar_of, quiet_button, quiet_square, rail_button, readings, rename_box,
    row_name, search_button, secondary_button, section, section_with_action, section_with_actions,
    section_with_switch, spinner, split_primary, start_rename, subheading, subheading_with_switch,
    summary_button, swatch, switch, switch_with_toggle, text_area, text_block, text_box, text_row,
    toggle_button, tone, unit_field, vertical_hairline, zone_button,
};
pub use widgets::{ChainAction, ChainStep, chain_drop_mark, chain_ghost, chain_seam, chain_step};
pub use widgets::{ChipPart, name_line, paint_chip, row_mark};
pub use widgets::{ConditionName, ConditionRow, condition_row, field_error};
pub use widgets::{Confirm, any_armed, confirm_button, is_armed, key_foot, key_row};
pub use widgets::{
    DEVICE_OPEN_INSET, DeviceRow, device_row, print_picture, share_figure, title_line,
};
pub use widgets::{
    DropdownFace, DropdownRow, MENU_GAP, dropdown, dropdown_menu, dropdown_menu_wide, dropdown_row,
    dropdown_search_menu,
};
pub use widgets::{EntryRow, ModelRow, entry_row, model_row};
pub use widgets::{
    Figure, ZoomPress, details_fold, figure_grid, small_icon_button, small_icon_toggle,
    split_readings, tag, two_line_button, zoom_bar,
};
pub use widgets::{GRIP_H, sheet_frame, sheet_grip, sheet_ground};
pub use widgets::{HELP_D, SWITCH_W};
pub use widgets::{
    LAYER_HANDLE, LAYER_RISK_HOT, LAYER_RISK_REACH, LayerMark, LayerMarks, PROFILE_PITCH,
    paint_layer_track, span_fraction, up,
};
pub use widgets::{
    MENU_W, MenuRow, context_menu, menu_button, menu_row, menu_rule, menu_style, menu_sub,
    popup_menu,
};
pub use widgets::{NAV_ROW_H, NavAside, find_line, nav_row, palette_field, palette_row};
pub use widgets::{PICKER_ICON_SQUARE, PickerLine, eye_square, picker_foot, picker_line};
pub use widgets::{
    PictureTile, TILE_PICTURE_H, ZoneWords, drop_zone_box, picture_tile, start_title,
};
pub use widgets::{ReadoutWords, layer_readout};
pub use widgets::{RingLook, paint_ring, ring_badge};
pub use widgets::{TouchChip, touch_bar, touch_said};
pub use widgets::{ZONE_INSET, inline_button_w};
pub use widgets::{
    address_label, block_title_in, figure_line, file_line, page_heading, page_title, state_word,
    status_dot, tool_title, verdict_card,
};
pub use widgets::{
    bar_button, bar_confirm, dialog_width, heading_button, is_short, layer_strip_w, on_phone,
    small_screen,
};
pub use widgets::{paragraph, text_w};
