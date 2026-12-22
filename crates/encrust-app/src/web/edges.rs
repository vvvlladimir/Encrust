//! What a notch takes of the screen's sides: the page fills them, the window keeps its cards
//! clear. See `docs/design/web-build.md`.

use egui::{SafeAreaInsets, epaint::MarginF32};

/// The page's elements as wide as what is taken at the left and at the right.
const LEFT: &str = "notch-left";
const RIGHT: &str = "notch-right";

/// The sides of the canvas nothing pressed may stand on, points.
pub fn insets(ctx: &egui::Context) -> SafeAreaInsets {
    let page = web_sys::window().and_then(|window| window.document());
    let wide_px = |id| {
        let element = page.as_ref()?.get_element_by_id(id)?;
        Some(element.client_width() as f32)
    };
    let points = |id| wide_px(id).unwrap_or(0.0) / ctx.zoom_factor();
    SafeAreaInsets(MarginF32 {
        left: points(LEFT),
        right: points(RIGHT),
        ..MarginF32::ZERO
    })
}
