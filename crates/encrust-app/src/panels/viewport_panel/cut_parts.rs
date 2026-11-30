//! The Cut tool's Parts mode in the view: the model drawn in its parts' colours, a click picking
//! one, the brush painting them, and the cuts between them, the chosen one's points carried.

use std::sync::Arc;

use core_geometry::{Transform, Vec3};

use crate::cut::CutMode;
use crate::cut::parts::{PartsStep, PartsTool};
use crate::highlight::{FaceMark, Painted};
use crate::panels::Window;
use crate::scene::SceneObject;
use crate::ui::theme;
use crate::viewport_input::Pointer;
use crate::workspace::Tool;

use super::overlays::projector;
use super::paint::daubs;
use super::picking::surface_under;

/// How near a point of the chosen cut on screen a press takes hold of it, points.
const GRAB_PX: f32 = 8.0;
const POINT_R: f32 = 4.0;
const CHOSEN_W: f32 = 2.0;
const OTHER_W: f32 = 1.0;
/// The Parts mode's tool and the selected model, shown, while the Cut tool is in it.
fn in_parts<'a>(window: &'a Window<'_>) -> Option<(&'a PartsTool, &'a SceneObject)> {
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
        parts.step == PartsStep::Parts
            && !parts.brushing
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

/// Ticks the part under `cursor` in the list, or unticks it.
pub(super) fn pick_part_under_cursor(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
) {
    let Some((_, hit)) = surface_under(window, viewport, cursor) else {
        return;
    };
    let parts = &mut window.tools.cut.parts;
    if let Some(label) = parts
        .painting_mut()
        .and_then(|painting| painting.part_at(hit.point))
    {
        parts.pick(label);
    }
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
        window.tools.cut.parts.stroke = (false, None);
        return false;
    };
    let cursor = egui::Pos2::new(position.x, position.y);
    let (mut going, last) = window.tools.cut.parts.stroke;
    if pointer.pressed {
        going = surface_under(window, viewport, cursor).is_some();
    }
    if !going {
        return false;
    }
    let erase = ui.input(|input| input.modifiers.alt);
    let radius_mm = window.tools.cut.state.brush_radius_mm;
    let from = last.filter(|_| !pointer.pressed).unwrap_or(position);
    for (at, along) in daubs(from, position).enumerate() {
        let Some((_, hit)) = surface_under(window, viewport, along) else {
            continue;
        };
        let starting = pointer.pressed && at == 0;
        (window.tools.cut.parts).brush(hit.point, radius_mm, erase, starting);
    }
    window.tools.cut.parts.stroke = (true, Some(position));
    true
}

/// The point of the chosen cut nearest `cursor` on screen within [`GRAB_PX`], by index.
fn point_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let (parts, _) = in_parts(window).filter(|(parts, object)| {
        parts.step == PartsStep::Cuts && parts.painting(object).is_some()
    })?;
    let cut = parts.cuts.get(parts.cuts.chosen?)?;
    let on_screen = projector(&window.view.camera, viewport);
    let near = (cut.points().iter().enumerate()).filter_map(|(index, point)| {
        let distance = on_screen(*point)?.distance(cursor);
        (distance <= GRAB_PX).then_some((index, distance))
    });
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// Carries the point of the chosen cut a press landed on over the model; answers whether it
/// has the pointer, which then neither turns the camera nor slides it.
pub(super) fn drag_cut_point(window: &mut Window, viewport: egui::Rect, pointer: &Pointer) -> bool {
    let cursor = pointer.position.map(|at| egui::pos2(at.x, at.y));
    let (Some(cursor), true) = (cursor, pointer.primary_down) else {
        window.tools.cut.parts.cuts.held = None;
        return false;
    };
    if pointer.pressed {
        let on_plate = pointer.over_viewport && !pointer.command && !window.view.gizmo.is_focused();
        let held = point_near(window, viewport, cursor).filter(|_| on_plate);
        window.tools.cut.parts.cuts.held = held;
        return held.is_some();
    }
    let cuts = &window.tools.cut.parts.cuts;
    let (Some(point), Some(cut)) = (cuts.held, cuts.chosen) else {
        return false;
    };
    if let Some((_, hit)) = surface_under(window, viewport, cursor) {
        window
            .tools
            .cut
            .parts
            .cuts
            .move_point((cut, point), hit.point);
    }
    true
}

/// The model in its parts' colours, the one under the pointer in the list alone in its colour
/// and the others in the model's own.
pub(super) fn painted(window: &Window) -> Option<Painted> {
    let (parts, object) = in_parts(window)?;
    let painting = parts.painting(object)?;
    let patches = painting.parts().filter_map(|(label, _)| {
        let colour = match parts.hovered {
            Some(hovered) if hovered != label => theme::scene().object,
            _ => theme::segment_tint(label as usize),
        };
        Some(FaceMark {
            mesh: Arc::clone(painting.patch(label)?),
            transform: Transform::default(),
            colour,
        })
    });
    Some(Painted {
        id: object.id,
        patches: patches.collect(),
        drilled: true,
    })
}

/// The cuts over the model, past the Parts step: the chosen one wider, with its points.
pub(super) fn draw_cuts(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some((parts, _)) = in_parts(window).filter(|(parts, object)| {
        parts.step != PartsStep::Parts && parts.painting(object).is_some()
    }) else {
        return;
    };
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let colours = (theme::scene().cut_line, theme::colors().text_mid);
    for (index, cut) in parts.cuts.iter().enumerate() {
        let chosen = parts.cuts.chosen == Some(index);
        let mut run: Vec<Vec3> = cut.points().to_vec();
        run.extend(cut.points().first().copied());
        let drawn: Vec<egui::Pos2> = run.into_iter().filter_map(&on_screen).collect();
        let stroke = match chosen {
            true => egui::Stroke::new(CHOSEN_W, colours.0),
            false => egui::Stroke::new(OTHER_W, colours.1),
        };
        painter.add(egui::Shape::line(drawn, stroke));
        if chosen && parts.step == PartsStep::Cuts {
            for at in cut.points().iter().filter_map(|point| on_screen(*point)) {
                painter.circle_filled(at, POINT_R, colours.0);
            }
        }
    }
}
