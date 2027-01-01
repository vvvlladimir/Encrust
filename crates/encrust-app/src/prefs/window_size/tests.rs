use egui::{Context, RawInput, Rect, ViewportId, pos2, vec2};

use super::*;
use crate::prefs::General;

fn remembering() -> Preferences {
    Preferences::default().with_general(&General {
        remember_window_size: true,
        ..General::default()
    })
}

/// One frame `at` seconds, of a window `size` points of the context's own scale.
fn frame(
    ctx: &Context,
    at: f64,
    size: Vec2,
    window: impl Fn(&mut egui::ViewportInfo),
    kept: Option<WindowSize>,
) -> Option<WindowSize> {
    let mut input = RawInput {
        time: Some(at),
        screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), size)),
        ..RawInput::default()
    };
    window(input.viewports.entry(ViewportId::ROOT).or_default());
    let mut now = None;
    ctx.run_ui(input, |ui| {
        now = remembering().with_window_size(kept, ui.ctx()).window_size();
    })
    .textures_delta
    .clear();
    now
}

fn size(width: f32, height: f32, maximized: bool) -> Option<WindowSize> {
    Some(WindowSize {
        width,
        height,
        maximized,
    })
}

#[test]
fn a_size_is_kept_once_it_has_stood() {
    let ctx = Context::default();
    let drawn = vec2(900.0, 700.0);
    assert_eq!(frame(&ctx, 0.0, drawn, |_| {}, None), None);
    assert_eq!(frame(&ctx, 0.2, drawn, |_| {}, None), None);
    assert_eq!(
        frame(&ctx, 1.0, drawn, |_| {}, None),
        size(900.0, 700.0, false)
    );
}

#[test]
fn a_window_still_being_dragged_keeps_what_was_kept() {
    let ctx = Context::default();
    let kept = size(900.0, 700.0, false);
    for (at, width) in [(0.0, 1000.0), (0.4, 1100.0), (0.8, 1200.0)] {
        assert_eq!(frame(&ctx, at, vec2(width, 700.0), |_| {}, kept), kept);
    }
}

#[test]
fn the_size_is_kept_in_the_systems_points_at_any_interface_scale() {
    let ctx = Context::default();
    ctx.set_zoom_factor(1.5);
    let drawn = vec2(800.0, 600.0);
    // The first pass is the one the new scale takes hold in.
    frame(&ctx, 0.0, drawn, |_| {}, None);
    frame(&ctx, 0.1, drawn, |_| {}, None);
    assert_eq!(
        frame(&ctx, 1.0, drawn, |_| {}, None),
        size(1200.0, 900.0, false),
        "800 x 600 drawn at 150 % is 1200 x 900 of the system's points"
    );
}

#[test]
fn a_window_opened_smaller_than_kept_is_asked_for_that_size_once() {
    let ctx = Context::default();
    let kept = size(1728.0, 1028.0, false);
    let opened = vec2(1708.0, 1009.0);
    frame(&ctx, 0.0, opened, |_| {}, kept);
    assert_eq!(frame(&ctx, 1.0, opened, |_| {}, kept), kept);
    assert_eq!(
        frame(&ctx, 2.0, opened, |_| {}, kept),
        size(1708.0, 1009.0, false),
        "a system that will not give the size is not asked again"
    );
}

#[test]
fn a_size_kept_on_a_larger_monitor_is_not_asked_for_past_this_one() {
    let ctx = Context::default();
    let kept = size(2560.0, 1400.0, false);
    let screen = vec2(1440.0, 900.0);
    let laptop = |window: &mut egui::ViewportInfo| window.monitor_size = Some(screen);
    frame(&ctx, 0.0, screen, laptop, kept);
    assert_eq!(
        frame(&ctx, 1.0, screen, laptop, kept),
        size(1440.0, 900.0, false),
        "the window already fills the monitor, so its own size is kept"
    );
}

#[test]
fn a_maximised_window_keeps_the_size_it_returns_to() {
    let ctx = Context::default();
    let kept = size(900.0, 700.0, false);
    let maximised = |window: &mut egui::ViewportInfo| window.maximized = Some(true);
    let screen = vec2(1920.0, 1080.0);
    frame(&ctx, 0.0, screen, maximised, kept);
    assert_eq!(
        frame(&ctx, 1.0, screen, maximised, kept),
        size(900.0, 700.0, true)
    );
}

#[test]
fn a_full_screen_or_minimised_window_changes_nothing() {
    let kept = size(900.0, 700.0, false);
    let states: [fn(&mut egui::ViewportInfo); 2] = [
        |window| window.fullscreen = Some(true),
        |window| window.minimized = Some(true),
    ];
    for state in states {
        let ctx = Context::default();
        let drawn = vec2(1920.0, 1080.0);
        frame(&ctx, 0.0, drawn, state, kept);
        assert_eq!(frame(&ctx, 1.0, drawn, state, kept), kept);
    }
}

#[test]
fn a_size_not_asked_for_is_neither_kept_nor_used() {
    let stored = Preferences {
        window: size(900.0, 700.0, false),
        ..Preferences::default()
    };
    assert_eq!(stored.window_size(), None, "the switch is off");
    let ctx = Context::default();
    let mut after = None;
    ctx.run_ui(RawInput::default(), |ui| {
        after = stored
            .clone()
            .with_window_size(stored.window, ui.ctx())
            .window;
    })
    .textures_delta
    .clear();
    assert_eq!(after, None);
}

#[test]
fn a_remembered_size_survives_the_round_trip_and_opens_the_window() {
    let prefs = Preferences {
        window: size(900.0, 700.0, true),
        ..remembering()
    };
    let text = serde_json::to_string(&prefs).expect("the preferences serialise");
    let read: Preferences = serde_json::from_str(&text).expect("and read back");
    let opened = read
        .window_size()
        .expect("the size was written")
        .open(egui::ViewportBuilder::default());
    assert_eq!(opened.inner_size, Some(vec2(900.0, 700.0)));
    assert_eq!(opened.maximized, Some(true));
}
