use core_geometry::glam::EulerRot;
use core_geometry::{Quat, Vec3};

use super::{ANGLE_DRAG, ANY, AXIS_NAMES, TURN_DEG, held_step, keep_step, label_column};
use crate::gizmo::Axes;
use crate::i18n::tr;
use crate::panels::Window;
use crate::scene::{ObjectId, Scene};
use crate::ui::theme::layout::inspector_position::TURN_W;
use crate::ui::{compact_button, icon, section_with_action, unit_field};

/// Euler angles are written back only on frames the user changed one: round-tripping the
/// quaternion every frame accumulates rounding and drifts near gimbal lock.
pub(super) fn rotation(ui: &mut egui::Ui, window: &mut Window, id: ObjectId, axes: Axes) {
    let tooltip = tr!("position-rotation-reset");
    let (reset, _) = section_with_action(
        ui,
        &tr!("position-rotation"),
        (icon::RESET, &tooltip),
        |ui| {
            let scene = &mut window.doc.scene;
            if let Some(rotation) = scene.get(id).map(|object| object.pivot().rotation)
                && let Some(turn) = rotation_rows(ui, rotation, axes)
            {
                turn_picked(scene, turn, axes);
            }
        },
    );
    if reset {
        reset_picked_turn(&mut window.doc.scene);
    }
}

/// Turns every picked model about its own centre by `turn`, asked about the plate's axes or
/// about each model's own.
pub(super) fn turn_picked(scene: &mut Scene, turn: Quat, axes: Axes) {
    for object in scene.picked_targets_mut() {
        let pivot = object.pivot();
        object.settle(pivot.turned(about_plate(pivot.rotation, turn, axes)));
    }
}

/// Stands every picked model upright as its file has it, on the plate.
pub(super) fn reset_picked_turn(scene: &mut Scene) {
    for object in scene.picked_targets_mut() {
        let pivot = object.pivot();
        object.settle(pivot.turned(pivot.rotation.inverse()));
        object.stand_on_plate();
    }
}

/// The angles the model is turned to on the plate, or zero on its own axes, and the buttons
/// that turn it further. Answers the turn asked, about the axes `axes` names.
fn rotation_rows(ui: &mut egui::Ui, rotation: Quat, axes: Axes) -> Option<Quat> {
    let step_id = ui.id().with("turn-step");
    let mut degrees = match axes {
        Axes::Global => {
            let (x, y, z) = rotation.to_euler(EulerRot::XYZ);
            // Rounded to what the field shows, plus zero, so float dust never reads as "-0.0".
            let shown = |radians: f32| (radians.to_degrees() * 10.0).round() / 10.0 + 0.0;
            Vec3::new(shown(x), shown(y), shown(z))
        }
        Axes::Local => held_step(ui, step_id),
    };
    let before = degrees;
    let mut typed = false;
    let mut turn = Quat::IDENTITY;
    for axis in 0..3 {
        ui.horizontal(|ui| {
            label_column(ui, axis);
            let spacing = ui.spacing().item_spacing.x;
            let width = ui.available_width() - 2.0 * (TURN_W + spacing);
            let degrees = &mut degrees[axis];
            let name = tr!("position-rotation-about", axis = AXIS_NAMES[axis]);
            let deg = tr!("unit-deg");
            typed |= unit_field(ui, &name, degrees, &deg, ANGLE_DRAG, ANY, Some(1), width);
            for sign in [-1.0, 1.0] {
                // The true minus sign, as the standard writes a negative figure.
                let text = format!("{:+}°", sign * TURN_DEG).replace('-', "\u{2212}");
                let clicked = compact_button(ui, &text, TURN_W).clicked();
                if clicked {
                    let about = Vec3::AXES[axis];
                    turn = Quat::from_axis_angle(about, (sign * TURN_DEG).to_radians()) * turn;
                }
            }
        });
    }
    if typed {
        keep_step(ui, step_id, degrees);
        let asked = if axes == Axes::Local {
            degrees - before
        } else {
            degrees
        };
        return Some(typed_turn(rotation, asked, axes));
    }
    (turn != Quat::IDENTITY).then_some(turn)
}

/// The turn the Rotate fields ask for: about the plate's axes to `degrees` from `rotation`, or
/// by `degrees` about the model's own axes.
pub(super) fn typed_turn(rotation: Quat, degrees: Vec3, axes: Axes) -> Quat {
    let radians = degrees * std::f32::consts::PI / 180.0;
    let asked = Quat::from_euler(EulerRot::XYZ, radians.x, radians.y, radians.z);
    match axes {
        Axes::Global => asked * rotation.inverse(),
        Axes::Local => asked,
    }
}

/// `turn`, asked about the plate's axes or about the model's own, as a turn about the
/// plate's.
pub(super) fn about_plate(rotation: Quat, turn: Quat, axes: Axes) -> Quat {
    match axes {
        Axes::Global => turn,
        Axes::Local => rotation * turn * rotation.inverse(),
    }
}
