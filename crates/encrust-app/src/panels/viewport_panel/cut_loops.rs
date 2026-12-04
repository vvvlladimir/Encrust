//! The cuts between a painted model's parts in the view: marked over it with the borders of the
//! parts picked, a click choosing one and a drag carrying the points of the one chosen.

use core_geometry::{Vec2, Vec3};

use crate::cut::parts::{JointsFor, PartCut, PartsStep, PartsTool};
use crate::highlight::{EdgeMark, Highlight};
use crate::job::FitRead;
use crate::panels::{Window, section};
use crate::pick::sight_blocked;
use crate::ui::theme;
use crate::viewport_input::Pointer;

use super::cut_line::{GRAB_PX, POINT_R};
use super::cut_parts::in_parts;
use super::on_line::on_line;
use super::overlays::projector;
use super::picking::{seen_near, surface_under};

/// The Parts mode's tool while it shows the cuts: past the Parts step of a painted model.
fn cuts_shown<'a>(window: &'a Window<'_>) -> Option<&'a PartsTool> {
    let (parts, object) = in_parts(window)?;
    let shown = parts.step != PartsStep::Parts && parts.painting(object).is_some();
    shown.then_some(parts)
}

/// The borders of the ticked parts at the Parts step, and past it every cut instead, all in the Line
/// mode's style, a cut whose seam takes no joint at all in the refused red; as far as the
/// section leaves them shown.
pub(super) fn marked(window: &Window) -> Highlight {
    let mut highlight = Highlight::default();
    let Some((parts, object)) = in_parts(window) else {
        return highlight;
    };
    let Some(painting) = parts.painting(object) else {
        return highlight;
    };
    let shown = section::shown(window);
    let mut mark = |edges: Vec<[Vec3; 2]>, colour| {
        highlight.edges.push(EdgeMark {
            edges: (edges.into_iter())
                .filter_map(|ends| shown.part_of(ends))
                .collect(),
            colour,
            width: theme::CUT_LINE_W,
        });
    };
    let Some(parts) = cuts_shown(window) else {
        let borders = parts.checked.iter();
        let edges = borders.flat_map(|label| painting.drawn().border(*label));
        mark(edges.copied().collect(), theme::scene().cut_line);
        return highlight;
    };
    // A cut whose seam takes no joint at all has none to draw in red, so the cut is.
    let plain: Vec<bool> = (parts.reads_shown())
        .map(|read| matches!(read, FitRead::Unjoined(_)))
        .collect();
    let (left_plain, joined): (Vec<_>, Vec<_>) = (parts.cuts.iter().enumerate())
        .partition(|(index, _)| plain.get(*index).copied().unwrap_or(false));
    mark(edges_of(&joined), theme::scene().cut_line);
    mark(edges_of(&left_plain), theme::scene().refused);
    highlight
}

fn edges_of(cuts: &[(usize, &PartCut)]) -> Vec<[Vec3; 2]> {
    cuts.iter().flat_map(|(_, cut)| cut.pieces()).collect()
}

/// The cut nearest `cursor` on screen within [`GRAB_PX`] that the model does not hide, by index.
fn cut_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let parts = cuts_shown(window)?;
    let near = parts.cuts.iter().enumerate().filter_map(|(index, cut)| {
        let on = on_line(window, (viewport, cursor), cut.pieces())?;
        Some((index, on.reach))
    });
    near.min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(index, _)| index)
}

/// A click past the Parts step: on a point of the chosen cut with `alt` it takes the point
/// away, on its line it puts one down there, and on another cut chooses that, the view left
/// where it is. Answers whether it was any of them.
pub(super) fn click(
    window: &mut Window,
    viewport: egui::Rect,
    cursor: egui::Pos2,
    alt: bool,
) -> bool {
    let chosen = window.tools.cut.parts.cuts.chosen;
    if let (Some(cut), Some(point)) = (chosen, point_near(window, viewport, cursor)) {
        if alt {
            window.tools.cut.parts.remove_point((cut, point));
        }
        return true;
    }
    let Some(near) = cut_near(window, viewport, cursor) else {
        return false;
    };
    let cuts = &window.tools.cut.parts.cuts;
    let on = (cuts.get(near).filter(|_| chosen == Some(near) && !alt))
        .and_then(|cut| on_line(window, (viewport, cursor), cut.pieces()));
    let parts = &mut window.tools.cut.parts;
    match on {
        Some(on) => parts.insert_point(near, on.piece, on.point),
        None => {
            parts.cuts.chosen = Some(near);
            parts.joints_for = JointsFor::Chosen;
        }
    }
    true
}

/// The point of the chosen cut nearest `cursor` on screen within [`GRAB_PX`], by index.
fn point_near(window: &Window, viewport: egui::Rect, cursor: egui::Pos2) -> Option<usize> {
    let parts = cuts_shown(window)?;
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
        let parts = &mut window.tools.cut.parts;
        parts.move_point((cut, point), hit.point);
    }
    true
}

/// The points of the chosen cut to carry it by, those the model does not hide.
pub(super) fn draw_points(ui: &egui::Ui, window: &Window, viewport: egui::Rect) {
    let chosen = cuts_shown(window).and_then(|parts| parts.cuts.get(parts.cuts.chosen?));
    let Some(cut) = chosen else {
        return;
    };
    let on_screen = projector(&window.view.camera, viewport);
    let painter = ui.painter_at(viewport);
    let shown = section::shown(window);
    for point in cut.points() {
        let eye = window.view.camera.sight_to(*point);
        if let Some(at) = on_screen(*point)
            && !sight_blocked(&window.doc.scene, eye, *point, shown)
        {
            painter.circle_filled(at, POINT_R, theme::scene().cut_line);
        }
    }
}

#[cfg(test)]
mod tests;
