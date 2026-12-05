//! The Cut tool's Parts mode in the view: the model drawn in its parts' colours, a click picking
//! one, and the brush painting them.

use std::sync::Arc;

use core_geometry::Transform;

use crate::cut::CutMode;
use crate::cut::parts::{PartsStep, PartsTool, Stroke};
use crate::highlight::{FaceMark, Painted};
use crate::panels::Window;
use crate::scene::SceneObject;
use crate::ui::theme;
use crate::viewport_input::Pointer;
use crate::workspace::Tool;

use super::paint::daubs;
use super::picking::surface_under;

/// The Parts mode's tool and the selected model, shown, while the Cut tool is in it.
pub(super) fn in_parts<'a>(window: &'a Window<'_>) -> Option<(&'a PartsTool, &'a SceneObject)> {
    let cut = &window.tools.cut;
    if *window.tool != Tool::Cut || cut.mode != CutMode::Parts {
        return None;
    }
    let object = window.doc.scene.get(window.doc.scene.selected()?)?;
    let object = Some(object).filter(|object| object.visible)?;
    Some((&cut.parts, object))
}

/// Whether a click on the model picks the part under it.
pub(super) fn picks_part(window: &Window) -> bool {
    in_parts(window).is_some_and(|(parts, object)| {
        !(parts.step == PartsStep::Parts && parts.brushing)
            && !window.tools.cut.picking_part
            && parts.painting(object).is_some()
    })
}

/// Whether a drag over the model paints the part the brush holds.
pub(super) fn brushes(window: &Window) -> bool {
    in_parts(window).is_some_and(|(parts, object)| {
        parts.step == PartsStep::Parts && parts.brushing && parts.painting(object).is_some()
    })
}

/// Ticks the part under `cursor` in the list, or unticks it; answers whether one is there.
pub(super) fn pick_part_under_cursor(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
) -> bool {
    let Some((_, hit)) = surface_under(window, viewport, cursor) else {
        return false;
    };
    let parts = &mut window.tools.cut.parts;
    let label = (parts.painting_mut()).and_then(|painting| painting.part_at(hit.point));
    if let Some(label) = label {
        parts.pick(label);
    }
    label.is_some()
}

/// Runs the brush for this frame: it paints with the part picked, or the one the stroke
/// starts on, and under alt gives that part's faces to the parts beside them. Answers whether
/// it has the pointer.
pub(super) fn stroke(
    ui: &egui::Ui,
    window: &mut Window,
    viewport: egui::Rect,
    pointer: &Pointer,
) -> bool {
    let out = brushes(window);
    let Some(position) = pointer.position.filter(|_| {
        out && pointer.primary_down
            && pointer.over_viewport
            && !pointer.shift
            && !pointer.command
            && !window.view.gizmo.is_focused()
    }) else {
        window.tools.cut.parts.stroke = Stroke::default();
        return false;
    };
    let cursor = egui::Pos2::new(position.x, position.y);
    if pointer.pressed {
        window.tools.cut.parts.stroke = Stroke {
            going: surface_under(window, viewport, cursor).is_some(),
            last: None,
            erase: ui.input(|input| input.modifiers.alt),
        };
    }
    let Stroke { going, last, erase } = window.tools.cut.parts.stroke;
    if !going {
        return false;
    }
    let radius_mm = window.tools.cut.state.brush_radius_mm;
    let from = last.unwrap_or(position);
    for (at, along) in daubs(from, position).enumerate() {
        let Some((_, hit)) = surface_under(window, viewport, along) else {
            continue;
        };
        let starting = pointer.pressed && at == 0;
        (window.tools.cut.parts).brush(hit.point, radius_mm, erase, starting);
    }
    let parts = &mut window.tools.cut.parts;
    parts.stroke.last = Some(position);
    if let Some(painting) = parts.painting_mut() {
        painting.draw_daubs();
    }
    true
}

/// The model in its parts' colours, the ticked ones as the selection; the one under the pointer
/// in the list alone in its colour and the others in the model's own.
pub(super) fn painted(window: &Window) -> Option<Painted> {
    let (parts, object) = in_parts(window)?;
    let painting = parts.painting(object)?;
    let patches = painting.drawn().patches().map(|(label, mesh)| {
        let colour = match parts.hovered {
            Some(hovered) if hovered != label => theme::scene().object,
            None if parts.checked.contains(&label) => theme::scene().selected,
            _ => theme::segment_tint(label as usize),
        };
        FaceMark {
            mesh: Arc::clone(mesh),
            transform: Transform::default(),
            colour,
        }
    });
    let patches: Vec<FaceMark> = patches.collect();
    // Until the parts are first read the model is drawn as itself.
    (!patches.is_empty()).then_some(Painted {
        id: object.id,
        patches,
        drilled: true,
    })
}
