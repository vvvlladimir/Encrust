//! The window worked by fingers with no keyboard: no key is named, and chips stand for those a
//! tool needs (ADR 0513).

use egui::Modifiers;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable as _;

use super::SlicerApp;
use super::states::{SETTLE_FRAMES, app, area, drawn, panel};
use crate::shortcuts::{Action, act, text, tooltip};
use crate::ui::{Hands, set_hands};
use crate::workspace::Tool;

/// The window with nothing but fingers to work it.
pub(super) const FINGERS: Hands = Hands {
    fingers: true,
    keyboard: false,
};

const TABLET: egui::Vec2 = egui::vec2(820.0, 1180.0);
const PHONE: egui::Vec2 = egui::vec2(402.0, 780.0);

/// A screen of `size` held upright, with `tool` in hand.
fn worked_by_fingers(size: egui::Vec2, tool: Tool) -> Harness<'static, SlicerApp> {
    set_hands(FINGERS);
    let mut app = app(true);
    app.view.options.started = true;
    act(&mut app.window(), Action::Pick(tool));
    drawn(Harness::builder().with_size(size), app)
}

fn tap(harness: &mut Harness<'_, SlicerApp>, chip: &str) {
    harness.get_by_label(chip).click();
    harness.run_steps(SETTLE_FRAMES);
}

#[test]
fn a_key_is_named_only_where_there_is_one_to_press() {
    assert!(tooltip(Action::Undo).len() > Action::Undo.label().len());
    set_hands(FINGERS);
    assert_eq!(text(Action::Undo), "");
    assert_eq!(tooltip(Action::Undo), Action::Undo.label());
    set_hands(Hands {
        keyboard: true,
        ..FINGERS
    });
    assert_ne!(text(Action::Undo), "", "a keyboard brings them back");
}

#[test]
fn a_chip_holds_its_key_until_it_is_tapped_again() {
    let mut harness = worked_by_fingers(TABLET, Tool::Drain);
    tap(&mut harness, "Remove");
    assert_eq!(harness.state().view.held, Modifiers::ALT);
    tap(&mut harness, "Remove");
    assert_eq!(harness.state().view.held, Modifiers::NONE);
}

#[test]
fn a_chip_lets_go_of_its_key_with_the_tool_that_had_it() {
    let mut harness = worked_by_fingers(TABLET, Tool::Drain);
    tap(&mut harness, "Remove");
    act(&mut harness.state_mut().window(), Action::Pick(Tool::Check));
    harness.run_steps(SETTLE_FRAMES);
    assert_eq!(harness.state().view.held, Modifiers::NONE);
}

#[test]
fn a_held_chip_says_what_it_does_until_it_is_let_go() {
    let said = "Tap a hole to remove it.";
    let mut harness = worked_by_fingers(PHONE, Tool::Drain);
    assert!(harness.query_by_label(said).is_none());
    tap(&mut harness, "Remove");
    assert!(harness.query_by_label(said).is_some());
    tap(&mut harness, "Remove");
    assert!(harness.query_by_label(said).is_none());
}

#[test]
fn a_phone_has_its_chips_over_the_sheet_and_off_the_view_cube() {
    let harness = worked_by_fingers(PHONE, Tool::Drain);
    let bar = area(&harness, "hint-bar");
    let sheet = panel(&harness, "phone-sheet").expect("the sheet is out");
    let gap = sheet.top() - bar.bottom();
    assert!((0.0..=60.0).contains(&gap), "{bar:?} over {sheet:?}");
}
