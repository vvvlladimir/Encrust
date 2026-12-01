//! Fixings of a cut's joint put down by hand in the view: a click on the seam puts one down, a
//! press on one carries it along the seam, Alt and a click takes it away.

use core_geometry::Vec3;

use crate::cut::joint_notes::refusal_label;
use crate::panels::Window;
use crate::pick::ray_through;
use crate::scene::SceneObject;
use crate::ui::theme;
use crate::viewport_input::Pointer;
use crate::workspace::Tool;

use super::overlays::{projector, tag};

/// How near a fixing on screen a press takes hold of it, points.
const GRAB_PX: f32 = 8.0;

/// How wide a fixing's handle and the ring round it are drawn, and how far over it stands why
/// it does not fit, points.
const HANDLE_R: f32 = 4.0;
const RING_R: f32 = 7.0;
const LABEL_UP: f32 = 18.0;

/// Whether clicks put fixings down on the seam of the picked model's cut.
pub(super) fn places(window: &Window) -> bool {
    *window.tool == Tool::Cut && window.tools.cut.places() && object(window).is_some()
}

fn object<'a>(window: &'a Window<'_>) -> Option<&'a SceneObject> {
    let scene = &window.doc.scene;
    scene.get(scene.selected()?).filter(|object| object.visible)
}

fn at(window: &Window) -> Vec<Vec3> {
    object(window).map_or_else(Vec::new, |object| window.tools.cut.placing.at_on(object))
}

/// The fixing nearest `cursor` on screen within [`GRAB_PX`], by index.
fn near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let on_screen = projector(&window.view.camera, viewport);
    let found = at(window)
        .into_iter()
        .enumerate()
        .filter_map(|(index, at)| {
            let distance = on_screen(at)?.distance(cursor);
            (distance <= GRAB_PX).then_some((index, distance))
        });
    found
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

fn seam_under(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<Vec3> {
    let ray = ray_through(&window.view.camera, viewport, cursor)?;
    window.tools.cut.seam_under(&ray)
}

/// A click while placing: on a fixing it was a press that took hold of it, or with `alt` takes
/// it away; on the seam it puts one down. Answers whether it was any of them.
pub(super) fn click(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
    alt: bool,
) -> bool {
    if let Some(index) = near(window, viewport, cursor) {
        if alt {
            window.tools.cut.placing.remove(index);
        }
        return true;
    }
    let Some(point) = seam_under(window, viewport, cursor).filter(|_| !alt) else {
        return false;
    };
    let scene = &window.doc.scene;
    let Some(object) = scene.selected().and_then(|id| scene.get(id)) else {
        return false;
    };
    window.tools.cut.placing.add(object, point);
    true
}

/// Carries the fixing a press landed on along the seam; answers whether it has the pointer,
/// which then neither turns the camera nor slides it.
pub(super) fn drag(window: &mut Window, viewport: egui::Rect, pointer: &Pointer) -> bool {
    if !places(window) || !pointer.primary_down {
        window.tools.cut.placing.held = None;
        return false;
    }
    let Some(cursor) = pointer.position.map(|at| egui::pos2(at.x, at.y)) else {
        return window.tools.cut.placing.held.is_some();
    };
    if pointer.pressed {
        let on_plate = pointer.over_viewport && !pointer.command && !window.view.gizmo.is_focused();
        let held = near(window, viewport, cursor).filter(|_| on_plate);
        window.tools.cut.placing.held = held;
        return held.is_some();
    }
    let Some(index) = window.tools.cut.placing.held else {
        return false;
    };
    let scene = &window.doc.scene;
    if let Some(point) = seam_under(window, viewport, cursor)
        && let Some(object) = scene.selected().and_then(|id| scene.get(id))
    {
        window.tools.cut.placing.move_to(index, object, point);
    }
    true
}

/// Each fixing's handle over the model, in red with why where it does not fit.
pub(super) fn draw(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    if !places(window) {
        return;
    }
    let at = at(window);
    let read = window.tools.cut.spots_read(at.len());
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let colors = theme::colors();
    for (index, at) in at.into_iter().enumerate() {
        let spot = read.and_then(|read| read.get(index));
        let why = spot.and_then(|spot| spot.refused);
        // On the seam as read, which a moved plane has taken from where it was put down.
        let Some(handle) = on_screen(spot.map_or(at, |spot| spot.at_mm)) else {
            continue;
        };
        let colour = match why {
            Some(_) => colors.danger,
            None => colors.accent,
        };
        painter.circle_filled(handle, HANDLE_R, colour);
        painter.circle_stroke(handle, RING_R, egui::Stroke::new(1.5, colour));
        if let Some(why) = why {
            let over = handle - egui::vec2(0.0, LABEL_UP);
            tag(&painter, over, refusal_label(why), colour);
        }
    }
}
