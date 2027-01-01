//! The size the window was left at, kept for the next run where the user asks for it.

use egui::{Context, Id, Vec2, ViewportCommand};
use serde::{Deserialize, Serialize};

use super::Preferences;
use crate::ui::theme;

/// How long a size stands before it is kept: a save syncs the disk, and the system's own
/// resize sends no pointer to settle on.
const STOOD_S: f64 = 0.5;

/// The window's size in points of the system's own scale, whatever the interface scale is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowSize {
    width: f32,
    height: f32,
    /// A maximised window keeps the size it returns to when restored.
    maximized: bool,
}

impl WindowSize {
    /// The size the window opens at where none was kept, in points of the system's own scale.
    pub const FIRST: Vec2 = egui::vec2(1280.0, 800.0);

    /// Notes that the user resizes the window, whose size is theirs from then on.
    pub fn resized_by_hand(ctx: &Context) {
        ctx.data_mut(|data| data.insert_temp(opened_id(), ()));
    }

    /// `viewport` as large as this, maximised if it was left so.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn open(self, viewport: egui::ViewportBuilder) -> egui::ViewportBuilder {
        let size = egui::vec2(self.width, self.height);
        if !(size.is_finite() && size.x > 0.0 && size.y > 0.0) {
            return viewport;
        }
        viewport
            .with_inner_size(size)
            .with_maximized(self.maximized)
    }

    /// Asks once more for this size, within the monitor, where the window opened at another:
    /// macOS opens one nearly as large as the screen smaller than asked.
    fn asked_again(self, ctx: &Context, opened: Vec2) -> bool {
        let zoom = ctx.zoom_factor();
        let smallest = egui::vec2(theme::WINDOW_MIN_W, theme::WINDOW_MIN_H);
        // Linux reports a monitor it does not know as 0 x 0 or 1 x 1.
        let monitor = ctx
            .input(|input| input.viewport().monitor_size)
            .map(|size| size * zoom)
            .filter(|size| size.x >= smallest.x && size.y >= smallest.y)
            .unwrap_or(Vec2::INFINITY);
        let size = egui::vec2(self.width, self.height)
            .min(monitor)
            .max(smallest * zoom);
        let differs = (size - opened).length() >= 1.0;
        if differs {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size / zoom));
        }
        differs
    }

    /// What to keep now, given what was kept before.
    fn seen(ctx: &Context, kept: Option<Self>) -> Option<Self> {
        let (minimized, maximized, fullscreen) = ctx.input(|input| {
            let window = input.viewport();
            let on = |flag: Option<bool>| flag.unwrap_or(false);
            (
                on(window.minimized),
                on(window.maximized),
                on(window.fullscreen),
            )
        });
        let size = ctx.viewport_rect().size() * ctx.zoom_factor();
        if minimized || fullscreen || !stood(ctx, size) {
            return kept;
        }
        if first_to_stand(ctx)
            && !maximized
            && let Some(kept) = kept.filter(|kept| kept.asked_again(ctx, size))
        {
            return Some(kept);
        }
        let size = match kept {
            _ if !maximized => size,
            Some(kept) => egui::vec2(kept.width, kept.height),
            None => Self::FIRST,
        };
        Some(Self {
            width: size.x.round(),
            height: size.y.round(),
            maximized,
        })
    }
}

fn opened_id() -> Id {
    Id::new("window_size::opened")
}

/// Whether this is the first size of the run to stand and not the user's own doing, which is
/// the one the window opened at.
fn first_to_stand(ctx: &Context) -> bool {
    let first = ctx.data(|data| data.get_temp::<()>(opened_id())).is_none();
    ctx.data_mut(|data| data.insert_temp(opened_id(), ()));
    first
}

/// Whether `size` has been the window's for [`STOOD_S`], asking for the frame that tells.
fn stood(ctx: &Context, size: Vec2) -> bool {
    let id = Id::new("window_size::stood");
    let now = ctx.input(|input| input.time);
    let since = match ctx.data(|data| data.get_temp::<(Vec2, f64)>(id)) {
        Some((seen, since)) if (seen - size).length() < 1.0 => since,
        _ => {
            ctx.data_mut(|data| data.insert_temp(id, (size, now)));
            now
        }
    };
    let left = STOOD_S - (now - since);
    if left > 0.0 {
        ctx.request_repaint_after(std::time::Duration::from_secs_f64(left));
    }
    left <= 0.0
}

impl Preferences {
    /// The same, with the window's size where it is to be remembered.
    pub fn with_window_size(self, kept: Option<WindowSize>, ctx: &Context) -> Self {
        let window = if self.general.remember_window_size {
            WindowSize::seen(ctx, kept)
        } else {
            None
        };
        Self { window, ..self }
    }

    /// The size to open the window at, or `None` for the default.
    pub fn window_size(&self) -> Option<WindowSize> {
        self.window.filter(|_| self.general.remember_window_size)
    }
}

#[cfg(test)]
mod tests;
