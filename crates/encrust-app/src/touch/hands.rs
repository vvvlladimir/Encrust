//! Learns whether there is a keyboard beside the fingers, and holds down for them the keys the
//! hint bar's chips stand for. See `docs/decisions/0513-fingers-reach-the-window-in-a-mouses-steps.md`.

use egui::{Event, Modifiers};

use crate::ui::{Hands, by_fingers, has_keys, set_hands};

/// Takes a key pressed in `events` for a keyboard's. The one a screen shows types into a box
/// alone, so while one is `typed` in only a chord tells them apart.
pub fn learn(events: &[Event], typed: bool) {
    if has_keys() {
        return;
    }
    let pressed = events.iter().any(|event| match event {
        Event::Key {
            pressed: true,
            modifiers,
            ..
        } => !typed || modifiers.alt || modifiers.ctrl || modifiers.command,
        _ => false,
    });
    if pressed {
        set_hands(Hands {
            fingers: by_fingers(),
            keyboard: true,
        });
    }
}

/// Holds `held` down for the frame `events` belong to, letting go of what the frame `before`
/// held. Answers what is held now.
pub fn hold(events: &mut Vec<Event>, held: Modifiers, before: Modifiers) -> Modifiers {
    if held.any() || before.any() {
        events.push(Event::ModifiersChanged(held));
    }
    held
}

#[cfg(test)]
mod tests {
    use super::*;

    const NO_KEYS: Hands = Hands {
        fingers: true,
        keyboard: false,
    };

    fn key(modifiers: Modifiers) -> Event {
        Event::Key {
            key: egui::Key::A,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        }
    }

    #[test]
    fn a_key_outside_a_text_box_is_a_keyboards() {
        set_hands(NO_KEYS);
        assert!(!has_keys());
        learn(&[key(Modifiers::NONE)], false);
        assert!(has_keys() && by_fingers());
    }

    #[test]
    fn typing_on_the_screen_is_no_keyboard_and_a_chord_is() {
        set_hands(NO_KEYS);
        learn(&[key(Modifiers::NONE), key(Modifiers::SHIFT)], true);
        assert!(!has_keys());
        learn(&[key(Modifiers::COMMAND)], true);
        assert!(has_keys());
    }

    #[test]
    fn a_held_key_is_let_go_of_once() {
        let (mut events, none) = (Vec::new(), Modifiers::NONE);
        let held = hold(&mut events, Modifiers::ALT, none);
        assert_eq!(events, [Event::ModifiersChanged(Modifiers::ALT)]);
        events.clear();
        let held = hold(&mut events, none, held);
        assert_eq!(events, [Event::ModifiersChanged(none)]);
        events.clear();
        hold(&mut events, none, held);
        assert_eq!(events, []);
    }
}
