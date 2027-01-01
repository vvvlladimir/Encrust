//! The window at a phone's width, upright and on its side (ADR 0514).

use egui_kittest::SnapshotResults;

use super::super::states::{app, cut, open_resin, with_machines, with_nothing};
use super::super::touch_window::FINGERS;
use super::narrow::narrow;
use super::{SlicerApp, pictured, with_settings};
use crate::settings::{Calculator, Section, Tab};
use crate::shortcuts::{Action, act};
use crate::ui::set_hands;
use crate::ui::window_frame::Pane;
use crate::workspace::{Mode, Tool};

const UPRIGHT: egui::Vec2 = egui::vec2(402.0, 780.0);
const ON_ITS_SIDE: egui::Vec2 = egui::vec2(874.0, 402.0);

fn models(app: &mut SlicerApp) {
    app.window().show_models(true);
}

fn supports(app: &mut SlicerApp) {
    act(&mut app.window(), Action::Pick(Tool::Supports));
}

#[test]
fn a_phone_with_nothing_out_a_tool_and_the_models() {
    set_hands(FINGERS);
    let mut results = SnapshotResults::new();
    results.extend(narrow("phone", UPRIGHT, pictured(), |_| {}));
    results.extend(narrow("phone_tool", UPRIGHT, pictured(), supports));
    results.extend(narrow("phone_models", UPRIGHT, pictured(), models));
    let drain = |app: &mut SlicerApp| act(&mut app.window(), Action::Pick(Tool::Drain));
    results.extend(narrow("phone_chips", UPRIGHT, pictured(), drain));
    let mut preview = pictured();
    preview.mode = Mode::Preview;
    results.extend(narrow("phone_preview", UPRIGHT, cut(preview), |_| {}));
}

#[test]
fn a_phone_on_its_side_with_nothing_out_a_tool_and_the_models() {
    set_hands(FINGERS);
    let mut results = SnapshotResults::new();
    results.extend(narrow("phone_side", ON_ITS_SIDE, pictured(), |_| {}));
    results.extend(narrow("phone_side_tool", ON_ITS_SIDE, pictured(), supports));
    results.extend(narrow("phone_side_models", ON_ITS_SIDE, pictured(), models));
}

#[test]
fn the_windows_of_a_phone_a_half_at_a_time() {
    set_hands(FINGERS);
    let mut results = SnapshotResults::new();
    results.extend(narrow("phone_settings", UPRIGHT, with_settings(), |_| {}));
    let supports = |app: &mut SlicerApp| app.machine.settings.turn_to(Section::Supports);
    results.extend(narrow("phone_supports", UPRIGHT, with_settings(), supports));
    let looks = |app: &mut SlicerApp| app.machine.settings.turn_to(Section::Appearance);
    results.extend(narrow("phone_appearance", UPRIGHT, with_settings(), looks));
    let machines = || with_machines(app(false), "phone");
    results.extend(narrow("phone_machines", UPRIGHT, machines(), |app| {
        app.machine.settings.pane = Pane::List;
    }));
    results.extend(narrow("phone_resins", UPRIGHT, machines(), |_| {}));
    results.extend(narrow("phone_resin", UPRIGHT, machines(), open_resin));
    results.extend(narrow("phone_machine", UPRIGHT, machines(), |app| {
        app.machine.settings.tab = Tab::Machine;
    }));
    let layer_time = |app: &mut SlicerApp| {
        open_resin(app);
        app.machine.settings.calculators.open = Some(Calculator::LayerTime);
    };
    results.extend(narrow("phone_calculator", UPRIGHT, machines(), layer_time));
    let shrinkage = |app: &mut SlicerApp| {
        open_resin(app);
        app.machine.settings.calculators.open = Some(Calculator::Shrinkage);
    };
    results.extend(narrow("phone_shrinkage", UPRIGHT, machines(), shrinkage));
    let general = |app: &mut SlicerApp| app.machine.settings.turn_to(Section::General);
    results.extend(narrow("phone_general", UPRIGHT, with_settings(), general));
    let library = with_nothing(app(false), false);
    results.extend(narrow("phone_library", UPRIGHT, library, |_| {}));
    results.extend(narrow("phone_side_resins", ON_ITS_SIDE, machines(), |_| {}));
    results.extend(narrow(
        "phone_side_settings",
        ON_ITS_SIDE,
        with_settings(),
        looks,
    ));
}
