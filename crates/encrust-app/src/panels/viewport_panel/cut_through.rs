//! The Cut tool's plane through three points in the view: a click puts the next point down
//! where it meets the surface, never snapped, and the points put down are drawn.

use crate::panels::Window;
use crate::status::Status;
use crate::ui::theme;

use super::cut_line::POINT_R;
use super::overlays::projector;
use super::picking::surface_under;

/// Whether a click on a model puts down a point of a plane through three.
pub(super) fn picks_through(window: &Window) -> bool {
    window.tools.cut.mode == crate::cut::CutMode::Plane && window.tools.cut.through.is_some()
}

/// Puts the next point of the plane down where a click meets a model, and picks it.
pub(super) fn pick_under_cursor(window: &mut Window, viewport: egui::Rect, cursor: egui::Pos2) {
    let Some((id, hit)) = surface_under(window, viewport, cursor) else {
        return;
    };
    let Some(object) = window.doc.scene.get(id) else {
        return;
    };
    if let Err(why) = window.tools.cut.pick_through(object, hit.point) {
        window.machine.status = Status::Error(why);
    }
    window.doc.scene.select(Some(id));
}

/// The points of the plane put down so far.
pub(super) fn draw_points(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(points) = &window.tools.cut.through else {
        return;
    };
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let accent = theme::colors().accent;
    for at in points.iter().filter_map(|point| on_screen(*point)) {
        painter.circle_filled(at, POINT_R, accent);
    }
}
