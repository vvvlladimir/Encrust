//! The system's menus as rows: the entries of `panels::menu_bar`, each in the place macOS has
//! for it, with the rows only macOS has around them. No AppKit object is made here.

use egui::{Key, KeyboardShortcut, Modifiers};
use objc2::runtime::Sel;
use objc2::sel;

use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::menu_bar::{Does, Entry, Item, Keys, Role, Run, help, menus};
use crate::settings::Section;
use crate::shortcuts::{self, Action, keymap};

/// The menus of the bar, in its order.
pub const MENUS: usize = 6;
/// Where the menus AppKit fills or searches stand among them.
pub const WINDOW: usize = 4;
pub const HELP: usize = 5;

/// One menu as it stands in the bar, compared with the last to see whether it changed.
#[derive(Debug, PartialEq)]
pub struct Shown {
    pub title: String,
    pub rows: Vec<Row>,
}

#[derive(Debug, PartialEq)]
pub enum Row {
    Pick(Face),
    /// A row AppKit answers itself, by the message it sends down the responder chain.
    System {
        title: String,
        action: Sel,
        keys: Option<KeyboardShortcut>,
    },
    Services(String),
    Group(String),
    Rule,
}

/// What an item looks like; what it does is the [`Pick`] at `tag`.
#[derive(Debug, PartialEq)]
pub struct Face {
    pub title: String,
    pub keys: Option<KeyboardShortcut>,
    /// A figure at its right end, such as when a file was opened.
    pub aside: Option<String>,
    pub hint: Option<String>,
    pub ticked: bool,
    pub enabled: bool,
    pub tag: usize,
    /// The rows of its submenu, for an item that opens one.
    pub opens: Option<Vec<Row>>,
}

pub struct Pick {
    pub enabled: bool,
    pub action: Option<Action>,
    pub run: Option<Run>,
}

/// The whole bar as the window stands now. `held` while a sheet over the window has the
/// pointer, which leaves only what the application answers.
pub fn bar(window: &Window, held: bool) -> ([Shown; MENUS], Vec<Pick>) {
    let mut settings = Vec::new();
    let mut quit = Vec::new();
    let mut marked = Vec::new();
    let mut shared = menus().map(|menu| {
        let mut entries = (menu.entries)(window);
        settings.extend(taken(&mut entries, Role::Settings));
        quit.extend(taken(&mut entries, Role::Quit));
        marked.extend(taken(&mut entries, Role::Help));
        (menu.title, tidied(entries))
    });
    let mut help = help::entries(marked);
    if held {
        let own = shared.iter_mut().map(|(_, entries)| entries);
        own.chain([&mut help, &mut settings]).for_each(turn_off);
    }

    let mut picks = Vec::new();
    let [file, edit, view] = shared.map(|(title, entries)| Shown {
        title,
        rows: rows(entries, &mut picks),
    });
    let encrust = Shown {
        // macOS titles the first menu with the app's name whatever the item says.
        title: "Encrust".to_owned(),
        rows: application(settings, quit, &mut picks),
    };
    let window_menu = Shown {
        title: tr!("app-menu-window"),
        rows: window_rows(),
    };
    let help = Shown {
        title: tr!("app-menu-help"),
        rows: rows(help, &mut picks),
    };
    let view = with_full_screen(view);
    ([encrust, file, edit, view, window_menu, help], picks)
}

/// The items macOS has a place of its own for, out of the menu they are written in.
fn taken(entries: &mut Vec<Entry>, role: Role) -> Vec<Entry> {
    entries
        .extract_if(
            ..,
            |entry| matches!(entry, Entry::Item(item) if item.role == role),
        )
        .collect()
}

/// The entries without the rules an item taken out left with nothing to part.
fn tidied(entries: Vec<Entry>) -> Vec<Entry> {
    let mut kept: Vec<Entry> = Vec::with_capacity(entries.len());
    for entry in entries {
        let parts = !matches!(kept.last(), None | Some(Entry::Rule));
        if parts || !matches!(entry, Entry::Rule) {
            kept.push(entry);
        }
    }
    kept.pop_if(|last| matches!(last, Entry::Rule));
    kept
}

fn turn_off(entries: &mut Vec<Entry>) {
    for entry in entries {
        if let Entry::Item(item) = entry {
            item.enabled = false;
        }
    }
}

fn rows(entries: Vec<Entry>, picks: &mut Vec<Pick>) -> Vec<Row> {
    let row = |entry| match entry {
        Entry::Item(item) => Row::Pick(face(item, picks)),
        Entry::Group(name) => Row::Group(name),
        Entry::Rule => Row::Rule,
    };
    entries.into_iter().map(row).collect()
}

fn face(item: Item, picks: &mut Vec<Pick>) -> Face {
    let quits = item.role == Role::Quit;
    let (action, aside) = match item.keys {
        Keys::Of(action) => (Some(action), None),
        Keys::Text(text) if !quits => (None, Some(text)),
        Keys::None | Keys::Text(_) => (None, None),
    };
    let command_q = KeyboardShortcut::new(Modifiers::COMMAND, Key::Q);
    let own = action.and_then(|action| shortcuts::chords(action).first().copied());
    let tag = picks.len();
    let (run, entries) = match item.does {
        Does::Run(run) => (Some(run), None),
        Does::Open { entries, .. } => (None, Some(entries)),
    };
    picks.push(Pick {
        enabled: item.enabled,
        action,
        run,
    });
    Face {
        title: item.label,
        keys: own.or(quits.then_some(command_q)),
        aside,
        hint: item.why.or(item.hint),
        ticked: item.ticked,
        enabled: item.enabled,
        tag,
        opens: entries.map(|entries| rows(entries, picks)),
    }
}

/// The menu under the app's name, in the order Apple's guidelines give and in the words
/// macOS has for its rows.
fn application(settings: Vec<Entry>, quit: Vec<Entry>, picks: &mut Vec<Pick>) -> Vec<Row> {
    let about = Item::new(None, tr!("app-menu-about"), |_, _| super::show_about());
    let updates = Item::new(None, tr!("app-menu-check-for-updates"), |_, window| {
        let machine = &mut *window.machine;
        if !machine.settings.open {
            crate::panels::toggle_settings(machine);
        }
        machine.settings.turn_to(Section::Updates);
        machine.updates.check_now();
    });
    let mut all = rows(vec![about.into(), Entry::Rule], picks);
    all.extend(rows(named(settings, &tr!("app-menu-settings")), picks));
    all.extend(rows(vec![updates.into(), Entry::Rule], picks));
    let hide = KeyboardShortcut::new(Modifiers::COMMAND, Key::H);
    let hide_others = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::ALT, Key::H);
    all.extend([
        Row::Services(tr!("app-menu-services")),
        Row::Rule,
        system(tr!("app-menu-hide"), sel!(hide:), Some(hide)),
        system(
            tr!("app-menu-hide-others"),
            sel!(hideOtherApplications:),
            Some(hide_others),
        ),
        system(tr!("app-menu-show-all"), sel!(unhideAllApplications:), None),
        Row::Rule,
    ]);
    all.extend(rows(named(quit, &tr!("app-menu-quit")), picks));
    all
}

fn named(mut entries: Vec<Entry>, label: &str) -> Vec<Entry> {
    for entry in &mut entries {
        if let Entry::Item(item) = entry {
            label.clone_into(&mut item.label);
        }
    }
    entries
}

/// The row goes without its keys while the window wants them for an action of its own.
fn system(title: String, action: Sel, keys: Option<KeyboardShortcut>) -> Row {
    Row::System {
        title,
        action,
        keys: keys.filter(|chord| !keymap::is_wanted(*chord)),
    }
}

/// AppKit renames the row while the window fills the screen.
fn with_full_screen(mut view: Shown) -> Shown {
    let keys = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::CTRL, Key::F);
    let title = tr!("app-menu-full-screen");
    view.rows.push(Row::Rule);
    view.rows
        .push(system(title, sel!(toggleFullScreen:), Some(keys)));
    view
}

/// The rows AppKit does not add to a Window menu itself.
fn window_rows() -> Vec<Row> {
    let minimise = KeyboardShortcut::new(Modifiers::COMMAND, Key::M);
    vec![
        system(
            tr!("app-menu-minimise"),
            sel!(performMiniaturize:),
            Some(minimise),
        ),
        system(tr!("app-menu-zoom"), sel!(performZoom:), None),
        Row::Rule,
        system(
            tr!("app-menu-bring-all-to-front"),
            sel!(arrangeInFront:),
            None,
        ),
    ]
}

#[cfg(test)]
mod tests;
