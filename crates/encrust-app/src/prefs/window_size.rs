//! The size the window was left at, kept for the next run where the user asks for it.

use egui::{Context, Id, Vec2, ViewportCommand};
use serde::{Deserialize, Serialize};

use super::Preferences;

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

    /// Asks for this size where the window opened at another, the first time it stands:
    /// macOS opens one nearly as large as the screen smaller than asked. Never past the
    /// monitor, which may be a smaller one than the size was kept on.
    fn asked_again(self, ctx: &Context, opened: Vec2) -> bool {
        let monitor = ctx.input(|input| input.viewport().monitor_size);
        let monitor = monitor.map_or(Vec2::INFINITY, |size| size * ctx.zoom_factor());
        let size = egui::vec2(self.width, self.height).min(monitor);
        let differs = (size - opened).length() >= 1.0;
        if differs {
            ctx.send_viewport_cmd(ViewportCommand::InnerSize(size / ctx.zoom_factor()));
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
            Some(kept) if maximized => egui::vec2(kept.width, kept.height),
            _ => size,
        };
        Some(Self {
            width: size.x.round(),
            height: size.y.round(),
            maximized,
        })
    }
}

/// Whether this is the first size of the run to stand, which is the one the window opened at.
fn first_to_stand(ctx: &Context) -> bool {
    let id = Id::new("window_size::opened");
    let first = ctx.data(|data| data.get_temp::<()>(id)).is_none();
    ctx.data_mut(|data| data.insert_temp(id, ()));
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
