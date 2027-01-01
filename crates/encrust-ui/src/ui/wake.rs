//! How long the start page's decorations go on moving with nobody there.

use egui::Ui;

/// The most of a late frame a decoration makes up for, s.
const LATE_S: f64 = 0.1;
/// How long one moves on after the pointer last did, s: then the window sleeps.
const IDLE_S: f64 = 90.0;
/// Between two frames of a slow motion, s.
const CALM_FRAME_S: f64 = 1.0 / 30.0;

/// When a decoration was last drawn, and when the pointer last moved, s of egui's clock.
#[derive(Default)]
pub(super) struct Wake {
    drawn_s: Option<f64>,
    stirred_s: f64,
}

impl Wake {
    /// How long since the last frame, s, and whether somebody is at the window.
    pub(super) fn tick(&mut self, ui: &Ui) -> (f32, bool) {
        let (now_s, moving, focused) = ui.input(|input| {
            let moving = input.pointer.is_moving() || input.pointer.any_down();
            (input.time, moving, input.focused)
        });
        if moving || self.drawn_s.is_none() {
            self.stirred_s = now_s;
        }
        let gone_s = now_s - self.drawn_s.replace(now_s).unwrap_or(now_s);
        let awake = focused && now_s - self.stirred_s < IDLE_S;
        (gone_s.min(LATE_S) as f32, awake)
    }
}

/// Asks for the next frame of a motion slow enough for 30 a second.
pub(super) fn draw_again_calmly(ui: &Ui) {
    ui.ctx()
        .request_repaint_after(std::time::Duration::from_secs_f64(CALM_FRAME_S));
}
