//! The arrows and squares a held part of a support is carried by, along the plate's axes.

use core_geometry::{Transform, Vec3};
use transform_gizmo_egui::{EnumSet, GizmoConfig, GizmoExt as _, GizmoMode, GizmoOrientation};

use crate::camera::OrbitCamera;

use super::{GizmoDrag, TransformGizmo, arrows, from_gizmo, into_gizmo, read, seen, visuals};

/// Length of the steps' arrows, points: short of a model's, as supports stand close together.
pub(super) const STEP_SIZE: f32 = 80.0;

/// The square level with the plate: transform-gizmo 0.11 names its XY and YZ squares crosswise,
/// see `add_translation` in its `gizmo.rs`.
const LEVEL: GizmoMode = GizmoMode::TranslateYZ;

/// An arrow along each axis and a square in each pair; none that leaves the plate's level unless
/// it `rises`.
fn modes(rises: bool) -> EnumSet<GizmoMode> {
    if rises {
        arrows() | GizmoMode::TranslateXY | GizmoMode::TranslateXZ | LEVEL
    } else {
        GizmoMode::TranslateX | GizmoMode::TranslateY | LEVEL
    }
}

impl TransformGizmo {
    /// Draws the arrows and squares at `at`, plate mm, and answers how far a drag on them has
    /// gone since its press, on the frames it moves. The drag itself is [`Self::drag`].
    pub fn show_steps(
        &mut self,
        ui: &egui::Ui,
        viewport: egui::Rect,
        camera: &OrbitCamera,
        at: Vec3,
        rises: bool,
    ) -> Option<Vec3> {
        self.start_anew(ui);
        self.put_away_turning();
        if viewport.width() <= 0.0 || viewport.height() <= 0.0 {
            return None;
        }
        let under_way = match self.drag {
            Some(GizmoDrag::Move { from, by, .. }) => Some((from, by)),
            _ => None,
        };
        // A carried column may gain a knee and so begin to rise: the handles in hand stay.
        let modes = match under_way {
            Some(_) => self.steps.config().modes,
            None => modes(rises),
        };
        let snapping = ui.input(|input| input.modifiers.shift);
        self.steps.update_config(GizmoConfig {
            modes,
            orientation: GizmoOrientation::Global,
            visuals: visuals(STEP_SIZE, ui.input(egui::InputState::has_touch_screen)),
            ..seen(viewport, camera, snapping, ui.ctx().pixels_per_point())
        });

        // The handles stand where the hand asks, not where the support was let stand.
        let (from, stands) = under_way.map_or((at, at), |(from, by)| (from, from + by));
        let target = into_gizmo(Transform {
            translation: stands,
            ..Transform::default()
        });
        let (result, placed) = self.steps.interact(ui, &[target])?;
        let now = from_gizmo(*placed.first()?).translation;
        self.drag = read(result, from, now);
        Some(now - from)
    }
}
