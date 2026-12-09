//! The note that some of the user's profile files would not read, and the way to give them
//! up for the shipped ones or delete them. See `docs/decisions/0344`.

use std::path::PathBuf;

use egui::Ui;

use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::{Inline, help_mark, icon, icon_button, inline_button, notice_card, theme, tone};

/// Whether any of the user's profile files was left out because it would not read, and the
/// note about them was not put away this run; a file that breaks after is noted again.
pub fn any(ctx: &egui::Context, window: &Window) -> bool {
    let files = paths(window);
    !files.is_empty() && ctx.data(|data| data.get_temp::<Vec<PathBuf>>(put_away())) != Some(files)
}

fn paths(window: &Window) -> Vec<PathBuf> {
    let files = window.machine.slicing.catalogue.unreadable();
    files.iter().map(|file| file.path.clone()).collect()
}

fn put_away() -> egui::Id {
    egui::Id::new("unreadable-profiles-put-away")
}

/// What the note says: how many files, why each, and Reset where a shipped profile stands
/// in for one of them, else Delete, with its glyph.
struct Said {
    label: String,
    reasons: Vec<String>,
    glyph: &'static str,
    action: String,
}

fn said(window: &Window) -> Option<Said> {
    let catalogue = &window.machine.slicing.catalogue;
    let files = catalogue.unreadable();
    if files.is_empty() {
        return None;
    }
    let reasons = files
        .iter()
        .map(|file| {
            tr!(
                "notice-unreadable-file",
                path = file.path.display().to_string(),
                reason = reason(&*file.error)
            )
        })
        .collect();
    let (glyph, action) = if files.iter().any(|file| catalogue.resets_to_shipped(file)) {
        (icon::RESET, tr!("notice-reset-profiles"))
    } else {
        (icon::REMOVE, tr!("notice-delete-profiles"))
    };
    Some(Said {
        label: tr!("notice-unreadable", count = files.len()),
        reasons,
        glyph,
        action,
    })
}

/// The note on the start page: how many files would not read, why behind the question
/// mark, Reset or Delete, asked about first, and a way to put it by.
pub fn row(ui: &mut Ui, window: &mut Window) {
    let Some(said) = said(window) else {
        return;
    };
    let (mut acted, mut closed) = (false, false);
    ui.horizontal(|ui| {
        tone(ui, &said.label, theme::colors().warn);
        help_mark(ui, &said.reasons);
        let action = Inline::new(&said.action).glyph(said.glyph).primary();
        acted = inline_button(ui, action).clicked();
        closed = icon_button(ui, icon::CANCEL, &tr!("notice-put-away")).clicked();
    });
    answer(ui, window, acted, closed);
}

/// The same note as a notice over the stage's foot, why on hover.
pub fn notice(ui: &mut Ui, window: &mut Window) {
    let Some(said) = said(window) else {
        return;
    };
    let shown = ui.scope(|ui| {
        notice_card(
            ui,
            icon::WARNING,
            theme::colors().warn,
            &said.label,
            None,
            Some(&said.action),
            Some(&tr!("notice-put-away")),
        )
    });
    let reply = shown.inner;
    shown.response.on_hover_text(said.reasons.join("\n"));
    answer(ui, window, reply.acted, reply.closed);
}

/// Asks about Reset or Delete, or puts the note by for this run.
fn answer(ui: &Ui, window: &mut Window, acted: bool, closed: bool) {
    if acted {
        window.machine.settings.reset_unreadable = true;
    }
    if closed {
        let files = paths(window);
        ui.data_mut(|data| data.insert_temp(put_away(), files));
    }
}

/// The error and every cause under it, outermost first.
fn reason(error: &dyn std::error::Error) -> String {
    let mut text = error.to_string();
    let mut cause = error.source();
    while let Some(next) = cause {
        text.push_str(": ");
        text.push_str(&next.to_string());
        cause = next.source();
    }
    text
}
