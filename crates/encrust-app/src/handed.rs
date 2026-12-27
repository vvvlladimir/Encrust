//! Files handed to the window between its frames, by a dialog or by macOS, and the window to wake
//! for them.

use std::cell::RefCell;
use std::path::PathBuf;

use crate::files::{Arrived, Handed, Wanted};

thread_local! {
    static HANDED: RefCell<Vec<Arrived>> = const { RefCell::new(Vec::new()) };
    static WAKE: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
}

/// Names the window to wake when something is handed over while it waits for input.
pub fn wake(ctx: &egui::Context) {
    WAKE.set(Some(ctx.clone()));
}

/// The context to wake when an answer comes, once the window has one.
pub fn context() -> Option<egui::Context> {
    WAKE.with_borrow(Clone::clone)
}

/// Hands the window the file a dialog for `wanted` named.
pub fn hand(wanted: Wanted, path: PathBuf) {
    HANDED.with_borrow_mut(|handed| handed.push(Arrived::File(wanted, Handed::Path(path))));
}

/// Hands the window files to open at once, and wakes it.
#[cfg(target_os = "macos")]
pub fn hand_together(paths: Vec<PathBuf>) {
    HANDED.with_borrow_mut(|handed| handed.push(Arrived::Together(paths)));
    if let Some(ctx) = context() {
        ctx.request_repaint();
    }
}

/// The files handed over since the last frame, each for what asked for it.
pub fn taken() -> Vec<Arrived> {
    HANDED.take()
}
