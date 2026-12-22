//! The Resins tab: the resins set up on the machine as a table, narrowed by type, with the
//! one picked opened in its form or put under the plate.

use egui::{Align, Layout, Rect, RichText, Ui, pos2, vec2};
use printer_profiles::{Kind, MaterialProfile};

use super::{Action, ZONE_GAP};
use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::settings::confirm::cost;
use crate::panels::settings::resin;
use crate::settings::{Deleting, Node, pool_for, resins_of};
use crate::ui::theme::layout::settings_machines_resins::{FILTERS_H, MENU_W};
use crate::ui::window_frame::{SIDE_PAD, Table, child, scrolled, with_footer};
use crate::ui::{
    Confirm, Inline, SquareLook, confirm_bin, describe, filter_chip, icon, inline_button,
    quiet_button, theme, zone_button,
};
use crate::ui::{bar_button, bar_confirm, heading_button, on_phone};

/// The resins' columns, each starting at a share of the width; the figures are set flush
/// right against the start of the next. The room before the name holds the resin's colour.
const TABLE: Table = Table {
    heads: || {
        vec![
            tr!("table-profile"),
            tr!("resins-type"),
            tr!("resins-layer"),
            tr!("print-exposure"),
            tr!("resins-bottom"),
        ]
    },
    columns: &[0.0, 0.46, 0.66, 0.78, 0.9],
    words: 2,
    lead: 26.0,
    on_phone: &[(0, 0.0), (2, 0.46), (3, 0.62), (4, 0.82)],
};

/// The tab, laid out in `content`: the form of the resin being edited, the table, or the
/// ways to a first resin when there is nothing to put in it.
pub(super) fn tab(
    ui: &mut Ui,
    content: Rect,
    window: &mut Window,
    printer: &str,
    action: &mut Option<Action>,
) {
    let settings = &window.machine.settings;
    let picked = match &settings.node {
        Some(Node::Resin { resin, .. }) => Some(resin.clone()),
        _ => None,
    };
    let catalogue = &window.machine.slicing.catalogue;
    if resins_of(catalogue, printer).next().is_none() && !settings.editing_resin {
        let room = content.shrink2(vec2(SIDE_PAD, 20.0));
        return first_resin(ui, room, catalogue, printer, action);
    }
    let (mut body, mut bar) = with_footer(ui, content);
    if settings.editing_resin && settings.resin.is_some() {
        scrolled(&mut body, |ui| {
            // A phone's title row has the way back.
            if !on_phone(ui.ctx())
                && quiet_button(ui, icon::BACK, &tr!("resins-every"), false, true).clicked()
            {
                window.machine.settings.editing_resin = false;
            }
            resin::form(ui, window);
        });
    } else {
        let top = body.max_rect();
        let filters = top.with_max_y(top.top() + FILTERS_H);
        filter_row(
            &mut child(&mut body, filters.shrink2(vec2(SIDE_PAD, 0.0))),
            window,
            printer,
            action,
        );
        let rows = Rect::from_min_max(
            pos2(top.left() + SIDE_PAD, filters.bottom()),
            pos2(top.right() - SIDE_PAD, top.bottom()),
        );
        table(
            &mut child(&mut body, rows),
            window,
            printer,
            picked.as_deref(),
            action,
        );
    }
    actions(&mut bar, window, printer, picked.as_deref(), action);
}

/// The two ways to a machine's first resin over the whole tab, side by side or on a phone
/// one under the other. Adding one
/// asks what from only when the pool has something to offer.
fn first_resin(
    ui: &mut Ui,
    room: Rect,
    catalogue: &printer_profiles::Catalogue,
    printer: &str,
    action: &mut Option<Action>,
) {
    let (left, right) = match on_phone(ui.ctx()) {
        true => {
            let half = (room.height() - ZONE_GAP) / 2.0;
            let top = room.with_max_y(room.top() + half);
            (top, room.with_min_y(top.bottom() + ZONE_GAP))
        }
        false => {
            let half = (room.width() - ZONE_GAP) / 2.0;
            let left = room.with_max_x(room.left() + half);
            (left, room.with_min_x(left.right() + ZONE_GAP))
        }
    };
    let by_hand = tr!("resins-by-hand");
    let add = zone_button(ui, left, icon::ADD, &tr!("resins-add"), &by_hand);
    if pool_for(catalogue, printer).next().is_none() {
        if add.clicked() {
            *action = Some(Action::NewResin(printer.to_owned()));
        }
    } else {
        crate::ui::popup_menu(&add).show(|ui| add_choices(ui, catalogue, printer, action));
    }
    let from_file = tr!("resins-from-file");
    if zone_button(ui, right, icon::IMPORT, &tr!("resins-import"), &from_file).clicked() {
        *action = Some(Action::Import(Kind::Resin));
    }
}

/// Every type of resin on the machine as a filter, and the ways to add one.
fn filter_row(ui: &mut Ui, window: &mut Window, printer: &str, action: &mut Option<Action>) {
    let catalogue = &window.machine.slicing.catalogue;
    let mut kinds: Vec<String> = resins_of(catalogue, printer)
        .map(|(_, resin)| resin.details.kind.trim().to_owned())
        .filter(|kind| !kind.is_empty())
        .collect();
    kinds.sort_by_key(|kind| kind.to_lowercase());
    kinds.dedup();
    let chosen = &mut window.machine.settings.kind;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = theme::BUTTON_GAP;
        add_menu(ui, catalogue, printer, action);
        if heading_button(ui, icon::IMPORT, &tr!("settings-import")).clicked() {
            *action = Some(Action::Import(Kind::Resin));
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            kind_chips(ui, kinds, chosen);
        });
    });
}

/// The filters in a row, those with no room for them reached by a swipe.
fn kind_chips(ui: &mut Ui, kinds: Vec<String>, chosen: &mut Option<String>) {
    let hidden = egui::scroll_area::ScrollBarVisibility::AlwaysHidden;
    let chips = egui::ScrollArea::horizontal()
        .id_salt("resin-kinds")
        .scroll_bar_visibility(hidden);
    chips.show(ui, |ui| {
        ui.horizontal_centered(|ui| {
            if filter_chip(ui, &tr!("resins-all-types"), chosen.is_none()).clicked() {
                *chosen = None;
            }
            for kind in kinds {
                if filter_chip(ui, &kind, chosen.as_deref() == Some(kind.as_str())).clicked() {
                    *chosen = Some(kind);
                }
            }
        });
    });
}

/// A new resin, or one out of the pool of every resin some printer has.
fn add_menu(
    ui: &mut Ui,
    catalogue: &printer_profiles::Catalogue,
    printer: &str,
    action: &mut Option<Action>,
) {
    let button = heading_button(ui, icon::ADD, &tr!("resins-add"));
    // A pool resin's bin asks by a second press, so a click inside leaves the menu open.
    crate::ui::popup_menu(&button)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| add_choices(ui, catalogue, printer, action));
}

/// What the menu of a new resin offers: one from nothing, or one out of the pool.
fn add_choices(
    ui: &mut Ui,
    catalogue: &printer_profiles::Catalogue,
    printer: &str,
    action: &mut Option<Action>,
) {
    ui.set_width(MENU_W);
    if ui.button(tr!("settings-new-resin")).clicked() {
        *action = Some(Action::NewResin(printer.to_owned()));
        ui.close();
    }
    ui.separator();
    crate::ui::paragraph(
        ui,
        RichText::new(tr!("resins-from-pool"))
            .font(theme::small())
            .color(theme::colors().text_low),
    );
    let mut empty = true;
    for (id, resin) in pool_for(catalogue, printer) {
        empty = false;
        ui.horizontal(|ui| {
            if ui.button(&resin.name).clicked() {
                *action = Some(Action::AddResin {
                    printer: printer.to_owned(),
                    resin: id.to_owned(),
                });
                ui.close();
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let deleting = Deleting::Resin(id.to_owned());
                let side = theme::BUTTON_H;
                let (_, bin) = ui.allocate_exact_size(vec2(side, side), egui::Sense::click());
                let bin = bin.on_hover_text(cost(catalogue, &deleting));
                if confirm_bin(ui, bin, SquareLook::Quiet, &tr!("resins-delete"), true) {
                    *action = Some(Action::Delete(deleting));
                }
            });
        });
    }
    if empty {
        describe(ui, &tr!("resins-all-here"));
    }
}

/// The resins on the machine, the type filter applied, under a row of column names.
fn table(
    ui: &mut Ui,
    window: &Window,
    printer: &str,
    picked: Option<&str>,
    action: &mut Option<Action>,
) {
    let settings = &window.machine.settings;
    let slicing = &window.machine.slicing;
    let in_hand = (slicing.printer_id.as_deref() == Some(printer))
        .then_some(slicing.resin_id.as_deref())
        .flatten();
    let wanted = settings.kind.as_deref();
    let shown: Vec<(&str, &MaterialProfile)> = resins_of(&slicing.catalogue, printer)
        .filter(|(_, resin)| wanted.is_none_or(|kind| kind == resin.details.kind.trim()))
        .collect();
    TABLE.head_row(ui);
    let scroll = egui::ScrollArea::vertical().id_salt("resin-table");
    scroll.auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        if shown.is_empty() {
            ui.add_space(theme::PANEL_PAD);
            describe(ui, &tr!("resins-none-here"));
        }
        for (id, resin) in shown {
            let here = resin.starting_point(printer);
            let row = resin_row(ui, &here, resin, picked == Some(id), in_hand == Some(id));
            let node = Node::Resin {
                printer: printer.to_owned(),
                resin: id.to_owned(),
            };
            if row.double_clicked() {
                *action = Some(Action::Edit(node));
            } else if row.clicked() {
                *action = Some(Action::Pick(node));
            }
        }
    });
}

/// One resin: its colour and name, its type, and what this machine exposes it at.
fn resin_row(
    ui: &mut Ui,
    here: &MaterialProfile,
    resin: &MaterialProfile,
    picked: bool,
    in_hand: bool,
) -> egui::Response {
    let colors = theme::colors();
    let cells = [
        resin.name.clone(),
        resin.details.kind.clone(),
        tr!(
            "value-um",
            value = format!("{:.0}", here.layer_height_mm * 1000.0)
        ),
        tr!("value-s", value = format!("{:.1}", here.exposure_s)),
        tr!("value-s", value = format!("{:.0}", here.bottom_exposure_s)),
    ];
    let response = TABLE.row(ui, &resin.name, picked, &cells);
    let swatch = theme::resin_swatch(resin.details.color);
    let end = in_hand.then_some((icon::IN_HAND, colors.accent_soft));
    TABLE.mark_row(ui, &response, swatch, end);
    response.on_hover_text_at_pointer(match in_hand {
        true => tr!("resins-row-in-hand"),
        false => tr!("resins-row"),
    })
}

/// What the bar offers for the resin picked in the table, and putting it under the plate.
fn actions(
    ui: &mut Ui,
    window: &Window,
    printer: &str,
    picked: Option<&str>,
    action: &mut Option<Action>,
) {
    let editing = window.machine.settings.editing_resin;
    let node = |resin: &str| Node::Resin {
        printer: printer.to_owned(),
        resin: resin.to_owned(),
    };
    let some = picked.is_some();
    if !editing && bar_button(ui, icon::EDIT, &tr!("profiles-edit"), some).clicked() {
        *action = picked.map(|resin| Action::Edit(node(resin)));
    }
    if bar_button(ui, icon::DUPLICATE, &tr!("action-duplicate"), some).clicked() {
        *action = picked.map(|resin| Action::DuplicateResin {
            printer: printer.to_owned(),
            resin: resin.to_owned(),
        });
    }
    if bar_button(ui, icon::EXPORT, &tr!("common-export"), some).clicked() {
        *action = picked.map(|resin| Action::Export(Kind::Resin, resin.to_owned()));
    }
    take_off(ui, window, printer, picked, action);
    use_resin(ui, window, printer, picked, action);
}

/// Taking the resin picked off the machine, by a second press.
fn take_off(
    ui: &mut Ui,
    window: &Window,
    printer: &str,
    picked: Option<&str>,
    action: &mut Option<Action>,
) {
    let take_off = picked.map(|resin| Deleting::ResinOff {
        printer: printer.to_owned(),
        resin: resin.to_owned(),
    });
    let tooltip = take_off.as_ref().map_or_else(String::new, |deleting| {
        cost(&window.machine.slicing.catalogue, deleting)
    });
    let button = Confirm {
        glyph: icon::REMOVE,
        text: &tr!("resins-take-off"),
        asked: &tr!("confirm-asked-take-off"),
        tooltip: &tooltip,
        enabled: picked.is_some(),
    };
    if bar_confirm(ui, &button) {
        *action = take_off.map(Action::Delete);
    }
}

/// Putting the resin picked under the plate, at the bar's right; the one in hand says so.
fn use_resin(
    ui: &mut Ui,
    window: &Window,
    printer: &str,
    picked: Option<&str>,
    action: &mut Option<Action>,
) {
    let slicing = &window.machine.slicing;
    let in_hand = picked.is_some()
        && slicing.printer_id.as_deref() == Some(printer)
        && slicing.resin_id.as_deref() == picked;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let label = if in_hand {
            tr!("machines-in-hand")
        } else {
            tr!("resins-use")
        };
        let enabled = picked.is_some() && !in_hand;
        let glyph = if in_hand { icon::IN_HAND } else { "" };
        let button = Inline::new(&label)
            .glyph(glyph)
            .primary_if(enabled)
            .enabled(enabled);
        if inline_button(ui, button).clicked() {
            *action = picked.map(|resin| Action::UseResin {
                printer: printer.to_owned(),
                resin: resin.to_owned(),
            });
        }
    });
}
