//! The cuts between a painted model's parts in the view: marked over it with the borders of the
//! parts picked, a click choosing one and a drag carrying the points of the one chosen.

use core_geometry::{Vec2, Vec3};

use crate::cut::parts::{PartCut, PartsStep, PartsTool};
use crate::highlight::{EdgeMark, Highlight};
use crate::panels::{Window, section};
use crate::ui::theme;
use crate::viewport_input::Pointer;

use super::cut_parts::in_parts;
use super::overlays::projector;
use super::picking::{seen_near, surface_under};
use super::repair::segment_distance;

/// How near a cut on screen, or a point of the chosen one, a press takes it, points.
const GRAB_PX: f32 = 8.0;
const POINT_R: f32 = 4.0;
/// How wide the chosen cut is drawn where the model hides it, points.
const HIDDEN_W: f32 = 1.0;

/// The Parts mode's tool while it shows the cuts: past the Parts step of a painted model.
fn cuts_shown<'a>(window: &'a Window<'_>) -> Option<&'a PartsTool> {
    let (parts, object) = in_parts(window)?;
    let shown = parts.step != PartsStep::Parts && parts.painting(object).is_some();
    shown.then_some(parts)
}

/// The pieces of `cut` from each point to the next, round to the first.
fn pieces(cut: &PartCut) -> impl Iterator<Item = [Vec3; 2]> + '_ {
    let points = cut.points();
    let next = points.iter().cycle().skip(1);
    points.iter().zip(next).map(|(from, to)| [*from, *to])
}

/// The borders of the ticked parts, then past the Parts step every cut, the chosen one last
/// and wider; as far as the section leaves them shown.
pub(super) fn marked(window: &Window) -> Highlight {
    let mut highlight = Highlight::default();
    let Some((parts, object)) = in_parts(window) else {
        return highlight;
    };
    let Some(painting) = parts.painting(object) else {
        return highlight;
    };
    let (shown, colours) = (section::shown(window), theme::scene());
    let mut mark = |edges: &mut dyn Iterator<Item = [Vec3; 2]>, colour, width| {
        highlight.edges.push(EdgeMark {
            edges: edges.filter_map(|ends| shown.part_of(ends)).collect(),
            colour,
            width,
        });
    };
    let borders = (parts.checked.iter()).flat_map(|label| painting.border(*label));
    mark(&mut borders.copied(), colours.cut_loop, theme::CUT_LOOP_W);
    if let Some(parts) = cuts_shown(window) {
        let others = (parts.cuts.iter().enumerate())
            .filter(|(index, _)| parts.cuts.chosen != Some(*index))
            .flat_map(|(_, cut)| pieces(cut));
        mark(&mut { others }, colours.cut_loop, theme::CUT_LOOP_W);
        let chosen = (parts.cuts.chosen).and_then(|index| parts.cuts.get(index));
        let (colour, width) = (colours.cut_loop_chosen, theme::CUT_LOOP_CHOSEN_W);
        mark(&mut chosen.into_iter().flat_map(pieces), colour, width);
    }
    highlight
}

/// The cut nearest `cursor` on screen within [`GRAB_PX`] that the model does not hide, by index.
fn cut_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let parts = cuts_shown(window)?;
    let on_screen = projector(&window.view.camera, viewport);
    let seen = seen_near(window, viewport, cursor);
    let near = parts.cuts.iter().enumerate().filter_map(|(index, cut)| {
        let reach = pieces(cut)
            .filter(|[from, to]| seen((*from + *to) / 2.0))
            .filter_map(|[from, to]| {
                Some(segment_distance(cursor, on_screen(from)?, on_screen(to)?))
            })
            .min_by(f32::total_cmp)?;
        (reach <= GRAB_PX).then_some((index, reach))
    });
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// Chooses the cut under `cursor`, the view left where it is; answers whether one is there.
pub(super) fn choose_under_cursor(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
) -> bool {
    let near = cut_near(window, viewport, cursor);
    if near.is_some() {
        window.tools.cut.parts.cuts.chosen = near;
    }
    near.is_some()
}

/// The point of the chosen cut nearest `cursor` on screen within [`GRAB_PX`], by index.
fn point_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let parts = cuts_shown(window).filter(|parts| parts.step == PartsStep::Cuts)?;
    let cut = parts.cuts.get(parts.cuts.chosen?)?;
    let on_screen = projector(&window.view.camera, viewport);
    let seen = seen_near(window, viewport, cursor);
    let points = cut.points().iter().enumerate();
    let near = (points.filter(|(_, point)| seen(**point))).filter_map(|(index, point)| {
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
    // A press that stays put is a click, which leaves the cut as it was found.
    if pointer.delta != Vec2::ZERO
        && let Some((_, hit)) = surface_under(window, viewport, cursor)
    {
        let cuts = &mut window.tools.cut.parts.cuts;
        cuts.move_point((cut, point), hit.point);
    }
    true
}

/// The chosen cut over the model, seen faintly where it is hidden, and at Cuts its points.
pub(super) fn draw_chosen(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let Some(parts) = cuts_shown(window) else {
        return;
    };
    let Some(cut) = (parts.cuts.chosen).and_then(|index| parts.cuts.get(index)) else {
        return;
    };
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let colour = theme::scene().cut_loop_chosen;
    for [from, to] in pieces(cut) {
        if let (Some(from), Some(to)) = (on_screen(from), on_screen(to)) {
            painter.line_segment([from, to], egui::Stroke::new(HIDDEN_W, colour));
        }
    }
    if parts.step == PartsStep::Cuts {
        for at in cut.points().iter().filter_map(|point| on_screen(*point)) {
            painter.circle_filled(at, POINT_R, colour);
        }
    }
}

#[cfg(test)]
mod tests;
