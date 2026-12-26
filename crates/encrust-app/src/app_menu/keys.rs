//! A shortcut as a menu item takes it, and the key press a menu is being asked about.

use egui::{Key, KeyboardShortcut};
use objc2::MainThreadMarker;
use objc2::rc::Retained;
use objc2_app_kit::{NSApplication, NSEvent, NSEventModifierFlags, NSEventType};

/// The character and the modifiers AppKit knows the chord by, or `None` for a key it has no
/// character for.
pub fn equivalent(chord: &KeyboardShortcut) -> Option<(String, NSEventModifierFlags)> {
    let held = chord.modifiers;
    let mut flags = NSEventModifierFlags::empty();
    for (is_held, flag) in [
        (held.command || held.mac_cmd, NSEventModifierFlags::Command),
        (held.ctrl, NSEventModifierFlags::Control),
        (held.alt, NSEventModifierFlags::Option),
        (held.shift, NSEventModifierFlags::Shift),
    ] {
        flags.set(flag, is_held);
    }
    character(chord.logical_key).map(|key| (key.to_string(), flags))
}

/// The function keys are characters of AppKit's own, from `NSUpArrowFunctionKey` on.
fn character(key: Key) -> Option<char> {
    let function = match key {
        Key::ArrowUp => 0xF700,
        Key::ArrowDown => 0xF701,
        Key::ArrowLeft => 0xF702,
        Key::ArrowRight => 0xF703,
        Key::Insert => 0xF727,
        Key::Delete => 0xF728,
        Key::Home => 0xF729,
        Key::End => 0xF72B,
        Key::PageUp => 0xF72C,
        Key::PageDown => 0xF72D,
        Key::Enter => 0x0D,
        Key::Tab => 0x09,
        Key::Space => 0x20,
        Key::Escape => 0x1B,
        Key::Backspace => 0x08,
        // egui names it by the typographic minus.
        Key::Minus => 0x2D,
        Key::Quote => 0x27,
        other => return printed(other),
    };
    char::from_u32(function)
}

fn printed(key: Key) -> Option<char> {
    let name = key.symbol_or_name();
    if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<u32>().ok()) {
        return char::from_u32(0xF703 + number);
    }
    let mut letters = name.chars();
    let only = letters.next()?;
    letters.next().is_none().then(|| only.to_ascii_lowercase())
}

/// The key press AppKit is looking for in the menus now, if it is. Return and Space alone
/// are not one: they pick the item in hand of an open menu.
pub fn pressed(mtm: MainThreadMarker) -> Option<Retained<NSEvent>> {
    let event = NSApplication::sharedApplication(mtm).currentEvent()?;
    if event.r#type() != NSEventType::KeyDown {
        return None;
    }
    let bare = !event
        .modifierFlags()
        .contains(NSEventModifierFlags::Command);
    let typed = event.charactersIgnoringModifiers()?.to_string();
    let picks = bare && matches!(typed.as_str(), "\r" | "\u{3}" | " ");
    (!picks).then_some(event)
}

/// Whether the press was in a window other than the application's, such as About, or in none
/// while that one is in the Dock, and is not for the menus either.
pub fn is_astray(mtm: MainThreadMarker, event: &NSEvent) -> bool {
    let main = NSApplication::sharedApplication(mtm).mainWindow();
    let in_main = main.is_some() && event.window(mtm) == main;
    !in_main && !is_for_menus(event.modifierFlags())
}

/// Whether a press reaches the menus from any window: a key without Command is for the
/// window it is pressed in, never for the model behind it.
fn is_for_menus(held: NSEventModifierFlags) -> bool {
    held.contains(NSEventModifierFlags::Command)
}

#[cfg(test)]
mod tests {
    use egui::{Key, KeyboardShortcut, Modifiers};
    use objc2_app_kit::NSEventModifierFlags as Flags;

    use super::{equivalent, is_for_menus};

    #[test]
    fn a_chord_is_its_small_letter_and_its_modifiers() {
        let save_as = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::SHIFT, Key::S);
        assert_eq!(
            equivalent(&save_as),
            Some(("s".to_owned(), Flags::Command | Flags::Shift)),
            "Cmd Shift S"
        );
    }

    #[test]
    fn only_a_chord_with_command_reaches_the_menus_from_another_window() {
        assert!(!is_for_menus(Flags::empty()), "Backspace over About");
        assert!(!is_for_menus(Flags::Option | Flags::Shift), "no Command");
        assert!(is_for_menus(Flags::Command | Flags::Shift), "Cmd Shift S");
    }

    #[test]
    fn a_key_without_a_letter_is_appkits_character() {
        for (key, character) in [
            (Key::Enter, "\r"),
            (Key::Num0, "0"),
            (Key::Minus, "-"),
            (Key::Comma, ","),
            (Key::F1, "\u{F704}"),
            (Key::F12, "\u{F70F}"),
            (Key::Delete, "\u{F728}"),
        ] {
            assert_eq!(
                equivalent(&KeyboardShortcut::new(Modifiers::NONE, key)),
                Some((character.to_owned(), Flags::empty())),
                "{key:?}"
            );
        }
        let copy = KeyboardShortcut::new(Modifiers::NONE, Key::Copy);
        assert_eq!(equivalent(&copy), None, "a key no keyboard types");
    }
}
