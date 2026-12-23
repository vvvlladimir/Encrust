use core_geometry::{Mat4, Quat, Transform, Vec3};
use transform_gizmo_egui::math::{DMat4, DQuat, DVec3, Transform as GizmoTransform};
use transform_gizmo_egui::prelude::mint;
use transform_gizmo_egui::{
    EnumSet, Gizmo, GizmoConfig, GizmoDrawData, GizmoExt as _, GizmoInteraction, GizmoMode,
    GizmoOrientation, GizmoResult, GizmoVisuals,
};

use crate::camera::OrbitCamera;
use crate::pick::crossing;
use crate::ui::theme;

mod steps;

/// Length of the arrows and radius of the rings, points. The rings sit well inside the
/// arrows so each handle reads on its own; the crate draws both kinds at one size.
const ARROW_SIZE: f32 = 100.0;
const RING_SIZE: f32 = 52.0;

/// Steps a drag keeps to while Shift is held: whole millimetres and 15° turns.
const SNAP_MM: f32 = 1.0;
const SNAP_ANGLE: f32 = std::f32::consts::PI / 12.0;

/// How far the rings reach from the pivot on screen, points; what is written there is moved
/// out of their way.
pub const HANDLES_REACH: f32 = RING_SIZE + 8.0;

/// A drag is read as along an axis when its direction is within about 2.5° of it.
const ALONG_AXIS_DOT: f32 = 0.999;

fn arrows() -> EnumSet<GizmoMode> {
    GizmoMode::TranslateX | GizmoMode::TranslateY | GizmoMode::TranslateZ
}

fn rings() -> EnumSet<GizmoMode> {
    GizmoMode::RotateX | GizmoMode::RotateY | GizmoMode::RotateZ
}

/// Thicker once a finger has touched the window: it covers what it presses, and a handle is
/// taken from half its thickness and 5 points off its line.
fn visuals(size: f32, by_finger: bool) -> GizmoVisuals {
    let [x_color, y_color, z_color] = theme::scene().gizmo;
    GizmoVisuals {
        x_color,
        y_color,
        z_color,
        s_color: theme::colors().knob,
        inactive_alpha: 0.65,
        highlight_color: Some(theme::scene().gizmo_hot),
        stroke_width: if by_finger { 7.0 } else { 3.5 },
        gizmo_size: size,
        ..GizmoVisuals::default()
    }
}

/// The move and rotate handles drawn over the selected objects: arrows, the circle between
/// them and a smaller set of rings on the same pivot, as three gizmos of the crate's.
///
/// Drawn by `transform-gizmo-egui` as ordinary egui shapes on top of the viewport, not by
/// our wgpu pipelines; see `docs/decisions/0017-transform-gizmo-crate.md`.
#[derive(Default)]
pub struct TransformGizmo {
    arrows: Gizmo,
    /// Only drawn and lit by the crate, which would move it in the screen's plane; the
    /// slide across the plate is ours.
    circle: Gizmo,
    rings: Gizmo,
    /// The arrows and squares a part of a support is carried by; see [`Self::show_steps`].
    steps: Gizmo,
    drag: Option<GizmoDrag>,
    slide: Option<Slide>,
    pub axes: Axes,
}

/// What a drag on the handles has done since it began, for the viewport to show beside it.
/// An axis is 0 for X, 1 for Y, 2 for Z, in the frame the handles follow.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum GizmoDrag {
    /// The pivot left `from` and has moved `by` on the plate, mm; no axis for the circle.
    /// `reading_mm` is how far along the arrow, signed, or how far at all for the circle.
    Move {
        from: Vec3,
        by: Vec3,
        axis: Option<usize>,
        reading_mm: f32,
    },
    /// Turned on the ring of `axis`, counter-clockwise looking down it.
    Turn { axis: Option<usize>, by_deg: f32 },
}

/// A drag on the circle: the cursor read on the plane through `grabbed` square to `normal`,
/// plate mm, and only what it moves across the plate kept.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Slide {
    grabbed: Vec3,
    normal: Vec3,
}

/// Which axes the handles, the turn buttons and the size fields follow.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Axes {
    /// The plate's.
    #[default]
    Global,
    /// The model's own, turned with it.
    Local,
}

impl TransformGizmo {
    /// A handle is hovered or being dragged. Carried over from the last frame, because
    /// the gizmo is drawn after the input that has to yield to it is read.
    pub fn is_focused(&self) -> bool {
        self.slide.is_some()
            || self.arrows.is_focused()
            || self.circle.is_focused()
            || self.rings.is_focused()
            || self.steps.is_focused()
    }

    /// Lets go of every handle on a frame they are not shown, as when what they stood on has
    /// left the plate: what they held last would keep the pointer from the plate.
    pub fn put_away(&mut self) {
        if self.drag.is_none() && !self.is_focused() {
            return;
        }
        self.drag = None;
        self.put_away_turning();
        let_go(&mut self.steps);
    }

    /// Lets go of the handles a model is moved and turned by, and of no others.
    fn put_away_turning(&mut self) {
        self.slide = None;
        for gizmo in [&mut self.arrows, &mut self.circle, &mut self.rings] {
            let_go(gizmo);
        }
    }

    /// The drag under way, if any; the gizmo not being dragged is hidden until it ends.
    pub fn drag(&self) -> Option<GizmoDrag> {
        self.drag
    }

    /// Draws the handles over `placements` and returns where the user dragged them to,
    /// on the frames where they dragged. Several placements move as one body:
    /// the crate puts the handles on their shared pivot.
    pub fn show(
        &mut self,
        ui: &egui::Ui,
        viewport: egui::Rect,
        camera: &OrbitCamera,
        placements: &[Transform],
    ) -> Option<Vec<Transform>> {
        let pressed = self.start_anew(ui);
        // A drag the steps had hold of is no drag of the models.
        if self.steps.is_focused() {
            self.drag = None;
            let_go(&mut self.steps);
        }
        if viewport.width() <= 0.0 || viewport.height() <= 0.0 {
            return None;
        }

        let snapping = ui.input(|input| input.modifiers.shift);
        let by_finger = ui.input(egui::InputState::has_touch_screen);
        let seen = seen(viewport, camera, snapping, ui.ctx().pixels_per_point());
        self.configure(seen, by_finger);

        let targets: Vec<GizmoTransform> = placements.iter().copied().map(into_gizmo).collect();
        if self.slide.is_some() || self.drag.is_none() {
            self.show_circle(ui, viewport, &targets);
            if pressed && self.circle.is_focused() {
                let cursor = ui.input(|input| input.pointer.hover_pos());
                self.slide =
                    cursor.and_then(|cursor| grab(camera, viewport, cursor, centre(placements)));
            }
        }
        if let Some(slide) = self.slide {
            let cursor = ui.input(|input| input.pointer.hover_pos());
            let now = cursor
                .and_then(|cursor| crossing(camera, viewport, cursor, slide.grabbed, slide.normal));
            return Some(self.slid(slide, now, placements, snapping));
        }
        self.drag_handles(ui, &targets, placements)
    }

    /// Forgets a drag that is over, which may have ended on a frame the handles were not shown;
    /// a fresh press starts anew. Answers whether this frame is one.
    fn start_anew(&mut self, ui: &egui::Ui) -> bool {
        let (pressed, down) = ui.input(|input| {
            let pointer = &input.pointer;
            (pointer.primary_pressed(), pointer.primary_down())
        });
        if pressed || !down {
            self.drag = None;
            self.slide = None;
        }
        pressed
    }

    /// The arrows and rings, which the crate drags; the circle has taken no press.
    fn drag_handles(
        &mut self,
        ui: &egui::Ui,
        targets: &[GizmoTransform],
        placements: &[Transform],
    ) -> Option<Vec<Transform>> {
        // Where an arrow crosses a ring both can take the press; the arrow wins.
        let turned = (!matches!(self.drag, Some(GizmoDrag::Move { .. })))
            .then(|| self.rings.interact(ui, targets))
            .flatten();
        let moved = (!matches!(self.drag, Some(GizmoDrag::Turn { .. })))
            .then(|| self.arrows.interact(ui, targets))
            .flatten();
        let Some((result, placed)) = moved.or(turned) else {
            // The crate skips a frame's result when the cursor leaves its plane, mid-drag;
            // the held button, not the result, says when the drag ends.
            self.drag = self
                .drag
                .filter(|_| ui.input(|input| input.pointer.primary_down()));
            return None;
        };
        let placed: Vec<Transform> = placements
            .iter()
            .zip(placed.into_iter().map(from_gizmo))
            .map(|(was, now)| carried(*was, now))
            .collect();
        let from = match self.drag {
            Some(GizmoDrag::Move { from, .. }) => from,
            _ => centre(placements),
        };
        self.drag = read(result, from, centre(&placed));
        Some(placed)
    }

    /// Moves `placements` by where the cursor now crosses the slide's plane, `now`, at their
    /// height; with no crossing, the cursor toward the horizon, they hold where they are.
    fn slid(
        &mut self,
        slide: Slide,
        now: Option<Vec3>,
        placements: &[Transform],
        snapping: bool,
    ) -> Vec<Transform> {
        let from = match self.drag {
            Some(GizmoDrag::Move { from, .. }) => from,
            _ => centre(placements),
        };
        let gone = centre(placements) - from;
        let total = now.map_or(gone, |now| across_plate(now - slide.grabbed, snapping));
        let step = total - gone;
        self.drag = Some(moved(from, total, total));
        placements
            .iter()
            .map(|placement| Transform {
                translation: placement.translation + step,
                ..*placement
            })
            .collect()
    }

    /// Draws the circle over `targets`, lit under the cursor. The crate is never told of a
    /// drag, so the circle stands where the models are.
    fn show_circle(&mut self, ui: &egui::Ui, viewport: egui::Rect, targets: &[GizmoTransform]) {
        let cursor = ui
            .input(|input| input.pointer.hover_pos())
            .unwrap_or_default();
        let hovered = ui.rect_contains_pointer(viewport);
        let interaction = GizmoInteraction {
            cursor_pos: (cursor.x, cursor.y),
            hovered,
            drag_started: false,
            dragging: false,
        };
        self.circle.update(interaction, targets);
        paint(ui, viewport, self.circle.draw());
    }

    /// Points the gizmos at the view `seen`, their handles sized for a finger or a cursor.
    fn configure(&mut self, seen: GizmoConfig, by_finger: bool) {
        let orientation = match self.axes {
            Axes::Global => GizmoOrientation::Global,
            Axes::Local => GizmoOrientation::Local,
        };
        let config = |modes, size| GizmoConfig {
            modes,
            orientation,
            visuals: visuals(size, by_finger),
            ..seen
        };
        self.rings.update_config(config(rings(), RING_SIZE));
        self.arrows.update_config(config(arrows(), ARROW_SIZE));
        let circle = GizmoMode::TranslateView.into();
        self.circle.update_config(config(circle, ARROW_SIZE));
    }
}

/// What every handle shares: the camera's view of `viewport`, and the steps while `snapping`.
fn seen(
    viewport: egui::Rect,
    camera: &OrbitCamera,
    snapping: bool,
    pixels_per_point: f32,
) -> GizmoConfig {
    let aspect = viewport.width() / viewport.height();
    GizmoConfig {
        view_matrix: row_matrix(camera.view()),
        projection_matrix: row_matrix(camera.projection(aspect)),
        viewport,
        pixels_per_point,
        snapping,
        snap_angle: SNAP_ANGLE,
        snap_distance: SNAP_MM,
        ..GizmoConfig::default()
    }
}

/// Tells `gizmo` the pointer is elsewhere and nothing is dragged.
fn let_go(gizmo: &mut Gizmo) {
    let idle = GizmoInteraction {
        cursor_pos: (0.0, 0.0),
        hovered: false,
        drag_started: false,
        dragging: false,
    };
    gizmo.update(idle, &[]);
}

/// The slide a press at `cursor` starts on the circle over `pivot`: read on the plate's level
/// through the pivot, or, the view too flat for that, on the upright plane facing the camera.
fn grab(
    camera: &OrbitCamera,
    viewport: egui::Rect,
    cursor: egui::Pos2,
    pivot: Vec3,
) -> Option<Slide> {
    let facing = camera.sight_to(pivot) - pivot;
    let upright = Vec3::new(facing.x, facing.y, 0.0).normalize_or_zero();
    [Vec3::Z, upright].into_iter().find_map(|normal| {
        let grabbed = crossing(camera, viewport, cursor, pivot, normal)?;
        Some(Slide { grabbed, normal })
    })
}

/// `total` across the plate alone, in whole steps while `snapping`.
fn across_plate(total: Vec3, snapping: bool) -> Vec3 {
    let across = Vec3::new(total.x, total.y, 0.0);
    if snapping {
        (across / SNAP_MM).round() * SNAP_MM
    } else {
        across
    }
}

/// What the crate hands to draw, painted over `viewport` as it would paint it itself.
fn paint(ui: &egui::Ui, viewport: egui::Rect, drawn: GizmoDrawData) {
    let vertices = drawn
        .vertices
        .into_iter()
        .zip(drawn.colors)
        .map(|([x, y], [r, g, b, a])| egui::epaint::Vertex {
            pos: egui::pos2(x, y),
            uv: egui::Pos2::default(),
            color: egui::Rgba::from_rgba_premultiplied(r, g, b, a).into(),
        })
        .collect();
    ui.painter_at(viewport).add(egui::Mesh {
        indices: drawn.indices,
        vertices,
        ..egui::Mesh::default()
    });
}

/// Where the crate stands the handles over `placements`: the mean of their positions.
pub fn centre(placements: &[Transform]) -> Vec3 {
    let sum: Vec3 = placements
        .iter()
        .map(|placement| placement.translation)
        .sum();
    sum / placements.len().max(1) as f32
}

/// The drag the crate reports, for a pivot that left `from` and stands at `now`. The crate
/// gives a move and a ring's axis in the frame the handles follow, and turns by minus `total`.
fn read(result: GizmoResult, from: Vec3, now: Vec3) -> Option<GizmoDrag> {
    match result {
        GizmoResult::Translation { total, .. } => Some(moved(from, now - from, from_vector(total))),
        GizmoResult::Rotation { axis, total, .. } => {
            let normal = from_vector(axis);
            let ring = along_axis(normal);
            let sign = ring.map_or(1.0, |index| normal[index].signum());
            Some(GizmoDrag::Turn {
                axis: ring,
                by_deg: -(total as f32).to_degrees() * sign,
            })
        }
        GizmoResult::Scale { .. } | GizmoResult::Arcball { .. } => None,
    }
}

/// A move of the pivot from `from` by `by`, read by `total`: along the arrow it lies on,
/// signed, or how far at all.
fn moved(from: Vec3, by: Vec3, total: Vec3) -> GizmoDrag {
    let axis = along_axis(total);
    GizmoDrag::Move {
        from,
        by,
        axis,
        reading_mm: axis.map_or(total.length(), |index| total[index]),
    }
}

/// Which of X, Y and Z `direction` lies along, either way.
fn along_axis(direction: Vec3) -> Option<usize> {
    let direction = direction.try_normalize()?;
    (0..3).find(|&index| direction[index].abs() > ALONG_AXIS_DOT)
}

/// `was` where the crate put it. The crate knows a turn and a scale but not a stretch along
/// the plate, so what it did is taken as a turn of the whole body and a move.
fn carried(was: Transform, now: Transform) -> Transform {
    Transform {
        translation: now.translation,
        ..was.turned(now.rotation * was.rotation.inverse())
    }
}

/// The gizmo works in f64 and takes its matrices row by row, where `glam` stores columns.
fn row_matrix(matrix: Mat4) -> mint::RowMatrix4<f64> {
    DMat4::from_cols_array(&matrix.to_cols_array().map(f64::from)).into()
}

fn into_gizmo(transform: Transform) -> GizmoTransform {
    GizmoTransform::from_scale_rotation_translation(
        into_vector(transform.scale),
        DQuat::from_xyzw(
            f64::from(transform.rotation.x),
            f64::from(transform.rotation.y),
            f64::from(transform.rotation.z),
            f64::from(transform.rotation.w),
        ),
        into_vector(transform.translation),
    )
}

fn from_gizmo(transform: GizmoTransform) -> Transform {
    Transform::from_scale_rotation_translation(
        from_vector(transform.scale),
        // The gizmo accumulates rotations in f64 and hands back a quaternion that has
        // drifted off unit length by the time it reaches f32.
        Quat::from_xyzw(
            transform.rotation.v.x as f32,
            transform.rotation.v.y as f32,
            transform.rotation.v.z as f32,
            transform.rotation.s as f32,
        )
        .normalize(),
        from_vector(transform.translation),
    )
}

fn into_vector(value: Vec3) -> DVec3 {
    DVec3::new(f64::from(value.x), f64::from(value.y), f64::from(value.z))
}

fn from_vector(value: mint::Vector3<f64>) -> Vec3 {
    Vec3::new(value.x as f32, value.y as f32, value.z as f32)
}

#[cfg(test)]
mod tests;
