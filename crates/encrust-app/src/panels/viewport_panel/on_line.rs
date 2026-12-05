//! Where a click lands on a line the Cut tool draws over a model.

use core_geometry::Vec3;

use crate::panels::Window;

use super::cut_line::GRAB_PX;
use super::overlays::projector;
use super::picking::seen_near;
use super::repair::segment_distance;

/// Where a click lands on a line.
pub(super) struct OnLine {
    pub piece: usize,
    pub point: Vec3,
    /// How far from the cursor, points.
    pub reach: f32,
}

/// The place on `pieces` nearest `cursor` on screen within [`GRAB_PX`] that the model does
/// not hide.
pub(super) fn on_line(
    window: &Window,
    (viewport, cursor): (egui::Rect, egui::Pos2),
    pieces: impl Iterator<Item = [Vec3; 2]>,
) -> Option<OnLine> {
    let on_screen = projector(&window.view.camera, viewport);
    let seen = seen_near(window, viewport, cursor);
    let near = pieces.enumerate().filter_map(|(piece, [from, to])| {
        let (a, b) = (on_screen(from)?, on_screen(to)?);
        let reach = segment_distance(cursor, a, b);
        if reach > GRAB_PX {
            return None;
        }
        let along = b - a;
        let share = (cursor - a).dot(along) / along.length_sq().max(f32::EPSILON);
        let point = from.lerp(to, share.clamp(0.0, 1.0));
        seen(point).then_some(OnLine {
            piece,
            point,
            reach,
        })
    });
    near.min_by(|a, b| a.reach.total_cmp(&b.reach))
}
