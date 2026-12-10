//! The File menu's export rows: the models as a 3MF or STL for another program (ADR 0484).

use super::clicked;
use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::MenuRow;

/// Export models, and Export without supports where a model has any. Off, the first row says
/// what stands in the way.
pub(super) fn export_items(ui: &mut egui::Ui, window: &mut Window) {
    let blocker = blocker(window);
    let supported = window.doc.scene.targets().any(|object| {
        object
            .supports
            .meshes()
            .is_some_and(|trees| !trees.is_empty())
    });
    let label = tr!("menu-export-models");
    if clicked(ui, &MenuRow::new(None, &label).unless(blocker.as_deref())) {
        crate::export::export(window, true);
    }
    let bare = tr!("menu-export-without-supports");
    if supported && clicked(ui, &MenuRow::new(None, &bare).enabled(blocker.is_none())) {
        crate::export::export(window, false);
    }
}

/// Why the models cannot be exported now, if they cannot.
fn blocker(window: &Window) -> Option<String> {
    let scene = &window.doc.scene;
    if scene.targets().next().is_none() {
        Some(tr!("menu-plate-empty"))
    } else if scene.supports_pending(scene.active_plate()) {
        Some(tr!("menu-export-supports-growing"))
    } else if window.machine.exporting.is_running() {
        Some(tr!("menu-exporting-already"))
    } else {
        None
    }
}
