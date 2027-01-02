//! A window over the plate on an Apple device, closed by the red dot at its left.

use egui::os::OperatingSystem;
use egui_kittest::Harness;

use super::super::states::drawn;
use super::{WINDOW, with_settings};

#[test]
fn an_apple_device_closes_the_settings_by_the_dot() {
    let mut app = with_settings();
    app.machine
        .settings
        .turn_to(crate::settings::Section::Updates);
    let builder = Harness::builder()
        .with_size(WINDOW)
        .with_os(OperatingSystem::Mac);
    drawn(builder.wgpu(), app).snapshot("settings_updates_apple");
}
