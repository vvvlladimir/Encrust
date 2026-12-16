//! Pictures of the menus a right click opens on a plate and on a model, as the bar's own.

use egui_kittest::kittest::Queryable as _;
use egui_kittest::{Harness, SnapshotResults};

use super::super::states::{SETTLE_FRAMES, drawn};
use super::{WINDOW, pictured};

#[test]
fn the_menus_of_a_plate_and_a_model() {
    let mut results = SnapshotResults::new();
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), pictured());
    harness.get_by_label("Plate 2").click_secondary();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("plate_menu");
    results.extend(harness.take_snapshot_results());

    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), pictured());
    harness
        .get_by_role_and_label(egui::accesskit::Role::Button, "Cube.stl")
        .click_secondary();
    harness.run_steps(SETTLE_FRAMES);
    harness.get_by_label("Move to plate").hover();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("model_menu");
    results.extend(harness.take_snapshot_results());
}
