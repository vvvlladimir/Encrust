//! Every key the window answers, in one table, and the keys the user put in its place.
//!
//! The handler, the rail's tooltips, the menus and the sheet all read the table through
//! [`chords`], so a shortcut cannot exist unlisted; see `docs/decisions/0106` and `0386`.

mod act;
mod faces;
pub mod keymap;
mod layout;
mod table;

use egui::{Key, KeyboardShortcut, Modifiers};

pub use act::{act, pick};
pub use faces::{chord_keys, chord_text, modifier_keys};
pub use table::{Action, BINDINGS, GESTURES, Group};

/// The actions whose keys were pressed, taken out of the raw input before egui reads it; who
/// owns a key while a control is focused or recording: `docs/decisions/0229`, `0386`.
pub fn take(ctx: &egui::Context, raw_input: &mut egui::RawInput) -> Vec<Action> {
    if keymap::catch(raw_input) {
        return Vec::new();
    }
    // A text box keeps every key but the interface's size, which no text box answers.
    let typing = ctx.text_edit_focused();
    let focused = ctx.memory(|memory| memory.focused().is_some());
    let mut fired = Vec::new();
    raw_input.events.retain(|event| {
        let egui::Event::Key {
            key,
            physical_key,
            pressed: true,
            modifiers,
            ..
        } = event
        else {
            return true;
        };
        if focused && drives_the_focus(*key, *modifiers) {
            return true;
        }
        // An open menu or an armed `confirm_button` takes Esc before the window it stands in.
        let over_the_window = || egui::Popup::is_any_open(ctx) || crate::ui::any_armed(ctx);
        if *key == egui::Key::Escape && !modifiers.any() && over_the_window() {
            return true;
        }
        let (key, alone) = layout::names(*key, *physical_key, *modifiers);
        match action_of(key, alone, *modifiers) {
            Some(action) if keys_are_the_systems(action, *modifiers) => true,
            Some(action) if !typing || matches!(action, Action::Scale(_)) => {
                fired.push(action);
                false
            }
            _ => true,
        }
    });
    if fired.iter().any(|action| opens_a_modal(*action)) {
        egui::Popup::close_all(ctx);
    }
    fired
}

/// Whether the action opens a modal over an open menu, which would take the modal's first Esc.
fn opens_a_modal(action: Action) -> bool {
    matches!(action, Action::Settings | Action::Sheet | Action::Find)
}

/// Whether System Settings gave the action's menu item other keys, which then replace these.
/// A key without Command never was the menu's.
#[cfg(target_os = "macos")]
fn keys_are_the_systems(action: Action, modifiers: Modifiers) -> bool {
    modifiers.command && crate::app_menu::is_rekeyed(action)
}

#[cfg(not(target_os = "macos"))]
fn keys_are_the_systems(_action: Action, _modifiers: Modifiers) -> bool {
    false
}

/// Whether egui answers this key on the control in focus: Enter and Space press it, Esc
/// lets go of it, and the bare arrows move the focus or the value under it.
fn drives_the_focus(key: Key, modifiers: Modifiers) -> bool {
    !modifiers.any()
        && matches!(
            key,
            Key::Enter
                | Key::Space
                | Key::Escape
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::ArrowLeft
                | Key::ArrowRight
        )
}

/// What this chord asks for, or `None` when unbound. An extra Shift or Alt still matches, as a
/// layout may need one to reach the key ('?'), so the busiest match wins: Cmd Shift S is Save as.
fn action_of(key: Key, alone: Key, modifiers: Modifiers) -> Option<Action> {
    bound(key, alone, modifiers).map(|(action, _)| action)
}

/// The action this chord fires and the chord it is bound to. One bound with Alt goes by
/// `alone` too, the key as it types without it, after one bound to `key` itself.
fn bound(key: Key, alone: Key, modifiers: Modifiers) -> Option<(Action, KeyboardShortcut)> {
    keymap::read(|keymap| {
        BINDINGS
            .iter()
            .flat_map(|binding| {
                let chords = keymap.chords(binding.action).into_iter();
                chords.map(|chord| (binding.action, chord))
            })
            .filter(|(_, chord)| {
                let named =
                    chord.logical_key == key || chord.modifiers.alt && chord.logical_key == alone;
                named && modifiers.matches_logically(chord.modifiers)
            })
            .max_by_key(|(_, chord)| (held(chord), chord.logical_key == key))
    })
}

/// Whether a browser must not act on this chord as well: Safari reopens a closed tab on
/// Cmd Z, F1 and Alt H open help. A plain key stays the browser's, so typing still works.
#[cfg(any(target_arch = "wasm32", test))]
pub fn kept_from_browser(key: Key, modifiers: Modifiers) -> bool {
    let typed = !modifiers.command
        && !matches!(
            key,
            Key::F1
                | Key::F2
                | Key::F3
                | Key::F4
                | Key::F5
                | Key::F6
                | Key::F7
                | Key::F8
                | Key::F9
                | Key::F10
                | Key::F11
                | Key::F12
        );
    bound(key, key, modifiers).is_some_and(|(_, chord)| !typed || chord.modifiers.alt)
}

/// Whether Option made another character of the key, which a field has still to get. Only Apple's
/// does: elsewhere a Cyrillic H is no key egui knows either, and Alt H opens Help all the same.
#[cfg(any(target_arch = "wasm32", test))]
pub fn typed_by_option(typed: &str, modifiers: Modifiers, os: egui::os::OperatingSystem) -> bool {
    use egui::os::OperatingSystem::{IOS, Mac};
    matches!(os, Mac | IOS)
        && modifiers.alt
        && !modifiers.command
        && (Key::from_name(typed).is_none() || is_a_sign(typed))
}

/// Whether `typed` is one character, and neither a letter nor a digit: '{' is a key to egui too.
#[cfg(any(target_arch = "wasm32", test))]
fn is_a_sign(typed: &str) -> bool {
    let mut characters = typed.chars();
    let first = characters.next();
    characters.next().is_none() && first.is_some_and(|it| !it.is_alphanumeric())
}

/// How many modifiers a chord carries, which is what makes one busier than another.
fn held(chord: &KeyboardShortcut) -> u32 {
    let modifiers = chord.modifiers;
    u32::from(modifiers.alt)
        + u32::from(modifiers.shift)
        + u32::from(modifiers.ctrl || modifiers.command || modifiers.mac_cmd)
}

/// Every chord that fires an action, the user's where they chose any, in the order the
/// sheet shows them.
pub fn chords(action: Action) -> Vec<KeyboardShortcut> {
    keymap::read(|keymap| keymap.chords(action))
}

/// What the keys of an action read as, or nothing if it has none or there are none to press.
pub fn text(action: Action) -> String {
    if !crate::ui::has_keys() {
        return String::new();
    }
    chords(action).first().map(chord_text).unwrap_or_default()
}

/// A label with its keys beside it: what a tooltip says.
pub fn tooltip(action: Action) -> String {
    let keys = text(action);
    if keys.is_empty() {
        return action.label();
    }
    format!("{}  {keys}", action.label())
}

#[cfg(test)]
mod tests;
