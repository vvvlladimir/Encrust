//! The top bar at a phone's width: every menu behind one button, the machine and the resin on
//! one chip, Undo, and the rest behind another (ADR 0514).

use egui::{Align, Layout, PopupCloseBehavior, Rect, UiBuilder};

use super::menus::{action_row, clicked, edit_menu, file_menu, menus, view_menu};
use crate::i18n::tr;
use crate::panels::{Window, layers_and_exposure, printer_card};
use crate::profiles;
use crate::shortcuts::{self, Action, act};
use crate::ui::theme::layout::title_bar::{ENDS_GAP, GRAB_W, PHONE_CHIP_LEAST_W, PHONE_CHIP_W};
use crate::ui::{
    DropdownFace, MENU_W, MenuRow, Segment, Segmented, chooser_foot, chooser_frame, dropdown,
    hairline, icon, icon_button, kept, menu_style, popup_menu, theme,
};
use crate::workspace::Tool;

/// The bar's controls in `bar`: the menus, the chip in what is left, Undo and the rest.
pub(super) fn ui(ui: &mut egui::Ui, window: &mut Window, bar: Rect) {
    let end = |layout| UiBuilder::new().max_rect(bar).layout(layout);
    let right = ui.scope_builder(end(Layout::right_to_left(Align::Center)), |ui| {
        ui.spacing_mut().item_spacing.x = theme::BUTTON_GAP;
        super::window_buttons(ui);
        more(ui, window);
        let undo = shortcuts::tooltip(Action::Undo);
        let undone = ui
            .add_enabled_ui(window.doc.history.can_undo(), |ui| {
                icon_button(ui, icon::UNDO, &undo).clicked()
            })
            .inner;
        if undone {
            act(window, Action::Undo);
        }
        super::badges::update_badge(ui, window.machine, true);
    });
    let left = ui.scope_builder(end(Layout::left_to_right(Align::Center)), |ui| {
        #[cfg(target_os = "macos")]
        ui.add_space(crate::traffic_lights::ROOM);
        every_menu(ui, window);
    });
    let (from, to) = (left.response.rect.right(), right.response.rect.left());
    let grab = if cfg!(target_arch = "wasm32") {
        0.0
    } else {
        GRAB_W
    };
    let room = bar
        .with_min_x(from + ENDS_GAP)
        .with_max_x(to - ENDS_GAP - grab);
    if room.width() > 0.0 {
        let middle = Layout::left_to_right(Align::Center);
        ui.scope_builder(UiBuilder::new().max_rect(room).layout(middle), |ui| {
            if room.width() >= PHONE_CHIP_LEAST_W + 2.0 * (theme::CHIP_H + theme::BUTTON_GAP) {
                ui.spacing_mut().item_spacing.x = theme::BUTTON_GAP;
                printer_card::ring::ui(ui, window);
                super::agents::ring(ui, window);
            }
            let width = ui.available_width().min(PHONE_CHIP_W);
            chip(ui, window, width);
        });
    }
}

/// File, Edit and View behind one button, a switch at the top between them.
fn every_menu(ui: &mut egui::Ui, window: &mut Window) {
    let button = icon_button(ui, icon::MENU, &tr!("bar-menu"));
    let shown = egui::Id::new("phone-menu-shown");
    popup_menu(&button)
        .style(menu_style)
        .close_behavior(PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(MENU_W);
            let mut menu = kept::get::<usize>(ui.ctx(), shown).unwrap_or(0);
            let names = menus();
            let segments: Vec<Segment<usize>> = (names.iter().enumerate())
                .map(|(index, name)| Segment::new(index, name.as_str()))
                .collect();
            let switch = Segmented::new(&segments).width(MENU_W);
            if switch.show(ui, &mut menu) {
                kept::set(ui.ctx(), shown, &menu);
            }
            ui.add_space(theme::TOOLBAR_PAD);
            match menu {
                0 => file_menu(ui, window),
                1 => edit_menu(ui, window),
                _ => view_menu(ui, window),
            }
        });
}

/// What the wide bar shows and this one has no room for, and Redo.
fn more(ui: &mut egui::Ui, window: &mut Window) {
    let button = icon_button(ui, icon::MORE, &tr!("bar-more"));
    popup_menu(&button).style(menu_style).show(|ui| {
        ui.set_width(MENU_W);
        let redo = tr!("action-redo");
        let redo = action_row(Some(icon::REDO), &redo, Action::Redo);
        if clicked(ui, &redo.enabled(window.doc.history.can_redo())) {
            act(window, Action::Redo);
        }
        let find = tr!("action-find");
        if clicked(ui, &action_row(Some(icon::FIND), &find, Action::Find)) {
            act(window, Action::Find);
        }
        let settings = tr!("menu-settings");
        let row = action_row(Some(icon::SETTINGS), &settings, Action::Settings);
        if clicked(ui, &row) {
            act(window, Action::Settings);
        }
        if clicked(ui, &MenuRow::new(Some(icon::BUG), &tr!("report-title"))) {
            window.machine.report.open = true;
        }
    });
}

/// The machine and the resin on one chip `width` wide; a press lists both and the way to the
/// print settings.
fn chip(ui: &mut egui::Ui, window: &mut Window, width: f32) {
    let slicing = &window.machine.slicing;
    let printer = match &slicing.printer {
        Some(profile) => profile.name.clone(),
        None => window.doc.plate.display_name(),
    };
    let name = format!("{printer} · {}", slicing.resin_name());
    let chip = dropdown(ui, &DropdownFace::plain(icon::PRINTER, &name), width);
    popup_menu(&chip)
        .frame(chooser_frame())
        .width(theme::CHOOSER_W)
        .gap(theme::CHOOSER_GAP)
        .show(|ui| {
            let most = ui.ctx().content_rect().height() - 2.0 * theme::TOP_BAR_H;
            egui::ScrollArea::vertical()
                .max_height(most.max(0.0))
                .show(ui, |ui| {
                    ui.push_id("machines", |ui| profiles::printer_menu(ui, window));
                    hairline(ui);
                    ui.push_id("resins", |ui| profiles::resin_menu(ui, window.machine));
                    let layers = layers_and_exposure(window.machine);
                    let settings = tr!(
                        "chip-settings",
                        tool = Tool::PrintSettings.label(),
                        summary = layers
                    );
                    if chooser_foot(ui, icon::PARAMETERS, &settings).clicked() {
                        ui.close();
                        shortcuts::pick(window, Tool::PrintSettings);
                    }
                });
        });
}
