//! The start page's snow and lights: what they hang and lie on, and the switch for both;
//! see `docs/design/snow.md`.

use egui::{Align, Id, Layout, Rect, Ui, UiBuilder, vec2};

use crate::i18n::tr;
use crate::panels::Window;
use crate::ui::{Snow, icon, icon_toggle, theme};

/// The page's snow, unless the season, the place or the user keeps it away.
fn falling<'a>(window: &'a mut Window) -> Option<&'a mut Snow> {
    let wanted = window.machine.general.decorations;
    window.view.season.snow.as_mut().filter(|_| wanted)
}

/// The far flakes and the snow's hold on drags, under everything the page draws.
pub(super) fn behind(ui: &mut Ui, window: &mut Window) {
    if let Some(snow) = falling(window) {
        snow.show_behind(ui);
    }
}

/// The lights and the rest of the snow over the page, and the switch in its corner.
pub(super) fn over(ui: &mut Ui, window: &mut Window) {
    let page = ui.max_rect();
    if window.machine.general.decorations
        && let Some(garland) = window.view.season.garland.as_mut()
    {
        garland.show(ui, page);
    }
    if let Some(snow) = falling(window) {
        snow.show(ui, page);
    }
    if window.view.season.is_any(theme::motion::reduced(ui.ctx())) {
        switch(ui, page, &mut window.machine.general.decorations);
    }
}

/// Turns the decorations on and off, in the bottom right corner of `page`.
fn switch(ui: &mut Ui, page: Rect, on: &mut bool) {
    let corner = page.shrink(theme::FLOAT_GAP);
    let size = vec2(theme::ICON_SIZE, theme::ICON_SIZE);
    let mut corner = ui.new_child(
        UiBuilder::new()
            .max_rect(Rect::from_min_size(corner.right_bottom() - size, size))
            .layout(Layout::left_to_right(Align::Center)),
    );
    let says = if *on {
        tr!("start-decorations-off")
    } else {
        tr!("start-decorations-on")
    };
    if icon_toggle(&mut corner, icon::DECORATIONS, &says, *on).clicked() {
        *on = !*on;
    }
}

/// Lets snow lie on `rects`, told apart from the page's others by `part` and their order.
pub(super) fn lies_on(window: &mut Window, part: &str, rects: &[Rect]) {
    if let Some(snow) = falling(window) {
        for (index, rect) in rects.iter().enumerate() {
            snow.ledge(Id::new(("start-snow", part, index)), *rect);
        }
    }
}
