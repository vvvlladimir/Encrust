//! What the menus hold, each item written once: the window draws them in its top bar, and on
//! macOS the same items stand in the system's menu bar; see `docs/decisions/0521`.

mod edit;
mod export;
mod file;
#[cfg(target_os = "macos")]
pub mod help;
mod view;

use std::rc::Rc;

use crate::i18n::tr;
use crate::panels::Window;
use crate::shortcuts::{self, Action};

/// What a press of an item does.
pub type Run = Rc<dyn Fn(&egui::Context, &mut Window)>;

/// One menu, its entries made when it is shown.
pub struct Menu {
    pub title: String,
    pub entries: fn(&Window) -> Vec<Entry>,
}

/// Whether the window draws the menus itself: always, but where macOS shows them.
pub fn is_drawn() -> bool {
    #[cfg(target_os = "macos")]
    return !crate::app_menu::is_up();
    #[cfg(not(target_os = "macos"))]
    true
}

/// The menus of every platform, in the window's language.
pub fn menus() -> [Menu; 3] {
    [
        Menu {
            title: tr!("menu-file"),
            entries: file::entries,
        },
        Menu {
            title: tr!("menu-edit"),
            entries: edit::entries,
        },
        Menu {
            title: tr!("menu-view"),
            entries: view::entries,
        },
    ]
}

pub enum Entry {
    Item(Item),
    /// The name over a group of choices.
    Group(String),
    Rule,
}

impl From<Item> for Entry {
    fn from(item: Item) -> Self {
        Self::Item(item)
    }
}

/// What stands at an item's right end.
pub enum Keys {
    None,
    /// The action the item runs, whose keys are the user's to change.
    Of(Action),
    /// Keys the window does not read itself, or a figure such as when a file was opened.
    Text(String),
}

/// The place macOS has for an item of its own; elsewhere every item stands where it is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Plain,
    Settings,
    Quit,
    Help,
}

pub enum Does {
    Run(Run),
    Open { entries: Vec<Entry>, wide: bool },
}

/// One item: the only place its name, keys, state and work are written.
pub struct Item {
    pub glyph: Option<&'static str>,
    pub label: String,
    pub keys: Keys,
    pub hint: Option<String>,
    /// Why the item cannot run, while it is off.
    pub why: Option<String>,
    pub enabled: bool,
    pub ticked: bool,
    #[cfg_attr(
        not(target_os = "macos"),
        expect(dead_code, reason = "only macOS has the places")
    )]
    pub role: Role,
    pub does: Does,
}

impl Item {
    /// The text at the item's right end, or nothing.
    pub fn beside(&self) -> String {
        match &self.keys {
            Keys::None => String::new(),
            Keys::Of(action) => shortcuts::text(*action),
            Keys::Text(text) => text.clone(),
        }
    }

    pub fn new(
        glyph: Option<&'static str>,
        label: String,
        run: impl Fn(&egui::Context, &mut Window) + 'static,
    ) -> Self {
        Self::with(glyph, label, Does::Run(Rc::new(run)))
    }

    /// An item that does what a shortcut does, its keys beside it.
    pub fn action(glyph: Option<&'static str>, label: String, action: Action) -> Self {
        Self {
            keys: Keys::Of(action),
            ..Self::new(glyph, label, move |_, window| {
                shortcuts::act(window, action);
            })
        }
    }

    pub fn submenu(glyph: Option<&'static str>, label: String, entries: Vec<Entry>) -> Self {
        let wide = false;
        Self::with(glyph, label, Does::Open { entries, wide })
    }

    fn with(glyph: Option<&'static str>, label: String, does: Does) -> Self {
        Self {
            glyph,
            label,
            keys: Keys::None,
            hint: None,
            why: None,
            enabled: true,
            ticked: false,
            role: Role::Plain,
            does,
        }
    }

    /// Widens the item's submenu, for names of files.
    pub fn wide(mut self) -> Self {
        if let Does::Open { wide, .. } = &mut self.does {
            *wide = true;
        }
        self
    }

    pub fn text(self, text: String) -> Self {
        Self {
            keys: Keys::Text(text),
            ..self
        }
    }

    pub fn hint(self, hint: String) -> Self {
        Self {
            hint: Some(hint),
            ..self
        }
    }

    pub fn enabled(self, enabled: bool) -> Self {
        Self { enabled, ..self }
    }

    /// Off unless `why` is `None`, and saying why when it is not.
    pub fn unless(self, why: Option<String>) -> Self {
        Self {
            enabled: why.is_none(),
            why,
            ..self
        }
    }

    pub fn ticked(self, ticked: bool) -> Self {
        Self { ticked, ..self }
    }

    pub fn role(self, role: Role) -> Self {
        Self { role, ..self }
    }
}
