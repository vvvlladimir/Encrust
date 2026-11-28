use super::rows::InHand;
use crate::i18n::tr;
use crate::panels::Window;
use crate::settings::keep_support;
use crate::ui::{icon, quiet_square, theme};
use anyhow::Context as _;

/// Save: over the automatic preset shown, at once, since none is ever added; for any
/// other, over the one it came from or as a new one.
pub(super) fn save_button(ui: &mut egui::Ui, window: &mut Window, hand: &InHand) {
    let tip = tr!("shape-save-tooltip");
    let button = quiet_square(ui, icon::SAVE, &tip, theme::BUTTON_H, hand.edited);
    if let Some(id) = &hand.auto_source {
        if button.clicked() {
            save_auto(window, id);
        }
        return;
    }
    let (mut over, mut as_new, mut update) = (false, false, false);
    crate::ui::popup_menu(&button).show(|ui| {
        let save = egui::Button::new(tr!("shape-save"));
        over = ui.add_enabled(hand.source.is_some(), save).clicked();
        as_new = ui.button(tr!("shape-save-as-new")).clicked();
        let latest = egui::Button::new(tr!("shape-take-up-saved"));
        update = ui.add_enabled(hand.behind, latest).clicked();
    });
    if over && let Some(id) = &hand.source {
        save_over(window, id);
    }
    if as_new {
        save_new(window);
    }
    window.tools.supports.latest_asked |= update;
}

/// Brings the group in hand up to its profile as saved now, what the plate edited kept, once
/// the picked models' own numbers are let go of (`scope::editing_supports`).
pub(in crate::panels::inspector) fn take_up_asked(window: &mut Window) {
    let tool = &mut window.tools.supports;
    if !std::mem::take(&mut tool.latest_asked) {
        return;
    }
    let group = tool.active;
    let taken = tool
        .take_up_latest(
            group,
            &window.machine.slicing.catalogue,
            &mut window.doc.scene,
        )
        .context(tr!("shape-cannot-take-up"));
    window.machine.status.report(&tr!("shape-taken-up"), taken);
}

pub(super) fn save_auto(window: &mut Window, id: &str) {
    let Some(profile) = window.tools.supports.auto.clone() else {
        return;
    };
    let kept = window
        .machine
        .slicing
        .catalogue
        .save_auto(id, &profile)
        .context(tr!("support-cannot-save"));
    window.machine.status.report(&tr!("shape-saved"), kept);
}

pub(super) fn save_over(window: &mut Window, id: &str) {
    let profile = window.tools.supports.profile.clone();
    let kept = window
        .machine
        .slicing
        .catalogue
        .save_support(id, &profile)
        .context(tr!("support-cannot-save"));
    window.machine.status.report(&tr!("shape-saved"), kept);
}

/// Saves the preset in hand under a name of its own, and opens it in the settings.
pub(super) fn save_new(window: &mut Window) {
    let profile = window.tools.supports.profile.clone();
    let kept = keep_support(&mut window.machine.slicing.catalogue, &profile)
        .context(tr!("support-cannot-save"));
    if window
        .machine
        .status
        .report(&tr!("shape-saved"), kept)
        .is_some()
    {
        window
            .machine
            .settings
            .open_supports(&window.machine.slicing.catalogue, &profile);
    }
}
