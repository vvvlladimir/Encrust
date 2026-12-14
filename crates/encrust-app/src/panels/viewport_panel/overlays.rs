//! What is drawn over the plate: the measurement, the cut plane, a model's bounds, the
//! washed facet and what the Edit mode is holding.

use core_geometry::Vec3;
use core_supports::{Part, SupportTree};

use crate::camera::OrbitCamera;
use crate::i18n::tr;
use crate::measure::Target;
use crate::panels::Window;
use crate::pick::occluded;
use crate::render::{AXIS_LENGTH_MM, CutLine};
use crate::scene::SceneObject;
use crate::ui::theme;
use crate::viewport_input::Pointer;
use crate::workspace::Tool;

use super::picking::grab_under_cursor;

/// How wide the dot at each end of a measurement is drawn, in points.
const MEASURE_END_R: f32 = 4.0;

/// Dash of an axis leg of a measurement, points, and the shortest leg drawn at all, mm.
const MEASURE_DASH: f32 = 6.0;
const MEASURE_LEG_MIN_MM: f32 = 0.005;

/// A face bigger than this is washed only in part; the lay-down still takes all of it.
const MAX_FACET_TRIANGLES: usize = 200_000;

/// How far the cut plane reaches past the model on each side: a share of its widest side,
/// and a floor so a small part still shows a plane around it, in millimetres.
const CUT_PLANE_MARGIN: f32 = 0.15;

const CUT_PLANE_MARGIN_MIN_MM: f32 = 3.0;

/// What the Edit mode is holding is drawn in green: the one colour the palette does not
/// already spend on a model, a support, a selection or a warning.
const PICKED_WIDTH: f32 = 3.0;

const PICKED_DOT_R: f32 = 5.0;

/// How much of the picked colour the part under the cursor is drawn in.
const AIMED_OPACITY: f32 = 0.55;

/// How far past the tip of each axis arrow its letter stands, millimetres.
const AXIS_LETTER_GAP_MM: f32 = 5.0;

/// X, Y and Z past the tips of the arrows in the plate's origin corner. Drawn over the 3D pass
/// rather than in it, so a letter always faces the camera; none in the render view, which
/// draws no arrows, and a letter a model hides is left out.
pub(super) fn draw_axis_letters(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    if window.view.options.render {
        return;
    }
    let camera = &window.view.camera;
    let project = projector(camera, viewport);
    for ((axis, letter), colour) in [(Vec3::X, "X"), (Vec3::Y, "Y"), (Vec3::Z, "Z")]
        .into_iter()
        .zip(theme::scene().plate_axis)
    {
        let tip = axis * (AXIS_LENGTH_MM + AXIS_LETTER_GAP_MM);
        if occluded(&window.doc.scene, camera.sight_to(tip), tip) {
            continue;
        }
        if let Some(at) = project(tip).filter(|at| viewport.contains(*at)) {
            ui.painter().text(
                at,
                egui::Align2::CENTER_CENTER,
                letter,
                theme::axis_letter(),
                colour,
            );
        }
    }
}

/// How near a point on screen a press takes hold of it, or a click on the first point of a
/// line closes it, points.
pub(super) const GRAB_PX: f32 = 8.0;

/// Of `points` by index, the one nearest `cursor` on screen within [`GRAB_PX`].
pub(super) fn nearest_on_screen(
    points: impl IntoIterator<Item = (usize, Vec3)>,
    on_screen: impl Fn(Vec3) -> Option<egui::Pos2>,
    cursor: egui::Pos2,
) -> Option<usize> {
    let near = points.into_iter().filter_map(|(index, point)| {
        let distance = on_screen(point)?.distance(cursor);
        (distance <= GRAB_PX).then_some((index, distance))
    });
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// Points from `point` to the segment from `a` to `b` on the screen.
pub(super) fn segment_distance(point: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    (a + (b - a) * segment_share(point, a, b)).distance(point)
}

/// How far along the segment from `a` to `b` on the screen `point` is nearest, 0 to 1.
pub(super) fn segment_share(point: egui::Pos2, a: egui::Pos2, b: egui::Pos2) -> f32 {
    let along = b - a;
    ((point - a).dot(along) / along.length_sq().max(f32::EPSILON)).clamp(0.0, 1.0)
}

/// Where a point of the plate lands in the panel, or `None` when it is behind the camera.
pub(super) fn projector(
    camera: &OrbitCamera,
    viewport: egui::Rect,
) -> impl Fn(Vec3) -> Option<egui::Pos2> {
    let matrix = camera.view_projection(viewport.width() / viewport.height());
    move |point: Vec3| {
        let clip = matrix * point.extend(1.0);
        (clip.w > 0.0).then(|| {
            let ndc = clip.truncate() / clip.w;
            egui::Pos2::new(
                viewport.left() + (ndc.x * 0.5 + 0.5) * viewport.width(),
                viewport.top() + (0.5 - ndc.y * 0.5) * viewport.height(),
            )
        })
    }
}

/// Where the Cut tool's plane crosses the selected model, for the 3D pass to trace on its
/// surface.
pub(super) fn cut_line(window: &Window) -> Option<CutLine> {
    if *window.tool != Tool::Cut || window.tools.cut.mode != crate::cut::CutMode::Plane {
        return None;
    }
    let object = window.doc.scene.get(window.doc.scene.selected()?)?;
    let plane = object.visible.then(|| window.tools.cut.plane(object))?;
    Some(CutLine {
        normal: plane.normal,
        offset_mm: plane.offset_mm(),
        bounds: object.world_bounds()?,
    })
}

/// Draws the span over the models rather than into them: a measurement is chrome, and
/// putting it in the 3D pass would hide it inside the very feature being measured.
pub(super) fn draw_measure(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let measure = &window.tools.measure;
    if measure.target == Target::Planes {
        draw_planes(ui, window, viewport);
        return;
    }
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let accent = theme::colors().accent;
    let ends = [measure.start(), measure.span().map(|(_, to)| to)];
    for end in ends.into_iter().flatten().filter_map(&on_screen) {
        painter.circle_filled(end, MEASURE_END_R, accent);
    }

    let (Some((from, to)), Some(distance_mm)) = (measure.span(), measure.distance_mm()) else {
        return;
    };
    if measure.show_axes {
        draw_axis_legs(&painter, &on_screen, from, to);
    }
    let (line, middle, length_mm) = match measure.surface_path() {
        Some(path) => (path.points.clone(), path.halfway(), path.length_mm()),
        None => (vec![from, to], None, distance_mm),
    };
    let Some(line) = line.into_iter().map(&on_screen).collect::<Option<Vec<_>>>() else {
        return;
    };
    let middle = match (middle, line.as_slice()) {
        (Some(halfway), _) => on_screen(halfway),
        (None, [from, to]) => Some(from.lerp(*to, 0.5)),
        (None, _) => None,
    };
    let Some(middle) = middle else {
        return;
    };
    painter.add(egui::Shape::line(line, egui::Stroke::new(2.0, accent)));
    tag(
        &painter,
        middle,
        tr!("value-mm", value = format!("{length_mm:.2}")),
        accent,
    );
}

/// The span walked along X, then Y, then Z, each leg in its axis colour with its length.
fn draw_axis_legs(
    painter: &egui::Painter,
    on_screen: &impl Fn(Vec3) -> Option<egui::Pos2>,
    from: Vec3,
    to: Vec3,
) {
    let mut at = from;
    for axis in 0..3 {
        let mut next = at;
        next[axis] = to[axis];
        let colour = theme::colors().axis[axis];
        let leg = (on_screen(at), on_screen(next));
        if let (Some(a), Some(b)) = leg
            && (next[axis] - at[axis]).abs() > MEASURE_LEG_MIN_MM
        {
            painter.add(egui::Shape::dashed_line(
                &[a, b],
                egui::Stroke::new(1.5, colour),
                MEASURE_DASH,
                MEASURE_DASH * 0.6,
            ));
            let text = format!("{:.2}", next[axis] - at[axis]);
            tag(painter, a.lerp(b, 0.5), text, colour);
        }
        at = next;
    }
}

/// Washes the picked planes, and draws the gap square across from the first to the
/// second with what it measures.
fn draw_planes(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let measure = &window.tools.measure;
    for plane in measure.planes() {
        let Some(object) = window.doc.scene.get(plane.id).filter(|it| plane.is_on(it)) else {
            continue;
        };
        wash(
            &painter,
            &on_screen,
            object,
            &plane.faces,
            theme::scene().facet,
        );
    }
    let Some(gap) = measure.plane_gap() else {
        return;
    };
    let accent = theme::colors().accent;
    let (Some(from), Some(to)) = (on_screen(gap.from), on_screen(gap.to)) else {
        return;
    };
    painter.line_segment([from, to], egui::Stroke::new(2.0, accent));
    for end in [from, to] {
        painter.circle_filled(end, MEASURE_END_R, accent);
    }
    let text = match gap.is_parallel() {
        true => tr!("value-mm", value = format!("{:.2}", gap.gap_mm)),
        false => format!(
            "{:.1}°  {}",
            gap.angle_deg,
            tr!("value-mm", value = format!("{:.2}", gap.centres_mm))
        ),
    };
    tag(&painter, from.lerp(to, 0.5), text, accent);
}

/// A figure on a small plate of the panel colour, so it reads over any model.
pub(super) fn tag(painter: &egui::Painter, at: egui::Pos2, text: String, colour: egui::Color32) {
    let galley = painter.layout_no_wrap(text, theme::figures(11.5), colour);
    let plate = egui::Rect::from_center_size(at, galley.size() + egui::vec2(10.0, 6.0));
    painter.rect_filled(plate, theme::R_CONTROL, theme::colors().panel);
    painter.galley(plate.center() - galley.size() / 2.0, galley, colour);
}

/// Washes `faces` of `object` in `colour`, over the model.
fn wash(
    painter: &egui::Painter,
    on_screen: &impl Fn(Vec3) -> Option<egui::Pos2>,
    object: &SceneObject,
    faces: &[usize],
    colour: egui::Color32,
) {
    let matrix = object.transform.to_matrix();
    let mut mesh = egui::Mesh::default();
    for face in faces.iter().take(MAX_FACET_TRIANGLES) {
        let Some(corners) = object.mesh.faces.get(*face) else {
            continue;
        };
        let points = corners.map(|corner| {
            on_screen(matrix.transform_point3(object.mesh.vertices[corner as usize]))
        });
        let [Some(a), Some(b), Some(c)] = points else {
            continue;
        };
        let at = mesh.vertices.len() as u32;
        for point in [a, b, c] {
            mesh.colored_vertex(point, colour);
        }
        mesh.add_triangle(at, at + 1, at + 2);
    }
    painter.add(mesh);
}

/// The point the part Split cuts off is marked at, on the selected model.
pub(super) fn draw_part_mark(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(id) = window.doc.scene.selected() else {
        return;
    };
    let marked = window
        .doc
        .scene
        .get(id)
        .filter(|object| object.visible)
        .and_then(|object| window.tools.cut.marked_on(object));
    let Some(at) = marked.and_then(projector(&window.view.camera, viewport)) else {
        return;
    };
    let painter = ui.painter_at(viewport);
    let colors = theme::colors();
    painter.circle_filled(at, MEASURE_END_R + 1.0, colors.accent);
    painter.circle_stroke(
        at,
        MEASURE_END_R + 1.0,
        egui::Stroke::new(1.5, colors.text_high),
    );
}

/// The outline of the Cut tool's plane, a little wider than the selected model, so it can be
/// found where it misses the model; a tilted one turned about where it crosses its axis.
pub(super) fn draw_cut_plane(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(object) = window
        .doc
        .scene
        .selected()
        .and_then(|id| window.doc.scene.get(id))
        .filter(|object| object.visible)
    else {
        return;
    };
    let Some(bounds) = object.world_bounds() else {
        return;
    };
    let tool = &window.tools.cut;
    let (across, along) = match tool.state.axis {
        crate::scene::Axis::X => (1, 2),
        crate::scene::Axis::Y => (0, 2),
        crate::scene::Axis::Z => (0, 1),
    };
    let (pivot, tilt) = (tool.pivot_mm(object), tool.state.tilt());
    let size = bounds.maxs - bounds.mins;
    let margin = (size.max_element() * CUT_PLANE_MARGIN).max(CUT_PLANE_MARGIN_MIN_MM);
    let (lo, hi) = (bounds.mins - margin, bounds.maxs + margin);

    let on_screen = projector(&window.view.camera, viewport);
    let corners: Option<Vec<egui::Pos2>> = [(lo, lo), (hi, lo), (hi, hi), (lo, hi)]
        .into_iter()
        .map(|(u, v)| {
            let mut corner = pivot;
            corner[across] = u[across];
            corner[along] = v[along];
            on_screen(pivot + tilt * (corner - pivot))
        })
        .collect();
    let Some(corners) = corners else {
        return;
    };
    ui.painter_at(viewport).add(egui::Shape::closed_line(
        corners,
        egui::Stroke::new(1.0, theme::colors().accent.gamma_multiply(0.6)),
    ));
}

/// Washes the face a click would lay down, over the model, so the user sees which one.
pub(super) fn draw_facet(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(facet) = &window.tools.orient.facet else {
        return;
    };
    let Some(object) = window.doc.scene.get(facet.id) else {
        return;
    };
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    wash(
        &painter,
        &on_screen,
        object,
        &facet.faces,
        theme::scene().facet,
    );
}

/// Draws what the Edit mode is holding, over the models rather than into them: a stick as
/// a line and a joint as a dot, both in the picked colour.
pub(super) fn draw_picked(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);

    for picked in &window.tools.supports.picked {
        let Some(object) = window.doc.scene.get(picked.id) else {
            continue;
        };
        let matrix = object.transform.to_matrix();
        let Some(tree) = object.supports.frozen().get(picked.frozen) else {
            continue;
        };
        let at = |point: Vec3| on_screen(matrix.transform_point3(point));
        draw_part(&painter, tree, picked.part, at, theme::colors().picked);
    }
}

/// Draws the part of a support a press would take hold of, fainter than what is held, so
/// that the aim is seen before the button goes down.
pub(super) fn draw_aimed(ui: &egui::Ui, window: &Window, viewport: egui::Rect, pointer: &Pointer) {
    if pointer.primary_down || pointer.pan_button_down || !pointer.over_viewport {
        return;
    }
    let Some(cursor) = pointer.position.map(|at| egui::pos2(at.x, at.y)) else {
        return;
    };
    let Some(super::picking::Aimed { id, hit, .. }) = grab_under_cursor(window, viewport, cursor)
    else {
        return;
    };
    let Some(tree) = window
        .doc
        .scene
        .get(id)
        .and_then(|object| object.supports.trees().get(hit.tree))
    else {
        return;
    };
    // An open hand says a press here takes hold rather than turning the camera.
    ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
    let colour = theme::colors().picked.gamma_multiply(AIMED_OPACITY);
    // The trees an object hands out for picking already stand in plate coordinates.
    let on_screen = projector(&window.view.camera, viewport);
    draw_part(&ui.painter_at(viewport), tree, hit.part, on_screen, colour);
}

/// One part of `tree` as a line or a dot, through `at`, which puts a point of the tree's
/// own space on the screen.
fn draw_part(
    painter: &egui::Painter,
    tree: &SupportTree,
    part: Part,
    at: impl Fn(Vec3) -> Option<egui::Pos2>,
    colour: egui::Color32,
) {
    let ends = match part {
        Part::Node(node) => tree.nodes().get(node).map(|node| (node.position, None)),
        Part::Strut(child) => tree.nodes().get(child).and_then(|node| {
            let parent = node.parent?;
            Some((node.position, Some(tree.nodes()[parent].position)))
        }),
        Part::Trunk => Some((tree.root().position, Some(tree.landing().base))),
        Part::Foot => Some((tree.landing().base, None)),
    };
    let Some((from, to)) = ends else {
        return;
    };
    let Some(from) = at(from) else {
        return;
    };
    match to.and_then(at) {
        Some(to) => {
            painter.line_segment([from, to], egui::Stroke::new(PICKED_WIDTH, colour));
        }
        None if to.is_none() => {
            painter.circle_filled(from, PICKED_DOT_R, colour);
        }
        None => {}
    }
}
