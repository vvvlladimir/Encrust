use egui::{Key, KeyboardShortcut, Modifiers};

use super::{Face, HELP, MENUS, Pick, Row, Shown, WINDOW, bar};
use crate::panels::fixtures::Parts;
use crate::panels::menu_bar::{Does, Entry, Role, menus};
use crate::shortcuts::{Action, keymap};
use crate::state::Doc;
use crate::workspace::Tool;

fn shown(held: bool) -> ([Shown; MENUS], Vec<Pick>) {
    let mut parts = Parts::of(Doc::default(), Tool::default());
    bar(&parts.window(), held)
}

fn faces(rows: &[Row]) -> Vec<&Face> {
    let mut all = Vec::new();
    for row in rows {
        if let Row::Pick(face) = row {
            all.push(face);
            all.extend(face.opens.iter().flat_map(|rows| faces(rows)));
        }
    }
    all
}

fn titles(menu: &Shown) -> Vec<&str> {
    let picks = faces(&menu.rows).into_iter();
    picks.map(|face| face.title.as_str()).collect()
}

/// The names of the items of a menu as they are written, submenus too.
fn written(entries: Vec<Entry>) -> Vec<(String, Role)> {
    let mut all = Vec::new();
    for entry in entries {
        if let Entry::Item(item) = entry {
            all.push((item.label, item.role));
            if let Does::Open { entries, .. } = item.does {
                all.extend(written(entries));
            }
        }
    }
    all
}

#[test]
fn every_item_written_once_stands_in_the_systems_menus() {
    let mut parts = Parts::of(Doc::default(), Tool::default());
    let window = parts.window();
    let (shown, _) = bar(&window, false);
    for (menu, stands) in menus().into_iter().zip(&shown[1..]) {
        let expected: Vec<String> = written((menu.entries)(&window))
            .into_iter()
            .filter(|(_, role)| *role == Role::Plain)
            .map(|(label, _)| label)
            .collect();
        assert_eq!(titles(stands), expected, "the menu {}", menu.title);
    }
}

#[test]
fn items_macos_has_a_place_for_stand_there() {
    let (menus, _) = shown(false);
    let of = |menu: &Shown| {
        titles(menu)
            .into_iter()
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        of(&menus[0]),
        [
            "About Encrust",
            "Settings…",
            "Check for Updates…",
            "Quit Encrust"
        ],
        "the application menu"
    );
    assert_eq!(
        of(&menus[HELP]),
        ["Encrust Help", "Keyboard shortcuts", "Report a problem…"],
        "the Help menu"
    );
    assert!(of(&menus[WINDOW]).is_empty(), "AppKit answers every row");
}

#[test]
fn a_rule_always_parts_two_groups() {
    let (menus, _) = shown(false);
    for menu in &menus {
        let is_rule = |row: Option<&Row>| row == Some(&Row::Rule);
        assert!(!is_rule(menu.rows.first()), "{} starts", menu.title);
        assert!(!is_rule(menu.rows.last()), "{} ends", menu.title);
        assert!(
            !menu
                .rows
                .windows(2)
                .any(|pair| is_rule(pair.first()) && is_rule(pair.last())),
            "{} has two rules together",
            menu.title
        );
    }
}

#[test]
fn a_tag_leads_to_the_work_of_its_item() {
    let (menus, picks) = shown(false);
    for face in menus.iter().flat_map(|menu| faces(&menu.rows)) {
        let pick = &picks[face.tag];
        assert_eq!(pick.enabled, face.enabled, "{}", face.title);
        assert_eq!(
            pick.run.is_some(),
            face.opens.is_none(),
            "{} runs or opens",
            face.title
        );
    }
}

#[test]
fn a_picked_item_does_its_work_in_the_window() {
    let ctx = egui::Context::default();
    let mut parts = Parts::of(Doc::default(), Tool::default());
    let grid = parts.view.options.grid;
    let (menus, picks) = bar(&parts.window(), false);
    let all = menus.iter().flat_map(|menu| faces(&menu.rows));
    let tag = all
        .into_iter()
        .find(|face| face.title == "Plate grid")
        .expect("the View menu has it")
        .tag;
    let run = picks[tag].run.clone().expect("it opens nothing");
    run(&ctx, &mut parts.window());
    assert_eq!(parts.view.options.grid, !grid, "the grid is turned over");
}

#[test]
fn a_sheet_over_the_window_leaves_the_application_items_alone() {
    let (menus, _) = shown(true);
    let on: Vec<&str> = menus
        .iter()
        .flat_map(|menu| faces(&menu.rows))
        .filter(|face| face.enabled && face.opens.is_none())
        .map(|face| face.title.as_str())
        .collect();
    let own = ["About Encrust", "Check for Updates…", "Quit Encrust"];
    assert!(
        own.iter().all(|title| on.contains(title)),
        "the application's own: {on:?}"
    );
    assert!(!on.contains(&"New plate"), "the window's own are off");
    assert!(!on.contains(&"Settings…"), "Settings waits for the sheet");
}

#[test]
fn a_test_print_shows_whether_it_is_fetched() {
    let (menus, _) = shown(false);
    let asides = menus.iter().flat_map(|menu| faces(&menu.rows));
    let asides: Vec<&str> = asides.filter_map(|face| face.aside.as_deref()).collect();
    assert!(!asides.is_empty(), "the test prints say it");
    assert!(
        asides
            .iter()
            .all(|aside| ["Download", "STL"].contains(aside)),
        "Quit's keys are no figure: {asides:?}"
    );
}

#[test]
fn a_row_of_the_systems_yields_its_keys_to_the_window() {
    let minimise = || {
        let (menus, _) = shown(false);
        match &menus[WINDOW].rows[0] {
            Row::System { keys, .. } => *keys,
            other => panic!("Minimise is AppKit's: {other:?}"),
        }
    };
    let command_m = KeyboardShortcut::new(Modifiers::COMMAND, Key::M);
    assert_eq!(minimise(), Some(command_m), "nothing else wants them");
    keymap::change(|keys| keys.assign(Action::SaveProject, 1, command_m));
    assert_eq!(minimise(), None, "an action holds them");
    keymap::change(|keys| keys.reset(Action::SaveProject));
    keymap::record(Some(keymap::Slot {
        action: Action::SaveProject,
        index: 1,
    }));
    assert_eq!(minimise(), None, "the sheet is recording");
    keymap::record(None);
}

#[test]
fn an_item_shows_the_keys_the_user_chose_for_its_action() {
    let save = || {
        let (menus, picks) = shown(false);
        let mut all = menus.iter().flat_map(|menu| faces(&menu.rows));
        all.find(|face| picks[face.tag].action == Some(Action::SaveProject))
            .expect("the File menu has it")
            .keys
    };
    let chosen = KeyboardShortcut::new(Modifiers::COMMAND | Modifiers::ALT, Key::S);
    assert_eq!(
        save(),
        Some(KeyboardShortcut::new(Modifiers::COMMAND, Key::S)),
        "the table's"
    );
    keymap::change(|keys| keys.assign(Action::SaveProject, 0, chosen));
    assert_eq!(save(), Some(chosen), "the user's");
    keymap::change(|keys| keys.reset(Action::SaveProject));
}
