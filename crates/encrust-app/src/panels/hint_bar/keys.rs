//! What the keys and the pointer's moves are called on the hint bar, and what a chip does in
//! their place where fingers work the window.

use egui::Modifiers;

use crate::i18n::tr;
use crate::shortcuts::Action;
use crate::ui::icon;

/// How a hint is followed without a mouse or a keyboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum By {
    /// A tap or a drag, as it is.
    Finger,
    /// A tap or a drag with these held, which a chip does.
    Held(Modifiers),
    /// A key, whose action a chip does.
    Pressed(Action),
}

/// A gesture or a key as the bar shows it, and the name of the chip that stands for it.
#[derive(Clone, Debug)]
pub(super) struct Key {
    pub(super) face: String,
    pub(super) by: By,
    pub(super) name: String,
    /// What a held chip makes of the next tap or drag, a sentence.
    pub(super) said: String,
}

impl Key {
    fn new(face: String, by: By) -> Self {
        let (name, said) = Default::default();
        Self {
            face,
            by,
            name,
            said,
        }
    }

    /// The same, its chip called `name`.
    pub(super) fn named(self, name: String) -> Self {
        Self { name, ..self }
    }

    /// The same, its chip saying `said` while it is held.
    pub(super) fn saying(self, said: String) -> Self {
        Self { said, ..self }
    }
}

/// What the keys and the pointer's moves are called: in words, or as glyphs where the bar
/// is short of room.
pub(super) struct Keys {
    pub(super) alt: (String, Modifiers),
    pub(super) command: (String, Modifiers),
    pub(super) shift: (String, Modifiers),
    pub(super) click: Key,
    pub(super) drag: Key,
    pub(super) enter: Key,
    pub(super) backspace: Key,
    pub(super) escape: Key,
    /// Fingers follow the hints, so what only a key reaches needs a chip.
    pub(super) fingers: bool,
    glyphs: bool,
}

impl Keys {
    pub(super) fn words(ctx: &egui::Context) -> Self {
        let named = |modifiers| (ctx.format_modifiers(modifiers), modifiers);
        Self {
            alt: named(Modifiers::ALT),
            command: named(Modifiers::COMMAND),
            shift: (tr!("hint-shift"), Modifiers::SHIFT),
            click: Key::new(tr!("hint-click"), By::Finger),
            drag: Key::new(tr!("hint-drag"), By::Finger),
            enter: Key::new(tr!("hint-enter"), By::Pressed(Action::CloseLine)),
            backspace: Key::new(tr!("hint-backspace"), By::Pressed(Action::Remove)),
            escape: Key::new(tr!("hint-esc"), By::Pressed(Action::Deselect)),
            fingers: false,
            glyphs: false,
        }
    }

    /// The mouse's glyphs, and the Mac's key symbols; elsewhere the modifiers keep their names.
    pub(super) fn glyphs(ctx: &egui::Context) -> Self {
        let mut keys = Self::words(ctx);
        keys.click.face = icon::KEY_CLICK.to_owned();
        keys.drag.face = icon::KEY_DRAG.to_owned();
        keys.glyphs = true;
        if cfg!(target_os = "macos") {
            for (face, glyph) in [
                (&mut keys.alt.0, icon::KEY_OPTION),
                (&mut keys.command.0, icon::KEY_COMMAND),
                (&mut keys.shift.0, icon::KEY_SHIFT),
                (&mut keys.enter.face, icon::KEY_RETURN),
                (&mut keys.backspace.face, icon::KEY_BACKSPACE),
            ] {
                glyph.clone_into(face);
            }
        }
        keys
    }

    /// What fingers do.
    pub(super) fn touch(ctx: &egui::Context) -> Self {
        let mut keys = Self::words(ctx);
        keys.click.face = tr!("hint-tap");
        keys.fingers = true;
        keys
    }

    /// A click with `modifier` held.
    pub(super) fn click_with(&self, (modifier, held): &(String, Modifiers)) -> Key {
        let face = match self.glyphs {
            true => format!("{modifier} {}", self.click.face),
            false => tr!("hint-modifier-click", key = modifier.clone()),
        };
        Key::new(face, By::Held(*held))
    }

    /// A drag with `modifier` held.
    pub(super) fn drag_with(&self, (modifier, held): &(String, Modifiers)) -> Key {
        let face = match self.glyphs {
            true => format!("{modifier} {}", self.drag.face),
            false => tr!("hint-modifier-drag", key = modifier.clone()),
        };
        Key::new(face, By::Held(*held))
    }

    /// The click that takes away what is under it, its chip saying `said`.
    pub(super) fn remove(&self, said: String) -> Key {
        let key = self.click_with(&self.alt).named(tr!("touch-remove"));
        key.saying(said)
    }

    /// The click that lands where it is, off the snap.
    pub(super) fn freely(&self) -> Key {
        let key = self.click_with(&self.alt).named(tr!("touch-freely"));
        key.saying(tr!("touch-freely-said"))
    }

    /// The drag that goes in steps, its chip saying `said`.
    pub(super) fn steps(&self, said: String) -> Key {
        let key = self.drag_with(&self.shift).named(tr!("touch-steps"));
        key.saying(said)
    }

    /// The key that starts the tool's work again.
    pub(super) fn clear(&self) -> Key {
        self.escape.clone().named(tr!("touch-clear"))
    }
}
