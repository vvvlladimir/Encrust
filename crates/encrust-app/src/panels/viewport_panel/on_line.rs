//! Where a click lands on a line the Cut tool draws over a model.

use core_geometry::Vec3;

use crate::panels::Window;

use super::overlays::{GRAB_PX, projector, segment_distance, segment_share};
use super::picking::seen_near;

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
        let point = from.lerp(to, segment_share(cursor, a, b));
        seen(point).then_some(OnLine {
            piece,
            point,
            reach,
        })
    });
    near.min_by(|a, b| a.reach.total_cmp(&b.reach))
}
