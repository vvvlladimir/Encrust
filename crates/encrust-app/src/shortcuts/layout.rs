//! The key a chord with Alt names. On a Mac Option changes the character a key types, and an
//! event names the key of that character or, where egui has none, of the key's place.

use egui::{Key, Modifiers};
#[cfg(target_os = "macos")]
use objc2::{ClassType as _, MainThreadMarker, msg_send, rc::Retained, runtime::AnyObject};
#[cfg(target_os = "macos")]
use objc2_app_kit::{NSEvent, NSEventModifierFlags, NSEventType};
#[cfg(target_os = "macos")]
use objc2_foundation::{NSPoint, NSString};

/// The characters of a US keyboard in the order of the Mac's virtual key codes, from 0.
#[cfg(target_os = "macos")]
const BY_KEY_CODE: &str = "asdfhgzxcv§bqweryt123465=97-80]ou[ip\rlj'k;\\,/nm.\t `";

/// The key pressed as its event names it, and as it types with Alt put aside.
#[cfg(target_os = "macos")]
pub(super) fn names(key: Key, physical: Option<Key>, modifiers: Modifiers) -> (Key, Key) {
    let Some(physical) = physical.filter(|_| modifiers.alt) else {
        return (key, key);
    };
    typed_alone(physical).map_or((key, key), |typed| read(key, physical, &typed))
}

/// The key pressed as its event names it: off the Mac Alt changes no character, and a browser
/// does not say what the key types alone.
#[cfg(not(target_os = "macos"))]
pub(super) fn names(key: Key, _: Option<Key>, _: Modifiers) -> (Key, Key) {
    (key, key)
}

/// Both names of a key that types `typed` alone, or by its place where egui has no key for
/// that, as in Cyrillic. Only a letter has a second: the number pad shares the row's places.
#[cfg(target_os = "macos")]
fn read(key: Key, physical: Key, typed: &str) -> (Key, Key) {
    let alone = Key::from_name(typed).unwrap_or(physical);
    if !(Key::A..=Key::Z).contains(&alone) {
        return (key, key);
    }
    // An event falls back to the place's key, which another letter may stand on.
    let key = if key == physical { alone } else { key };
    (key, alone)
}

/// What the key standing at `physical` types alone on the layout in use.
#[cfg(target_os = "macos")]
fn typed_alone(physical: Key) -> Option<String> {
    // The layout may be read on the main thread alone.
    MainThreadMarker::new()?;
    let none = NSString::new();
    // SAFETY: each argument is of the type AppKit declares, and it takes no context but nil.
    let event: Option<Retained<NSEvent>> = unsafe {
        msg_send![
            NSEvent::class(),
            keyEventWithType: NSEventType::KeyDown,
            location: NSPoint::ZERO,
            modifierFlags: NSEventModifierFlags::empty(),
            timestamp: 0.0_f64,
            windowNumber: 0_isize,
            context: None::<&AnyObject>,
            characters: &*none,
            charactersIgnoringModifiers: &*none,
            isARepeat: false,
            keyCode: key_code(physical)?,
        ]
    };
    let typed = event?.charactersByApplyingModifiers(NSEventModifierFlags::empty())?;
    Some(typed.to_string())
}

#[cfg(target_os = "macos")]
fn key_code(physical: Key) -> Option<u16> {
    let stands = |typed: char| Key::from_name(typed.encode_utf8(&mut [0; 4])) == Some(physical);
    let code = BY_KEY_CODE.chars().position(stands)?;
    u16::try_from(code).ok()
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn a_letter_is_named_by_what_it_types_without_option() {
        let bracket = Key::CloseCurlyBracket;
        assert_eq!(read(bracket, Key::H, "р"), (bracket, Key::H), "Ukrainian");
        assert_eq!(read(Key::J, Key::J, "h"), (Key::H, Key::H), "Dvorak's H");
        assert_eq!(read(Key::H, Key::H, "d"), (Key::D, Key::D), "Dvorak's D");
    }

    /// The number pad's 1 reports the place of the row's, which types a + in Czech.
    #[test]
    fn a_digit_or_a_sign_keeps_the_name_of_its_event() {
        assert_eq!(read(Key::Num1, Key::Num1, "+"), (Key::Num1, Key::Num1));
        let bracket = Key::OpenBracket;
        assert_eq!(read(bracket, Key::Num5, "5"), (bracket, bracket));
    }

    /// The codes are `kVK_ANSI_H` and the like of Carbon's `Events.h`.
    #[test]
    fn a_key_has_the_code_the_mac_gives_its_place() {
        let codes = [
            (Key::A, 0),
            (Key::H, 4),
            (Key::B, 11),
            (Key::Num0, 29),
            (Key::J, 38),
            (Key::Backslash, 42),
            (Key::Period, 47),
            (Key::Backtick, 50),
        ];
        for (key, code) in codes {
            assert_eq!(key_code(key), Some(code), "{key:?}");
        }
        assert_eq!(key_code(Key::F1), None, "no character, so none to read");
    }
}
