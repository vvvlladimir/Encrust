//! The Cut tool's Line mode in the view: a click puts a point down, a press on one carries it,
//! the line and the film over a loop are drawn over the model, and it is painted in two sides.

use std::sync::Arc;

use core_geometry::Transform;

use crate::cut::{CLOSED_POINTS, Preview, steps};
use crate::highlight::{FaceMark, Painted};
use crate::panels::Window;
use crate::render::{Ghost, GhostShape};
use crate::scene::SceneObject;
use crate::ui::theme;
use crate::viewport_input::Pointer;
use crate::workspace::Tool;

use super::GHOST_OPACITY;
use super::on_line::on_line;
use super::overlays::projector;
use super::picking::{snapped_on, surface_under};

/// How near a point of the line on screen a press takes hold of it, or a click on the first
/// one closes the line, points.
pub(super) const GRAB_PX: f32 = 8.0;

/// How wide a point of the line is drawn, and the first one once the line can be closed on
/// it, points.
pub(super) const POINT_R: f32 = 4.0;
const CLOSING_R: f32 = 6.0;

/// Whether the Cut tool is drawing a line.
pub(super) fn draws_line(window: &Window) -> bool {
    *window.tool == Tool::Cut && window.tools.cut.draws_line()
}

/// The model the line is drawn on, as it is now, while it is shown.
fn line_object<'a>(window: &'a Window<'_>) -> Option<&'a SceneObject> {
    let object = window
        .doc
        .scene
        .get(window.tools.cut.line_in_hand().object()?)?;
    (object.visible && window.tools.cut.line_in_hand().is_on(object)).then_some(object)
}

/// The point of the line nearest `cursor` on screen within [`GRAB_PX`], by index.
fn point_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let object = line_object(window)?;
    let on_screen = projector(&window.view.camera, viewport);
    let points = window.tools.cut.line_in_hand().points_on(object);
    let near = points.into_iter().enumerate().filter_map(|(index, point)| {
        let distance = on_screen(point)?.distance(cursor);
        (distance <= GRAB_PX).then_some((index, distance))
    });
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// Puts a point down on the line where a click lands on it; answers whether it did.
fn insert_point(window: &mut Window, viewport: egui::Rect, cursor: egui::Pos2) -> bool {
    let Some(object) = line_object(window) else {
        return false;
    };
    let line = window.tools.cut.line_in_hand();
    let run = line.run_on(object);
    let pieces = steps::pieces(&run, line.is_closed());
    let Some(on) = on_line(window, (viewport, cursor), pieces) else {
        return false;
    };
    let index = steps::place_on(&line.points_on(object), &run, on.piece);
    let line = window.tools.cut.line_in_hand_mut();
    if let Some(object) = line.object().and_then(|id| window.doc.scene.get(id)) {
        line.insert(index, object, on.point);
    }
    true
}

/// A click while drawing: on the first point it closes the line, on another it was a press
/// that took hold of it, or with `alt` takes it away; on the line it puts a point down there,
/// anywhere else on a model the next one, caught as the snap or, with `alt`, where it lands.
pub(super) fn add_line_point_under_cursor(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
    alt: bool,
) {
    match point_near(window, viewport, cursor) {
        Some(index) if alt => {
            window.tools.cut.line_in_hand_mut().remove(index);
            return;
        }
        Some(0) if window.tools.cut.line_in_hand().len() >= CLOSED_POINTS => {
            window.tools.cut.line_in_hand_mut().close();
            return;
        }
        Some(_) => return,
        None if !alt && insert_point(window, viewport, cursor) => return,
        None => {}
    }
    let Some((id, hit)) = surface_under(window, viewport, cursor) else {
        return;
    };
    let Some(object) = window.doc.scene.get(id) else {
        return;
    };
    let snap = if alt {
        crate::measure::Snap::Free
    } else {
        window.tools.cut.snap
    };
    let at = (&window.view.camera, viewport, cursor);
    let (point, _) = snapped_on(&mut window.tools.measure_edges, at, object, &hit, snap);
    let camera = &window.view.camera;
    let toward = (camera.target - camera.eye()).normalize_or_zero();
    window
        .tools
        .cut
        .line_in_hand_mut()
        .add(object, point, toward);
    window.doc.scene.select(Some(id));
}

/// Carries the point of the line a press landed on over the model it is drawn on; answers
/// whether it has the pointer, which then neither turns the camera nor slides it.
pub(super) fn drag_line_point(
    window: &mut Window,
    viewport: egui::Rect,
    pointer: &Pointer,
) -> bool {
    if !draws_line(window) || !pointer.primary_down {
        window.tools.cut.line_in_hand_mut().held = None;
        return false;
    }
    let Some(cursor) = pointer.position.map(|at| egui::pos2(at.x, at.y)) else {
        return window.tools.cut.line_in_hand().held.is_some();
    };
    if pointer.pressed {
        let on_plate = pointer.over_viewport && !pointer.command && !window.view.gizmo.is_focused();
        let held = point_near(window, viewport, cursor).filter(|_| on_plate);
        window.tools.cut.line_in_hand_mut().held = held;
        return held.is_some();
    }
    let Some(index) = window.tools.cut.line_in_hand().held else {
        return false;
    };
    let Some((id, hit)) = surface_under(window, viewport, cursor) else {
        return true;
    };
    if let Some(object) = window.doc.scene.get(id) {
        window
            .tools
            .cut
            .line_in_hand_mut()
            .move_point(index, object, hit.point);
    }
    true
}

/// The model the line is drawn on, the two sides a cut along it would leave each in its colour.
pub(super) fn painted(window: &Window) -> Option<Painted> {
    let object = line_object(window)?;
    let Some(Preview::Shown(shown)) = window.tools.cut.line_in_hand().shown(object) else {
        return None;
    };
    let sides = [&shown.part, &shown.rest].into_iter().enumerate();
    let patches = sides.filter_map(|(side, mesh)| {
        Some(FaceMark {
            mesh: Arc::clone(mesh.as_ref()?),
            transform: object.transform,
            colour: theme::part_tint(side),
        })
    });
    Some(Painted {
        id: object.id,
        patches: patches.collect(),
        drilled: false,
    })
}

/// The film a loop spans, see-through, where the last preview found one.
pub(super) fn film_ghost(window: &Window) -> Option<Ghost> {
    let object = line_object(window)?;
    let Some(Preview::Shown(shown)) = window.tools.cut.line_in_hand().shown(object) else {
        return None;
    };
    Some(Ghost {
        shape: GhostShape::Body {
            mesh: Arc::clone(shown.film.as_ref()?),
            transform: Transform::default(),
        },
        colour: theme::scene().cut_line.gamma_multiply(GHOST_OPACITY),
    })
}

/// The line over the model, as the cut runs once read and straight between its points until
/// then, and its points; the first ringed once a click on it would close the line.
pub(super) fn draw_line(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    if !draws_line(window) {
        return;
    }
    let Some(object) = line_object(window) else {
        return;
    };
    let line = window.tools.cut.line_in_hand();
    let points = line.points_on(object);
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let colour = theme::scene().cut_line;
    let mut run = line.run_on(object);
    if line.is_closed()
        && let Some(first) = run.first().copied()
    {
        run.push(first);
    }
    let drawn: Vec<egui::Pos2> = run.into_iter().filter_map(&on_screen).collect();
    painter.add(egui::Shape::line(
        drawn,
        egui::Stroke::new(theme::CUT_LINE_W, colour),
    ));
    let closable = !line.is_closed() && points.len() >= CLOSED_POINTS;
    for (index, point) in points.iter().enumerate() {
        let Some(at) = on_screen(*point) else {
            continue;
        };
        painter.circle_filled(at, POINT_R, colour);
        if index == 0 && closable {
            let ring = egui::Stroke::new(1.5, theme::colors().text_high);
            painter.circle_stroke(at, CLOSING_R, ring);
        }
    }
}
