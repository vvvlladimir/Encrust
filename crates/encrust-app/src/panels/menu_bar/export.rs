//! The File menu's export items: the models as a 3MF or STL for another program (ADR 0484).

use super::{Entry, Item};
use crate::i18n::tr;
use crate::panels::Window;

/// Export models, and Export without supports where a model has any. Off, the first item says
/// what stands in the way.
pub(super) fn export_items(window: &Window) -> Vec<Entry> {
    let blocker = blocker(window);
    let supported = window.doc.scene.targets().any(|object| {
        object
            .supports
            .meshes()
            .is_some_and(|trees| !trees.is_empty())
    });
    let free = blocker.is_none();
    let models = Item::new(None, tr!("menu-export-models"), |_, window| {
        crate::export::export(window, true);
    });
    let mut entries = vec![models.unless(blocker).into()];
    if supported {
        let bare = Item::new(None, tr!("menu-export-without-supports"), |_, window| {
            crate::export::export(window, false);
        });
        entries.push(bare.enabled(free).into());
    }
    entries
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
