//! One printer over the window, everything about it at once, opened from the ring in the top
//! bar. See `docs/decisions/0264`.

use egui::RichText;

use super::{Face, colour_of, controls, face, history, job_lines, trouble_lines};
use crate::i18n::tr;
use crate::network::{Errand, Extras, Network, Reading, Target};
use crate::panels::Window;
use crate::ui::print_picture;
use crate::ui::theme::layout::printer_card_sheet::{
    CHROME_H, COLUMN_GAP, HISTORY_MIN_H, LOW_H, PHONE_CHROME_H, PICTURE, SHEET_W,
};
use crate::ui::{
    dialog, dialog_head, dialog_width, hairline, icon, on_phone, subheading, theme, tone,
};

/// Shows the printer the ring opened, while one is open, and carries out what it is
/// pressed for.
pub fn ui(ctx: &egui::Context, window: &mut Window) {
    let network = &mut window.machine.network;
    let Some(key) = network.open.clone() else {
        return;
    };
    let Some(target) = network.targets().into_iter().find(|t| t.key() == key) else {
        network.open = None;
        return;
    };
    let mut close = false;
    let mut errand = None;
    let modal = dialog(ctx, egui::Id::new("printer-sheet"), 18).show(ctx, |ui| {
        ui.set_width(dialog_width(ctx, SHEET_W));
        close = dialog_head(ui, icon::PRINTER, &network.label(&target));
        tone(ui, &about(&target), theme::colors().text_low);
        ui.add_space(theme::ITEM_GAP);
        hairline(ui);
        ui.add_space(theme::PANEL_PAD);
        let low = crate::ui::dialog_room(ctx).height() < LOW_H;
        errand = match on_phone(ctx) || low {
            true => {
                let most =
                    (crate::ui::dialog_room(ctx).height() - PHONE_CHROME_H).max(HISTORY_MIN_H);
                // The sheet is as tall as this says, or it settles at what it first had.
                egui::ScrollArea::vertical()
                    .max_height(most)
                    .min_scrolled_height(most)
                    .show(ui, |ui| body(ui, network, &target))
                    .inner
            }
            false => body(ui, network, &target),
        };
    });
    if close || modal.should_close() {
        network.open = None;
    }
    if let Some(errand) = errand {
        network.ask(&key, errand);
    }
}

/// The picture and the camera at the left, the print and its buttons at the right, the
/// prints it remembers under both.
fn body(ui: &mut egui::Ui, network: &Network, target: &Target<'_>) -> Option<Errand> {
    let key = target.key();
    let reading = network.reading(target);
    let extras = network.extras(&key);
    let face = face(network.reach(target), reading);
    let state = match reading {
        Some(Reading::State(state)) => Some(state),
        _ => None,
    };
    let mut errand = None;
    let left = |ui: &mut egui::Ui| {
        let texture = state
            .and_then(|state| state.job_id.as_ref())
            .and_then(|id| extras?.pictures.get(id)?.texture());
        match texture {
            Some(texture) => print_picture(ui, Some(texture), PICTURE),
            None => empty_picture(ui),
        }
        state.and_then(|state| controls::camera(ui, state, extras))
    };
    let right = |ui: &mut egui::Ui| doing(ui, &key, (&face, reading), extras);
    if on_phone(ui.ctx()) {
        errand = right(ui);
        ui.add_space(theme::PANEL_PAD);
        errand = errand.or(left(ui));
    } else {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(PICTURE.x);
                errand = left(ui);
            });
            ui.add_space(COLUMN_GAP);
            ui.vertical(|ui| errand = errand.take().or(right(ui)));
        });
    }
    if state.is_some() && matches!(target, Target::Sdcp(_)) {
        errand = errand.take().or(recent_prints(ui, extras));
    }
    errand
}

/// What the printer is doing, the buttons for it, its warmth and film, and what went wrong.
fn doing(
    ui: &mut egui::Ui,
    key: &str,
    (face, reading): (&Face, Option<&Reading>),
    extras: Option<&Extras>,
) -> Option<Errand> {
    let mut errand = None;
    crate::ui::paragraph(
        ui,
        RichText::new(&face.word)
            .font(theme::dialog_title())
            .color(colour_of(face.light)),
    );
    if let Some(job) = &face.job {
        job_lines(ui, job);
    }
    if let Some(Reading::State(state)) = reading {
        ui.add_space(theme::NOTE_GAP);
        errand = controls::buttons(ui, key, state, extras);
        ui.add_space(theme::NOTE_GAP);
        if let Some(warmth) = &face.warmth {
            tone(ui, warmth, theme::colors().text_mid);
        }
        controls::film(ui, state);
    }
    if let Some(Reading::Failed(trouble)) = reading {
        trouble_lines(ui, trouble);
    }
    if let Some(trouble) = extras.and_then(|extras| extras.trouble.as_ref()) {
        trouble_lines(ui, trouble);
    }
    errand
}

/// The prints the printer remembers, under a rule, as tall as its tiles allow.
fn recent_prints(ui: &mut egui::Ui, extras: Option<&Extras>) -> Option<Errand> {
    ui.add_space(theme::SECTION_GAP);
    hairline(ui);
    ui.add_space(theme::ROW_GAP);
    subheading(ui, &tr!("sheet-recent-prints"));
    // As tall as the tiles, up to what the window has left under them: a short window
    // scrolls the history rather than pushing the sheet off the screen.
    let prints = extras
        .and_then(|extras| extras.history.as_ref())
        .map_or(1, Vec::len);
    let wanted = history::height(prints, ui.available_width()) + HISTORY_MIN_H / 2.0;
    let left = ui.ctx().content_rect().bottom() - CHROME_H / 2.0 - ui.cursor().top();
    let height = wanted.min(left.max(HISTORY_MIN_H));
    egui::ScrollArea::vertical()
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| history::list(ui, extras))
        .inner
}

/// Where the picture of the plate goes before the printer has sent one.
fn empty_picture(ui: &mut egui::Ui) {
    let colors = theme::colors();
    let (rect, _) = ui.allocate_exact_size(PICTURE, egui::Sense::hover());
    ui.painter()
        .rect_filled(rect, theme::R_CONTROL, colors.sunken);
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        icon::PRINTER,
        theme::icon(theme::glyph::PICTURE),
        colors.text_low,
    );
}

/// The model, where it is and what it runs, on one line under the name.
fn about(target: &Target<'_>) -> String {
    match target {
        Target::Sdcp(printer) => {
            let mut parts = vec![printer.model.clone(), printer.address.to_string()];
            if !printer.firmware.is_empty() {
                parts.push(tr!("sheet-firmware", version = printer.firmware.clone()));
            }
            parts.retain(|part| !part.is_empty());
            parts.join(" · ")
        }
        Target::Prusa(_) => target.detail(),
    }
}
