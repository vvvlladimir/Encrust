//! Whether macOS has the window maximised now: egui asks only as the window is created
//! (<https://github.com/emilk/egui/issues/3494>), so a later Zoom or resize goes unseen.

use egui::{Context, ViewportId};

/// Puts the window's state now into this pass's input, for every reader of `maximized`, and
/// notes a resize by the user, which sends no event of its own.
pub fn report(ctx: &Context, frame: &eframe::Frame) {
    if let Some(window) = crate::traffic_lights::window_of(frame) {
        correct(ctx, window.isZoomed());
        if window.inLiveResize() {
            crate::prefs::WindowSize::resized_by_hand(ctx);
        }
    }
}

fn correct(ctx: &Context, zoomed: bool) {
    ctx.input_mut(|input| {
        let window = input.raw.viewports.entry(ViewportId::ROOT).or_default();
        window.maximized = Some(zoomed);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_no_longer_maximised_is_not_read_as_it_was_created() {
        for (created, now) in [(true, false), (false, true)] {
            let ctx = Context::default();
            let mut input = egui::RawInput::default();
            let window = input.viewports.entry(ViewportId::ROOT).or_default();
            window.maximized = Some(created);
            let mut read = None;
            ctx.run_ui(input, |ui| {
                correct(ui.ctx(), now);
                read = ui.input(|input| input.viewport().maximized);
            })
            .textures_delta
            .clear();
            assert_eq!(read, Some(now), "created maximised: {created}");
        }
    }
}
