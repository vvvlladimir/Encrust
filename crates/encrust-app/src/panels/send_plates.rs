//! The Send plates sheet: where each plate goes before Send all starts, each plate's printer,
//! resin and machine changed in place, and plates switched off (`docs/design/ui-screens/windows.md`).

use std::collections::BTreeSet;

use egui::{Align, Layout, ScrollArea, Ui};

use super::Window;
use super::slice::every_plate::{self, Way};
use crate::i18n::tr;
use crate::scene::{MachineIds, PlateKey};
use crate::ui::theme::layout::send_sheet::{
    CHROME_H, ROW_GAP, ROWS_MAX_H, SCREEN_MARGIN, SEND_W, SHEET_W,
};
use crate::ui::{
    Inline, dialog, dialog_head, dialog_width, hairline, icon, inline_button, quiet_button,
    state_word, theme,
};

mod row;

/// What a row asked for this frame.
pub(super) enum Asked {
    Switch(PlateKey),
    Machine(u32, MachineIds),
    SendTo(u32, Option<String>),
}

/// Shows the sheet while it is open; Esc, the cross or Cancel puts it away.
pub fn ui(ctx: &egui::Context, window: &mut Window) {
    let Some(sheet) = window.machine.network.send_sheet.take() else {
        return;
    };
    let screen = crate::ui::dialog_room(ctx);
    let width = dialog_width(ctx, SHEET_W);
    let rows_h = (screen.height() - SCREEN_MARGIN - CHROME_H).min(ROWS_MAX_H);
    let routes = every_plate::routes(window, &sheet);
    let blocker = every_plate::run_blocker(window, &routes);
    let mut asked = None;
    let mut send = false;
    let shown = dialog(ctx, egui::Id::new("send-plates"), 18).show(ctx, |ui| {
        ui.set_width(width);
        let close = dialog_head(ui, icon::NETWORK, &tr!("send-plates-title"));
        hairline(ui);
        ScrollArea::vertical()
            .max_height(rows_h.max(0.0))
            .auto_shrink([false, true])
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = ROW_GAP;
                for (plate, way) in &routes {
                    asked = row::ui(ui, window, (*plate, way)).or(asked.take());
                }
            });
        hairline(ui);
        let (cancel, pressed) = foot(ui, &routes, blocker.as_deref());
        send = pressed;
        close || cancel
    });
    window.machine.network.send_sheet = Some(sheet);
    if let Some(asked) = asked {
        answer(window, asked);
    }
    if shown.inner || shown.should_close() {
        window.machine.network.send_sheet = None;
    } else if send {
        every_plate::send_every_plate(window);
    }
}

/// How many plates go to how many printers, and Cancel and Send; answers which was pressed.
fn foot(ui: &mut Ui, routes: &[(u32, Way)], blocker: Option<&str>) -> (bool, bool) {
    let going = routes.iter().filter(|(_, way)| goes(way)).count();
    let printers: BTreeSet<&str> = (routes.iter())
        .filter_map(|(_, way)| match way {
            Way::To(to) => Some(to.key.as_str()),
            _ => None,
        })
        .collect();
    let summary = match printers.len() {
        0 => tr!("send-plates-count", count = going, total = routes.len()),
        printers => tr!(
            "send-plates-summary",
            count = going,
            total = routes.len(),
            printers = printers
        ),
    };
    let mut answer = (false, false);
    ui.horizontal(|ui| {
        state_word(ui, &summary, theme::colors().text_low);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let label = tr!("send-plates-send", count = going);
            let primary = Inline::new(&label).primary().enabled(blocker.is_none());
            let send = ui
                .allocate_ui(egui::vec2(SEND_W, theme::BUTTON_H), |ui| {
                    inline_button(ui, primary)
                })
                .inner;
            let send = match blocker {
                Some(why) => send.on_disabled_hover_text(why),
                None => send,
            };
            answer.1 = send.clicked();
            answer.0 = quiet_button(ui, "", &tr!("common-cancel"), false, true).clicked();
        });
    });
    answer
}

/// Whether a plate is in the run: switched on on a printer that takes files.
fn goes(way: &Way) -> bool {
    matches!(way, Way::To(_) | Way::Cannot(_))
}

/// Does what a row asked: a plate switched on or off, or its machine or printer changed as
/// one undo step (ADR 0498).
fn answer(window: &mut Window, asked: Asked) {
    let doc = &mut *window.doc;
    let before = doc.scene.plates().to_vec();
    match asked {
        Asked::Switch(key) => {
            if let Some(sheet) = window.machine.network.send_sheet.as_mut()
                && !sheet.skipped.remove(&key)
            {
                sheet.skipped.insert(key);
            }
            return;
        }
        Asked::Machine(plate, ids) => doc.scene.set_plate_machine(plate, ids),
        Asked::SendTo(plate, address) => doc.scene.set_plate_send_to(plate, address),
    }
    doc.history.record_machines(before);
}
