//! The window too narrow for every card at once: a tablet held upright, and half its screen.

use egui_kittest::{Harness, SnapshotResults};

use super::super::states::{SETTLE_FRAMES, cut, drawn};
use super::{SlicerApp, pictured};
use crate::shortcuts::{Action, act};
use crate::ui::theme;
use crate::workspace::{Mode, Tool};

const UPRIGHT: egui::Vec2 = egui::vec2(820.0, 1180.0);
const HALF: egui::Vec2 = egui::vec2(590.0, 820.0);

/// Zones a desktop snaps a window into: a third of a screen, a quarter, and the least window.
const THIRD: egui::Vec2 = egui::vec2(640.0, 1000.0);
const QUARTER: egui::Vec2 = egui::vec2(960.0, 500.0);
const LEAST: egui::Vec2 = egui::vec2(theme::WINDOW_MIN_W, theme::WINDOW_MIN_H);

/// Draws `app` at `size`, then again after `act` on the narrow window.
pub(super) fn narrow(
    name: &str,
    size: egui::Vec2,
    app: SlicerApp,
    then: impl FnOnce(&mut SlicerApp),
) -> SnapshotResults {
    let mut harness = drawn(Harness::builder().with_size(size).wgpu(), app);
    then(harness.state_mut());
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot(name);
    harness.take_snapshot_results()
}

#[test]
fn a_narrow_window_with_nothing_out_a_tool_and_the_models() {
    let mut results = SnapshotResults::new();
    results.extend(narrow("narrow", UPRIGHT, pictured(), |_| {}));
    let supports = |app: &mut SlicerApp| act(&mut app.window(), Action::Pick(Tool::Supports));
    results.extend(narrow("narrow_tool", UPRIGHT, pictured(), supports));
    let models = |app: &mut SlicerApp| {
        let narrow = app.view.options.narrow.as_mut();
        narrow.expect("820 points are narrow").models = true;
    };
    results.extend(narrow("narrow_models", UPRIGHT, pictured(), models));
    let mut preview = pictured();
    preview.mode = Mode::Preview;
    results.extend(narrow("narrow_preview", UPRIGHT, cut(preview), |_| {}));
    let select = |app: &mut SlicerApp| act(&mut app.window(), Action::Pick(Tool::Position));
    results.extend(narrow("narrow_half", HALF, pictured(), select));
}

#[test]
fn a_desktop_window_snapped_to_a_third_a_quarter_and_made_its_least() {
    let supports = |app: &mut SlicerApp| act(&mut app.window(), Action::Pick(Tool::Supports));
    let mut results = SnapshotResults::new();
    for (name, size) in [("third", THIRD), ("quarter", QUARTER), ("least", LEAST)] {
        results.extend(narrow(&format!("snap_{name}"), size, pictured(), |_| {}));
        results.extend(narrow(
            &format!("snap_{name}_tool"),
            size,
            pictured(),
            supports,
        ));
    }
}
