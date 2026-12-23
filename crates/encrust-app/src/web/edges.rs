//! What a notch and the home indicator take of the screen: the page fills it, the window keeps
//! its cards clear. See `docs/design/web-build.md`.

use egui::SafeAreaInsets;
use web_sys::Element;

/// The page's elements as big as what is taken at the left, at the right and at the foot.
const LEFT: &str = "notch-left";
const RIGHT: &str = "notch-right";
const BOTTOM: &str = "notch-bottom";

/// The edges of the canvas nothing pressed may stand on, points.
pub fn insets(ctx: &egui::Context) -> SafeAreaInsets {
    let window = web_sys::window();
    let page = window.as_ref().and_then(web_sys::Window::document);
    let taken = |id, size: fn(&Element) -> i32| {
        let element = page.as_ref().and_then(|page| page.get_element_by_id(id));
        element.map_or(0.0, |element| size(&element) as f32)
    };
    let sides = [LEFT, RIGHT].map(|id| taken(id, Element::client_width));
    let turned = window.map(|window| window.orientation());
    let [left, right] = crate::notch::one_side(sides, turned);
    let bottom = taken(BOTTOM, Element::client_height);
    let insets = egui::epaint::MarginF32 {
        left,
        right,
        bottom,
        ..egui::epaint::MarginF32::ZERO
    };
    SafeAreaInsets(insets / ctx.zoom_factor())
}
