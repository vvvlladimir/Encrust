//! What works the window: a mouse with a keyboard, or fingers on a screen that may have no keys.
//! See `docs/decisions/0513-fingers-reach-the-window-in-a-mouses-steps.md`.

use std::cell::Cell;

/// What the user has at hand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hands {
    /// The screen is worked by fingers in the main.
    pub fingers: bool,
    /// A key of a real keyboard has been pressed, which a desk is taken to have.
    pub keyboard: bool,
}

thread_local! {
    static HANDS: Cell<Hands> = const { Cell::new(Hands { fingers: false, keyboard: true }) };
}

/// Tells the window what works it, before a frame is drawn.
pub fn set_hands(hands: Hands) {
    HANDS.set(hands);
}

/// Whether fingers work the window, so nothing can be hovered or held with a key.
pub fn by_fingers() -> bool {
    HANDS.get().fingers
}

/// Whether a finger is at work: it hides what stands under it, and its drag scrolls.
pub fn on_touch(ctx: &egui::Context) -> bool {
    by_fingers() || ctx.input(egui::InputState::any_touches)
}

/// `touch` where fingers work the window, else `mouse`: two wordings of one thing.
pub fn by_hand(touch: String, mouse: String) -> String {
    if by_fingers() { touch } else { mouse }
}

/// Whether there are keys to press, so naming them helps.
pub fn has_keys() -> bool {
    let hands = HANDS.get();
    hands.keyboard || !hands.fingers
}
