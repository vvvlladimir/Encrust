use super::table::{Binding, cmd, cmd_shift, plain, shift};
use super::*;
use crate::workspace::Tool;

fn every_chord() -> Vec<(&'static Binding, &'static KeyboardShortcut)> {
    BINDINGS
        .iter()
        .flat_map(|binding| binding.keys.iter().map(move |chord| (binding, chord)))
        .collect()
}

#[test]
fn no_two_bindings_share_a_chord() {
    let chords = every_chord();
    for (index, (binding, chord)) in chords.iter().enumerate() {
        for (other, twin) in &chords[index + 1..] {
            assert_ne!(
                (chord.modifiers, chord.logical_key),
                (twin.modifiers, twin.logical_key),
                "{} and {} answer the same keys",
                binding.action.label(),
                other.action.label()
            );
        }
    }
}

/// Ten digits key the first ten tools of the rail, in its order; see
/// `docs/decisions/0218`.
#[test]
fn the_rail_order_is_the_digit_order() {
    let digits = [
        Key::Num1,
        Key::Num2,
        Key::Num3,
        Key::Num4,
        Key::Num5,
        Key::Num6,
        Key::Num7,
        Key::Num8,
        Key::Num9,
        Key::Num0,
    ];
    let rail: Vec<Tool> = Tool::on_rail().collect();
    for (tool, digit) in rail.iter().zip(digits) {
        let chord = chords(Action::Pick(*tool))
            .first()
            .copied()
            .expect("each of the first ten tools is in the table");
        assert_eq!(
            chord.logical_key,
            digit,
            "{} is not on the digit of its place on the rail",
            tool.label()
        );
    }
    for tool in rail.iter().skip(digits.len()) {
        assert!(chords(Action::Pick(*tool)).is_empty());
    }
}

/// egui spells its key names out. A sheet that says "Questionmark" does not tell the
/// user which key to press.
#[test]
fn a_chord_reads_as_the_keycap_does() {
    for (_, chord) in every_chord() {
        let text = chord_text(chord);
        assert!(
            !text.contains("Questionmark") && !text.contains("Backslash"),
            "{text} is a name, not a keycap"
        );
    }
    assert_eq!(chord_text(&plain(Key::Questionmark)), "?");
    assert_eq!(chord_text(&plain(Key::Backslash)), "\\");
}

#[test]
fn the_sheet_shows_every_way_to_press_an_action() {
    assert_eq!(
        chords(Action::Remove).len(),
        2,
        "both delete keys are listed"
    );
    assert_eq!(chords(Action::Sheet).len(), 3);
}

fn key_event(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

/// Feeds one key press through the hook, which is what the window does with it.
fn press(key: Key, modifiers: Modifiers) -> Vec<Action> {
    let mut input = egui::RawInput {
        events: vec![key_event(key, modifiers)],
        ..Default::default()
    };
    take(&egui::Context::default(), &mut input)
}

#[test]
fn the_question_mark_asks_for_the_sheet() {
    assert_eq!(
        press(Key::Questionmark, Modifiers::SHIFT),
        vec![Action::Sheet]
    );
    assert_eq!(press(Key::Slash, Modifiers::SHIFT), vec![Action::Sheet]);
    assert_eq!(press(Key::F1, Modifiers::NONE), vec![Action::Sheet]);
}

#[test]
fn m_turns_the_view_and_shift_m_turns_it_back() {
    assert_eq!(press(Key::M, Modifiers::NONE), vec![Action::View(1)]);
    assert_eq!(press(Key::M, Modifiers::SHIFT), vec![Action::View(-1)]);
}

/// Tab walks egui's ring of controls, so the table must never bind it.
#[test]
fn tab_is_left_to_the_ring_of_controls() {
    let mut input = egui::RawInput {
        events: vec![
            key_event(Key::Tab, Modifiers::NONE),
            key_event(Key::Tab, Modifiers::SHIFT),
        ],
        ..Default::default()
    };
    assert!(take(&egui::Context::default(), &mut input).is_empty());
    assert_eq!(input.events.len(), 2);
}

/// A control in focus is pressed with Space and let go with Esc; the rest of the table
/// still answers, so the focus never leaves the window deaf.
#[test]
fn a_control_in_focus_keeps_the_keys_that_drive_it() {
    let ctx = egui::Context::default();
    ctx.memory_mut(|memory| memory.request_focus(egui::Id::new("a button")));
    let mut input = egui::RawInput {
        events: vec![
            key_event(Key::Space, Modifiers::NONE),
            key_event(Key::Escape, Modifiers::NONE),
            key_event(Key::ArrowUp, Modifiers::NONE),
            key_event(Key::ArrowUp, Modifiers::SHIFT),
            key_event(Key::M, Modifiers::NONE),
        ],
        ..Default::default()
    };
    let fired = take(&ctx, &mut input);
    assert_eq!(fired, vec![Action::Step(10), Action::View(1)]);
    assert_eq!(input.events.len(), 3, "Space, Esc and the bare arrow stay");
}

/// Esc closes an open menu and leaves the selection; the next one deselects.
#[test]
fn esc_goes_to_an_open_menu_before_the_plate() {
    let ctx = egui::Context::default();
    let esc = || {
        let mut input = egui::RawInput {
            events: vec![key_event(Key::Escape, Modifiers::NONE)],
            ..Default::default()
        };
        let fired = take(&ctx, &mut input);
        (fired, input.events.len())
    };
    egui::Popup::open_id(&ctx, egui::Id::new("a menu"));
    assert_eq!(esc(), (vec![], 1), "the menu reads the key");
    egui::Popup::close_all(&ctx);
    assert_eq!(esc(), (vec![Action::Deselect], 0));
}

/// Settings opened by its key over a menu closes at the first Esc, not at the second.
#[test]
fn a_modal_opened_by_its_key_leaves_no_menu_open_under_it() {
    let ctx = egui::Context::default();
    let pressed = |key, modifiers| {
        let mut input = egui::RawInput {
            events: vec![key_event(key, modifiers)],
            ..Default::default()
        };
        take(&ctx, &mut input)
    };
    egui::Popup::open_id(&ctx, egui::Id::new("a menu"));
    assert_eq!(pressed(Key::F, Modifiers::NONE), vec![Action::FrameView]);
    assert!(egui::Popup::is_any_open(&ctx), "nothing stands over it");
    assert_eq!(
        pressed(Key::Comma, Modifiers::COMMAND),
        vec![Action::Settings]
    );
    assert_eq!(
        pressed(Key::Escape, Modifiers::NONE),
        vec![Action::Deselect]
    );
}

/// A text box keeps its keys, but the interface still grows and shrinks over it.
#[test]
fn a_text_box_in_focus_keeps_every_key_but_the_interface_size() {
    let ctx = egui::Context::default();
    let id = egui::Id::new("a text box");
    egui::text_edit::TextEditState::default().store(&ctx, id);
    ctx.memory_mut(|memory| memory.request_focus(id));
    let mut input = egui::RawInput {
        events: vec![
            key_event(Key::M, Modifiers::NONE),
            key_event(Key::Equals, Modifiers::COMMAND),
            key_event(Key::Z, Modifiers::COMMAND),
        ],
        ..Default::default()
    };
    assert_eq!(take(&ctx, &mut input), vec![Action::Scale(1)]);
    assert_eq!(input.events.len(), 2, "M and Cmd Z stay the text box's");
}

/// The looser chord must not fire in place of the busier one.
#[test]
fn shift_turns_a_save_into_a_save_as() {
    assert_eq!(
        press(Key::S, Modifiers::COMMAND.plus(Modifiers::SHIFT)),
        vec![Action::SaveProjectAs]
    );
    assert_eq!(press(Key::S, Modifiers::COMMAND), vec![Action::SaveProject]);
}

/// H answers with an extra Alt held as well, so Home has to be the busier match.
#[test]
fn alt_turns_hiding_a_model_into_the_home_view() {
    assert_eq!(press(Key::H, Modifiers::ALT), vec![Action::HomeView]);
    assert_eq!(press(Key::H, Modifiers::NONE), vec![Action::ToggleShown]);
    assert_eq!(press(Key::H, Modifiers::SHIFT), vec![Action::ShowAll]);
}

/// Alt Shift H is as close to Shift H as to Alt H. It goes home, which hides and shows nothing,
/// whatever character Option makes of the key.
#[test]
fn alt_shift_h_goes_home() {
    let both = Modifiers::ALT.plus(Modifiers::SHIFT);
    assert_eq!(press(Key::H, both), vec![Action::HomeView]);
    assert_eq!(
        action_of(Key::CloseCurlyBracket, Key::H, both),
        Some(Action::HomeView)
    );
}

#[test]
fn the_home_key_goes_home_too() {
    assert_eq!(press(Key::Home, Modifiers::NONE), vec![Action::HomeView]);
}

/// On a Mac Option makes H a } in Ukrainian, while other layouts have a question mark or a
/// digit under Option alone.
#[test]
fn a_chord_with_alt_goes_by_what_the_key_types_without_it() {
    let with_alt = |key, alone| action_of(key, alone, Modifiers::ALT);
    assert_eq!(
        with_alt(Key::CloseCurlyBracket, Key::H),
        Some(Action::HomeView)
    );
    assert_eq!(with_alt(Key::Questionmark, Key::Comma), Some(Action::Sheet));
}

/// Chords were kept by the character Option made before they were by the key without it.
#[test]
fn a_chord_kept_by_the_character_option_made_still_fires() {
    let _restore = TableKeys;
    let kept = KeyboardShortcut::new(Modifiers::ALT, Key::OpenBracket);
    keymap::change(|keymap| keymap.assign(Action::Undo, 0, kept));
    assert_eq!(
        action_of(Key::OpenBracket, Key::F, Modifiers::ALT),
        Some(Action::Undo)
    );
}

/// Option H of a Ukrainian layout, kept as }, is the user's before it is the table's Alt H.
#[test]
fn a_chord_kept_by_its_character_fires_before_the_tables_on_the_same_key() {
    let _restore = TableKeys;
    let kept = KeyboardShortcut::new(Modifiers::ALT, Key::CloseCurlyBracket);
    keymap::change(|keymap| keymap.assign(Action::Undo, 0, kept));
    assert_eq!(
        action_of(Key::CloseCurlyBracket, Key::H, Modifiers::ALT),
        Some(Action::Undo)
    );
}

/// With nothing in focus the arrows are the layers', not egui's.
#[test]
fn a_key_the_table_binds_is_taken_out_of_the_input() {
    let mut input = egui::RawInput {
        events: vec![
            key_event(Key::M, Modifiers::NONE),
            key_event(Key::ArrowUp, Modifiers::NONE),
            key_event(Key::G, Modifiers::NONE),
        ],
        ..Default::default()
    };
    let fired = take(&egui::Context::default(), &mut input);
    assert_eq!(fired, vec![Action::View(1), Action::Step(1)]);
    assert_eq!(input.events, vec![key_event(Key::G, Modifiers::NONE)]);
}

#[test]
fn a_key_the_table_does_not_bind_fires_nothing() {
    assert!(press(Key::G, Modifiers::NONE).is_empty());
    assert!(
        press(Key::Tab, Modifiers::COMMAND).is_empty(),
        "Cmd Tab belongs to the window manager"
    );
}

#[test]
fn a_page_keeps_the_chords_a_browser_would_also_act_on() {
    assert!(kept_from_browser(Key::Z, Modifiers::COMMAND));
    assert!(kept_from_browser(
        Key::Z,
        Modifiers::COMMAND.plus(Modifiers::SHIFT)
    ));
    assert!(kept_from_browser(Key::F1, Modifiers::NONE));
    assert!(
        !kept_from_browser(Key::M, Modifiers::NONE),
        "a plain key must still type into a field"
    );
    assert!(
        kept_from_browser(Key::H, Modifiers::ALT),
        "Alt H opens a browser's Help menu on Windows"
    );
    assert!(kept_from_browser(
        Key::H,
        Modifiers::ALT.plus(Modifiers::SHIFT)
    ));
    assert!(
        !kept_from_browser(Key::Home, Modifiers::NONE),
        "Home must still move the caret in a field"
    );
    assert!(
        !kept_from_browser(Key::M, Modifiers::ALT),
        "M is bound without Alt, so its menu stays the browser's"
    );
    assert!(
        !kept_from_browser(Key::C, Modifiers::COMMAND),
        "Cmd C is the browser's copy, which the window reads"
    );
}

/// A Cyrillic H is no key egui knows either, and off a Mac Alt H is still the Help menu's.
#[test]
fn only_a_mac_types_with_option() {
    use egui::os::OperatingSystem::{Mac, Nix, Windows};
    assert!(typed_by_option("\u{2d9}", Modifiers::ALT, Mac));
    assert!(
        typed_by_option("{", Modifiers::ALT, Mac),
        "Option 8 in German, a key egui knows"
    );
    assert!(!typed_by_option("h", Modifiers::ALT, Mac));
    assert!(!typed_by_option("Home", Modifiers::ALT, Mac));
    assert!(!typed_by_option("{", Modifiers::ALT, Windows));
    assert!(!typed_by_option("\u{440}", Modifiers::ALT, Windows));
    assert!(!typed_by_option("\u{440}", Modifiers::ALT, Nix));
}

#[test]
fn every_group_of_the_sheet_lists_something() {
    for group in Group::ALL {
        assert!(
            BINDINGS.iter().any(|binding| binding.group == group)
                || GESTURES.iter().any(|gesture| gesture.group == group),
            "{} is an empty heading",
            group.label()
        );
    }
}

/// Puts the table's own keys back when a test that changed them ends.
struct TableKeys;

impl Drop for TableKeys {
    fn drop(&mut self) {
        keymap::install(keymap::Keymap::default());
        keymap::record(None);
    }
}

#[test]
fn a_key_the_user_chose_fires_in_place_of_the_tables() {
    let _restore = TableKeys;
    keymap::change(|keymap| keymap.assign(Action::Undo, 0, cmd(Key::U)));
    assert_eq!(press(Key::U, Modifiers::COMMAND), vec![Action::Undo]);
    assert!(press(Key::Z, Modifiers::COMMAND).is_empty());
    assert_eq!(text(Action::Undo), chord_text(&cmd(Key::U)));
}

fn recording_play() -> keymap::Slot {
    let slot = keymap::Slot {
        action: Action::Play,
        index: 0,
    };
    keymap::record(Some(slot));
    slot
}

#[test]
fn recording_keeps_the_last_chord_pressed_until_done() {
    let _restore = TableKeys;
    let slot = recording_play();
    assert!(
        press(Key::M, Modifiers::SHIFT).is_empty(),
        "the table hears nothing"
    );
    assert_eq!(keymap::pressed(), Some(shift(Key::M)));
    assert!(press(Key::K, Modifiers::COMMAND.plus(Modifiers::SHIFT)).is_empty());
    assert_eq!(
        keymap::recording(),
        Some(slot),
        "a chord does not end the recording"
    );
    assert_eq!(keymap::finish(), Some((slot, cmd_shift(Key::K))));
    assert_eq!(keymap::recording(), None);
}

#[test]
fn esc_stops_recording_and_keeps_nothing() {
    let _restore = TableKeys;
    recording_play();
    press(Key::M, Modifiers::SHIFT);
    assert!(press(Key::Escape, Modifiers::NONE).is_empty());
    assert_eq!(keymap::recording(), None);
    assert_eq!(keymap::finish(), None);
}

/// The desktop sends Cmd C as a copy and never as a key, so it is recorded from that.
#[test]
fn a_copy_while_recording_is_recorded_as_cmd_c() {
    let _restore = TableKeys;
    recording_play();
    let mut input = egui::RawInput {
        events: vec![egui::Event::Copy],
        ..Default::default()
    };
    assert!(take(&egui::Context::default(), &mut input).is_empty());
    assert!(input.events.is_empty(), "nothing is copied either");
    assert_eq!(keymap::pressed(), Some(cmd(Key::C)));
}
