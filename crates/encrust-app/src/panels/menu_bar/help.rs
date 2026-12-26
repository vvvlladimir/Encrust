//! What the Help menu of macOS holds beside the items other platforms keep elsewhere.

use super::{Entry, Item};
use crate::i18n::tr;

const FEATURES: &str = concat!(
    env!("CARGO_PKG_REPOSITORY"),
    "/blob/v",
    env!("CARGO_PKG_VERSION"),
    "/docs/features.md"
);

/// The menu, with the items marked [`super::Role::Help`] in it.
pub fn entries(marked: Vec<Entry>) -> Vec<Entry> {
    let pages = Item::new(None, tr!("app-menu-encrust-help"), |ctx, _| {
        ctx.open_url(egui::OpenUrl::new_tab(FEATURES));
    });
    let report = Item::new(None, tr!("app-menu-report"), |_, window| {
        window.machine.report.open = true;
    });
    let mut entries = vec![pages.into()];
    entries.extend(marked);
    entries.push(Entry::Rule);
    entries.push(report.into());
    entries
}
