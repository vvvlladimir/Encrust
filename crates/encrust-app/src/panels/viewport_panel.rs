use crate::relief::ReliefMode;
use core_geometry::{Vec2, Vec3};
use drawing::{ghosts, paint_plate};
use egui::{PointerButton, Sense};

use crate::camera::OrbitCamera;
use crate::cut::CutMode;
use crate::cut::parts::PartsStep;
use crate::drain::Placing;
use crate::panels::Window;
use crate::panels::view_cube::go_home;
use crate::plate::BuildPlate;
use crate::scene::{ObjectId, Scene};
use crate::state::{Tools, View};
use crate::viewport_input::{Drag, Pointer};
use crate::workspace::Tool;

mod bounds;
mod clicking;
mod cut_joint;
mod cut_line;
mod cut_loops;
mod cut_parts;
mod cut_spots;
mod cut_through;
use bounds::draw_bounds;
#[cfg(test)]
use clicking::picks_the_model;
use clicking::{answer_clicks, holds_cut_point, picks_instead, reads_shift_click};
mod gizmo_drag;
use gizmo_drag::draw_gizmo_drag;
use refusal::draw_refusal;
mod hollow;
mod levels;
mod marks;
mod on_line;
use marks::fly_to_marked;
mod drawing;
mod overlays;
mod overview;
pub use overview::{fly_to_front, toggle_all_plates};
mod held;
mod paint;
mod picking;
mod refusal;
mod repair;
mod support_ghost;
mod supports;
mod text;

use hollow::{
    add_channel_point_under_cursor, place_blocker_under_cursor, place_drain_under_cursor,
    remove_blocker_under_cursor, remove_drain_under_cursor,
};
use overlays::{draw_aimed, draw_cut_plane, draw_facet, draw_measure, draw_part_mark, draw_picked};
use paint::{draw_brush, paint_stroke};
use picking::{
    lay_face_under_cursor, mark_part_under_cursor, measure_under_cursor, point_at_face,
    select_under_cursor, takes_the_pick, zoom_anchor,
};
use supports::{
    drag_support, place_support_under_cursor, remove_support_under_cursor, show_carrying,
    show_handles,
};

/// Radians of orbit per point of cursor movement. A drag across a 600 point wide panel is
/// a little under a full turn.
const ORBIT_RAD_PER_POINT: f32 = 0.009;

/// Zoom is exponential in the scroll delta so that a notch changes the view by the same
/// proportion however close the camera already is.
const ZOOM_PER_SCROLL_POINT: f32 = 0.0015;

/// How opaque what a click would put down is drawn: see-through enough to read as not
/// placed yet, solid enough that its shape still reads.
const GHOST_OPACITY: f32 = 0.6;

/// Draws the plate and everything on it, and returns the rectangle it took, which is what
/// the cards floating over it are anchored to.
pub fn ui(ui: &mut egui::Ui, window: &mut Window) -> egui::Rect {
    // Hover only: the camera reads the raw pointer instead of this response, because the
    // gizmo takes the pointer away from it. See `viewport_input.rs`.
    let (rect, _) = ui.allocate_exact_size(ui.available_size(), Sense::hover());

    // The sheet and Find are modal: a click meant for them must not orbit the plate or drill a hole
    // in the model. The pointer is read from the raw input, which no modal layer covers.
    let pointer = if window.view.options.modal() {
        Pointer::idle()
    } else {
        pointer_state(ui, rect)
    };
    // The gizmo's report is one frame old, which matters only on the frame a handle is crossed.
    let shift_clicks = reads_shift_click(*window.tool, window.tools);
    let gesture = window
        .view
        .input
        .update(&pointer, window.view.gizmo.is_focused(), shift_clicks);

    // The brush and the dragged tip take the primary button only for a gesture begun on them,
    // so a drag from empty plate still turns the camera.
    let painting = paint_stroke(ui, window, rect, &pointer);
    // A support in hand has the whole gesture, shift and all: it neither turns the camera
    // nor slides it.
    let carrying = !painting && drag_support(window, rect, &pointer);
    let holding = !painting && holds_cut_point(window, rect, &pointer);
    show_carrying(ui.ctx(), window);
    let drag = if carrying || holding {
        window.view.input.yield_press();
        Drag::None
    } else {
        gesture.drag
    };

    fly_to_marked(ui, window, rect);
    if std::mem::take(&mut window.view.homing) {
        go_home(ui, window);
    }
    follow_turn(ui, window.view);
    let invert = window.machine.general.invert_zoom;
    let anchor = pointer
        .position
        .filter(|_| pointer.zooms())
        .and_then(|at| zoom_anchor(window, rect, egui::Pos2::new(at.x, at.y)));
    steer_camera(window.view, rect, &pointer, drag, painting, invert, anchor);
    answer_clicks(ui, window, rect, (&pointer, gesture.clicked));

    if rect.width() <= 0.0 || rect.height() <= 0.0 {
        return rect;
    }
    let ghosts = ghosts(ui, window, rect, &pointer);
    paint_plate(ui, window, rect, &ghosts);
    draw_tool_overlays(ui, window, rect, &pointer);
    rect
}

/// Moves the camera along the swing the view cube started, until it is over.
fn follow_turn(ui: &egui::Ui, view: &mut View) {
    let Some(turn) = view.turn else {
        return;
    };
    let (camera, over) = turn.at(ui.input(|input| input.time));
    view.camera = camera;
    match over {
        true => view.turn = None,
        false => ui.ctx().request_repaint(),
    }
}

/// Orbits, pans and zooms the camera, towards `anchor` when there is one and the wheel the
/// other way round when `invert`. Taking hold of it ends any swing still under way.
fn steer_camera(
    view: &mut View,
    rect: egui::Rect,
    pointer: &Pointer,
    drag: Drag,
    painting: bool,
    invert: bool,
    anchor: Option<Vec3>,
) {
    let zoomed = zoom_factor(pointer, drag, invert);
    if zoomed.is_some() || (drag != Drag::None && !painting) {
        view.hold();
    }
    match drag {
        Drag::Orbit | Drag::Pan if painting => {}
        Drag::Orbit => view.camera.orbit(
            -pointer.delta.x * ORBIT_RAD_PER_POINT,
            pointer.delta.y * ORBIT_RAD_PER_POINT,
        ),
        Drag::Pan => view.camera.pan(pointer.delta, rect.height()),
        Drag::None => {}
    }

    if let Some(factor) = zoomed {
        match anchor {
            Some(anchor) => view.camera.zoom_at(factor, anchor),
            None => view.camera.zoom(factor),
        }
    }
}

/// What the orbit distance is multiplied by this frame. Fingers the view has hold of scale it
/// as they spread, whichever way the wheel is set to turn.
fn zoom_factor(pointer: &Pointer, drag: Drag, invert: bool) -> Option<f32> {
    if !pointer.zooms() {
        return None;
    }
    if let Some(spread) = pointer.pinch {
        return (drag == Drag::Pan && spread > 0.0).then(|| spread.recip());
    }
    let scroll = if invert {
        pointer.scroll
    } else {
        -pointer.scroll
    };
    Some((scroll * ZOOM_PER_SCROLL_POINT).exp())
}

/// The chrome each tool draws over the 3D pass: bounds, gizmo, measurement, brush.
fn draw_tool_overlays(ui: &egui::Ui, window: &mut Window, rect: egui::Rect, pointer: &Pointer) {
    if *window.tool == Tool::Position {
        draw_bounds(ui, window, rect);
    }
    if *window.tool == Tool::Position && window.tools.orient.picking_face {
        let hovered = pointer.over_viewport.then_some(pointer.position).flatten();
        point_at_face(window, rect, hovered.map(|at| egui::pos2(at.x, at.y)));
        draw_facet(ui, window, rect);
    }
    if shows_gizmo(window) {
        show_gizmo(ui, window, rect);
    } else if *window.tool != Tool::Supports {
        put_gizmo_away(window);
    }
    if *window.tool == Tool::Measure {
        draw_measure(ui, window, rect);
    }
    if *window.tool == Tool::Cut {
        match window.tools.cut.mode {
            CutMode::Plane => {
                draw_cut_plane(ui, window, rect);
                cut_through::draw_points(ui, window, rect);
            }
            CutMode::Line => cut_line::draw_line(ui, window, rect),
            CutMode::Parts => {
                draw_part_mark(ui, window, rect);
                cut_loops::draw_points(ui, window, rect);
                cut_line::draw_line(ui, window, rect);
            }
        }
        cut_spots::draw(ui, window, rect);
    }
    if (*window.tool == Tool::Paint && window.tools.supports.placing.paints())
        || (*window.tool == Tool::Relief && window.tools.relief.paints())
        || paint::picks_faces(window)
        || paint::paints_shown(window)
        || cut_parts::brushes(window)
    {
        draw_brush(ui, window, rect);
    }
    if *window.tool == Tool::Supports {
        draw_picked(ui, window, rect);
        // A press paints what shows while that brush is out, or takes a handle over the part.
        if !paint::paints_shown(window) && !window.view.gizmo.is_focused() {
            draw_aimed(ui, window, rect, pointer);
        }
        show_handles(ui, window, rect);
        draw_refusal(ui, window, rect);
    }
}

/// Draws the view with or without perspective, ending any swing that would put it back.
pub fn set_orthographic(view: &mut View, orthographic: bool) {
    view.hold();
    view.camera.orthographic = orthographic;
}

/// Points the camera at everything on the plate, or at the plate itself when it is empty,
/// ending any swing that would take it on.
pub fn frame_view(scene: &Scene, plate: &BuildPlate, view: &mut View) {
    view.hold();
    frame_camera(scene, plate, &mut view.camera);
}

fn frame_camera(scene: &Scene, plate: &BuildPlate, camera: &mut OrbitCamera) {
    match scene.world_bounds() {
        Some(bounds) => camera.frame(&bounds),
        None => {
            *camera = OrbitCamera {
                orthographic: camera.orthographic,
                ..OrbitCamera::framing_plate(plate)
            }
        }
    }
}

/// Reads this frame's pointer, in panel points, and whether it is over the 3D view.
fn pointer_state(ui: &egui::Ui, rect: egui::Rect) -> Pointer {
    // Read before the input is borrowed below: asking egui which layer is under a point
    // takes the same lock.
    let (touch, hover) = ui
        .ctx()
        .input(|input| (input.multi_touch(), input.pointer.hover_pos()));
    let position = touch.map_or(hover, |touch| Some(touch.center_pos));
    let over_viewport = over_the_model(
        rect,
        position,
        position.and_then(|at| ui.ctx().layer_id_at(at)),
        ui.layer_id(),
    );
    if let Some(touch) = touch {
        return Pointer {
            over_viewport,
            position: position.map(|position| Vec2::new(position.x, position.y)),
            delta: Vec2::new(touch.translation_delta.x, touch.translation_delta.y),
            pinch: Some(touch.zoom_delta),
            ..Pointer::idle()
        };
    }
    ui.input(|input| {
        let delta = input.pointer.delta();
        Pointer {
            over_viewport,
            position: position.map(|position| Vec2::new(position.x, position.y)),
            pressed: input.pointer.any_pressed(),
            primary_down: input.pointer.button_down(PointerButton::Primary),
            pan_button_down: input.pointer.button_down(PointerButton::Secondary)
                || input.pointer.button_down(PointerButton::Middle),
            shift: input.modifiers.shift,
            alt: input.modifiers.alt,
            command: input.modifiers.command,
            delta: Vec2::new(delta.x, delta.y),
            scroll: input.smooth_scroll_delta.y,
            pinch: None,
        }
    })
}

/// Whether the pointer is on the model rather than on a card, popup, menu or window over it,
/// whose egui layer owns the pointer. See `docs/decisions/0193`.
fn over_the_model(
    rect: egui::Rect,
    position: Option<egui::Pos2>,
    over: Option<egui::LayerId>,
    own: egui::LayerId,
) -> bool {
    position
        .is_some_and(|position| rect.contains(position) && over.is_none_or(|layer| layer == own))
}

/// Whether the picked models carry the handles: in Position, and while Relief combines
/// them. While a face is being picked the click is for the model, not for a handle over it.
pub(crate) fn moves_by_hand(window: &Window) -> bool {
    match *window.tool {
        Tool::Position => handles_out(&window.tools.orient),
        Tool::Relief => window.tools.relief.mode == ReliefMode::Combine,
        _ => false,
    }
}

/// Whether Position has its handles out: not while a click lays a face or the brush
/// paints what shows, which would take the press meant for the model.
fn handles_out(orient: &crate::orient::OrientTool) -> bool {
    !orient.picking_face && !orient.paints_shown(Tool::Position, crate::supports::Placing::Point)
}

/// Whether the handles are out this frame: the tool moves by hand and no modal covers them.
fn shows_gizmo(window: &Window) -> bool {
    !window.view.options.modal() && moves_by_hand(window)
}

/// Where the handles stand on each picked model, in the order of the selection.
fn picked_pivots(window: &Window) -> Vec<core_geometry::Transform> {
    let scene = &window.doc.scene;
    let picked = scene.selection().iter().filter_map(|id| scene.get(*id));
    picked.map(|object| object.pivot()).collect()
}

/// A move of the models by the handles is under way, not of their supports.
fn moving(window: &Window) -> bool {
    window.tools.supports.carry.is_none()
        && matches!(
            window.view.gizmo.drag(),
            Some(crate::gizmo::GizmoDrag::Move { .. })
        )
}

/// Lets go of the handles on a frame they are not shown, setting down what a move left
/// beside the plate as a release would.
fn put_gizmo_away(window: &mut Window) {
    let was_moving = moving(window);
    window.view.gizmo.put_away();
    if was_moving {
        overview::set_down(window);
    }
}

/// A `Ui` over `viewport` for the handles: the crate listens wherever the pointer is within the
/// clip of the one it is handed, and the stage's would take every press on the layer strip too.
fn over_stage(ui: &egui::Ui, viewport: egui::Rect) -> egui::Ui {
    let mut over = egui::Ui::new(
        ui.ctx().clone(),
        ui.id().with("gizmo"),
        egui::UiBuilder::new()
            .layer_id(ui.layer_id())
            .max_rect(viewport),
    );
    over.set_clip_rect(viewport.intersect(ui.clip_rect()));
    over
}

/// Draws the handles over the selected objects and writes back what the user dragged.
fn show_gizmo(ui: &egui::Ui, window: &mut Window, viewport: egui::Rect) {
    let picked: Vec<ObjectId> = window.doc.scene.selection().to_vec();
    let pivots = picked_pivots(window);
    if pivots.is_empty() {
        put_gizmo_away(window);
        return;
    }

    let over_viewport = over_stage(ui, viewport);
    let was_moving = moving(window);
    let moved = window
        .view
        .gizmo
        .show(&over_viewport, viewport, &window.view.camera, &pivots);
    draw_gizmo_drag(&over_viewport, window, viewport);
    if was_moving && !moving(window) {
        overview::set_down(window);
    }
    let Some(moved) = moved else {
        return;
    };
    for (id, pivot) in picked.iter().zip(moved) {
        if let Some(object) = window.doc.scene.get_mut(*id) {
            object.settle(pivot);
        }
    }
}

#[cfg(test)]
mod tests;
