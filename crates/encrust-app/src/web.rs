//! What the window needs from a browser that a desktop gives it for free: threads, files,
//! and somewhere to keep its settings. Built for wasm32 alone; see ADR 0181 and
//! `docs/design/web-build.md`.

pub mod access;
pub mod edges;
pub mod face;
pub mod files;
pub mod keys;
pub mod memory;
pub mod opfs;
pub mod pictures;
pub mod profiles;
pub mod ready;
pub mod thread;

use std::cell::RefCell;

use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(module = "/src/web/thread.js")]
extern "C" {
    /// Whether the main pointer is a finger. Asked of the page, never of a worker.
    #[wasm_bindgen(js_name = worksByFingers)]
    pub fn works_by_fingers() -> bool;
}

thread_local! {
    /// The window's context, so that something the browser finishes between frames can
    /// ask for the next one.
    static CONTEXT: RefCell<Option<egui::Context>> = const { RefCell::new(None) };
}

/// Lets the browser wake the window.
pub fn hold_context(ctx: &egui::Context) {
    CONTEXT.with(|context| *context.borrow_mut() = Some(ctx.clone()));
}

pub fn repaint() {
    CONTEXT.with(|context| {
        if let Some(ctx) = context.borrow().as_ref() {
            ctx.request_repaint();
        }
    });
}

/// Whether the page has no room for the wide top bar.
pub fn is_narrow() -> bool {
    CONTEXT.with_borrow(|ctx| {
        ctx.as_ref()
            .is_some_and(|ctx| ctx.content_rect().width() < crate::ui::theme::WIDE_W)
    })
}

/// What the page remembers under `key`, which outlives the tab.
pub fn remembered(key: &str) -> Option<String> {
    local_storage()?.get_item(key).ok().flatten()
}

/// Remembers `text` under `key`. A browser that will not keep it loses nothing the user
/// asked for, so a failure is silent.
pub fn remember(key: &str, text: &str) {
    if let Some(storage) = local_storage() {
        let _ = storage.set_item(key, text);
    }
}

/// A property of `navigator`, which a page and a worker both have under different types.
pub fn navigator(property: &str) -> Result<JsValue, JsValue> {
    let navigator = js_sys::Reflect::get(&js_sys::global(), &"navigator".into())?;
    js_sys::Reflect::get(&navigator, &property.into())
}

fn local_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
