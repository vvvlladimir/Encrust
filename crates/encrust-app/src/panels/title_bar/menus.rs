//! The menus as the window draws them: File, Edit and View at the top bar's left end. What
//! they hold is `crate::panels::menu_bar`'s.

use egui::containers::menu::MenuConfig;
use egui::{Align, Layout, vec2};

use super::PAD;
use crate::panels::Window;
use crate::panels::menu_bar::{Does, Entry, Item, menus};
use crate::ui::theme::layout::title_bar_menus::{MENU_GAP, MENU_PAD, RECENT_W};
use crate::ui::{MENU_W, MenuRow, menu_row, menu_rule, menu_style, menu_sub, theme};

pub(super) fn menu(ui: &mut egui::Ui, window: &mut Window) {
    ui.scope(|ui| {
        let colors = theme::colors();
        let visuals = ui.visuals_mut();
        // The titles take the bar's icon squares' inks, which the theme's override would hide.
        visuals.override_text_color = None;
        visuals.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        visuals.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        visuals.widgets.inactive.fg_stroke.color = colors.text_mid;
        for state in [
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
            &mut visuals.widgets.open,
        ] {
            state.weak_bg_fill = colors.hover;
            state.bg_stroke = egui::Stroke::NONE;
            state.fg_stroke.color = colors.text_high;
        }
        // Room inside and between the titles, so each reads as a button of its own.
        ui.spacing_mut().button_padding.x = MENU_PAD;
        ui.spacing_mut().item_spacing.x = MENU_GAP;

        // A menu bar takes every point it is offered, so it is offered what its titles need.
        let font = egui::TextStyle::Button.resolve(ui.style());
        let pad = ui.spacing().button_padding.x * 2.0 + ui.spacing().item_spacing.x;
        let menus = menus();
        let width: f32 = menus
            .iter()
            .map(|menu| {
                let galley = ui.painter().layout_no_wrap(
                    menu.title.clone(),
                    font.clone(),
                    egui::Color32::WHITE,
                );
                galley.size().x + pad
            })
            .sum();
        let size = vec2(width, ui.available_height());
        ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
            let config = MenuConfig::new().style(menu_style);
            egui::MenuBar::new().config(config).ui(ui, |ui| {
                for menu in menus {
                    crate::ui::menu_button(ui, menu.title, |ui| {
                        ui.set_width(MENU_W);
                        let entries = (menu.entries)(window);
                        show(ui, window, entries);
                    });
                }
            });
        });
    });
    ui.add_space(PAD);
}

pub(super) fn show(ui: &mut egui::Ui, window: &mut Window, entries: Vec<Entry>) {
    for entry in entries {
        match entry {
            Entry::Item(item) => show_item(ui, window, item),
            Entry::Group(name) => crate::ui::chooser_group(ui, &name),
            Entry::Rule => menu_rule(ui),
        }
    }
}

/// An item with its keys beside it: the menu is where a shortcut is learned.
fn show_item(ui: &mut egui::Ui, window: &mut Window, item: Item) {
    let row = MenuRow {
        why: item.why.as_deref(),
        ..MenuRow::new(item.glyph, &item.label)
            .keys(item.beside())
            .enabled(item.enabled)
            .ticked(item.ticked)
    };
    match item.does {
        Does::Open { entries, wide } => {
            menu_sub(ui, &row, |ui| {
                if wide {
                    ui.set_width(RECENT_W);
                }
                show(ui, window, entries);
            });
        }
        Does::Run(run) => {
            let mut response = menu_row(ui, &row);
            if let Some(hint) = item.hint {
                response = response.on_hover_text(hint);
            }
            if response.clicked() {
                ui.close();
                run(ui.ctx(), window);
            }
        }
    }
}
