//! Keeps the window's chords from the browser, which acts only on the keys eframe names,
//! and every chord while the key sheet records one.

use wasm_bindgen::JsCast as _;
use wasm_bindgen::prelude::*;

use crate::shortcuts::{kept_from_browser, keymap, typed_by_option};

/// Listens on the whole page from the capture phase, so a chord pressed while a field has the
/// focus is kept as well; the window still sees every key.
pub fn keep_from_browser() -> Result<(), JsValue> {
    let window = web_sys::window().ok_or_else(|| JsValue::from_str("no window"))?;
    let user_agent = window.navigator().user_agent().unwrap_or_default();
    let os = egui::os::OperatingSystem::from_user_agent(&user_agent);
    let keydown =
        Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(move |event: web_sys::KeyboardEvent| {
            // A chord recording must not also bookmark the page on Cmd D or save it on Cmd S.
            let recording = keymap::recording().is_some();
            if recording
                || pressed(&event).is_some_and(|(key, modifiers)| {
                    !typed_by_option(&event.key(), modifiers, os)
                        && kept_from_browser(key, modifiers)
                })
            {
                event.prevent_default();
            }
        });
    window.add_event_listener_with_callback_and_bool(
        "keydown",
        keydown.into_js_value().unchecked_ref(),
        true,
    )
}

/// The key and modifiers as eframe reads them, the physical key standing in on a non-Latin
/// layout.
fn pressed(event: &web_sys::KeyboardEvent) -> Option<(egui::Key, egui::Modifiers)> {
    let key = egui::Key::from_name(&event.key()).or_else(|| egui::Key::from_name(&event.code()))?;
    let modifiers = egui::Modifiers {
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        shift: event.shift_key(),
        mac_cmd: event.meta_key(),
        command: event.ctrl_key() || event.meta_key(),
    };
    Some((key, modifiers))
}
