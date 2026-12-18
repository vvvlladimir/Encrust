//! The handles on the parts of supports picked: arrows and squares along the plate's axes, which
//! carry them as a drag on the part does, only held to a line or a plane.

use core_geometry::Vec3;
use core_supports::{Profiles, rises};

use crate::gizmo::GizmoDrag;
use crate::panels::Window;
use crate::supports::Picked;

use super::super::gizmo_drag::draw_gizmo_drag;
use super::super::picking::grab_under_cursor;
use super::super::{over_stage, paint, put_gizmo_away};
use super::carry::{aim, carry_at, lone_tip, part_position, put_tip};

/// Draws the handles on what is picked and carries it where they are dragged; they are away
/// while it is carried by the part itself.
pub(in crate::panels::viewport_panel) fn show_handles(
    ui: &egui::Ui,
    window: &mut Window,
    viewport: egui::Rect,
) {
    let down = ui.input(|input| input.pointer.primary_down());
    let Some((at, rises)) = stand(window, down).filter(|_| !gives_way(ui, window, viewport)) else {
        put_gizmo_away(window);
        return;
    };
    let over = over_stage(ui, viewport);
    let was_moving = window.view.gizmo.drag().is_some();
    let asked = (window.view.gizmo).show_steps(&over, viewport, &window.view.camera, at, rises);
    draw_gizmo_drag(&over, window, viewport);
    let (Some(by), Some(GizmoDrag::Move { from, .. })) = (asked, window.view.gizmo.drag()) else {
        return;
    };
    if !was_moving {
        window.tools.supports.carry = Some(carry_at(window, from, false));
    }
    carry_by(window, by);
}

/// Where the handles stand, the middle of the parts picked, plate mm, and whether any of those
/// moves up and down; `None` while they are not shown.
fn stand(window: &Window, down: bool) -> Option<(Vec3, bool)> {
    let (carried, dragged) = (
        window.tools.supports.carry.is_some(),
        window.view.gizmo.drag().is_some(),
    );
    // Carried by the part itself, or a model's drag that Supports was opened in the middle of.
    let not_theirs = (carried && !dragged) || (dragged && !carried && down);
    if not_theirs || window.view.options.modal() || paint::paints_shown(window) {
        return None;
    }
    let picked = || {
        let picked = window.tools.supports.picked.iter();
        picked.filter(|picked| shown(window, picked))
    };
    let parts: Vec<Vec3> = picked()
        .filter_map(|picked| part_position(window.doc, *picked))
        .collect();
    if parts.is_empty() {
        return None;
    }
    let middle = parts.iter().sum::<Vec3>() / parts.len() as f32;
    let rises = picked().any(|picked| picked_rises(window, picked) == Some(true));
    Some((middle, rises))
}

/// Whether a Shift press here adds another part to what is picked, which the handles over it
/// would otherwise take.
fn gives_way(ui: &egui::Ui, window: &Window, viewport: egui::Rect) -> bool {
    let (shift, cursor) = ui.input(|input| (input.modifiers.shift, input.pointer.hover_pos()));
    if !shift || window.view.gizmo.drag().is_some() {
        return false;
    }
    let aimed = cursor.and_then(|cursor| grab_under_cursor(window, viewport, cursor));
    aimed.is_some_and(|aimed| {
        let frozen = (window.doc.scene.get(aimed.id))
            .and_then(|object| object.supports.frozen_of(aimed.hit.tree));
        !window.tools.supports.picked.iter().any(|picked| {
            (picked.id, Some(picked.frozen), picked.part) == (aimed.id, frozen, aimed.hit.part)
        })
    })
}

/// Whether the model `picked` is on is drawn.
fn shown(window: &Window, picked: &Picked) -> bool {
    (window.doc.scene.get(picked.id)).is_some_and(|object| object.visible)
}

/// Whether a step up or down moves `picked`; `None` once it is gone.
fn picked_rises(window: &Window, picked: &Picked) -> Option<bool> {
    let object = window.doc.scene.get(picked.id)?;
    let tree = object.supports.frozen().get(picked.frozen)?;
    let table = window.tools.supports.table_for(object);
    let profiles = Profiles::new(&table)?;
    Some(rises(tree, picked.part, &object.support_placed(), profiles))
}

/// Carries what is held `by` from where the press found it: a lone tip along the face it holds,
/// anything else as far as it may stand.
fn carry_by(window: &mut Window, by: Vec3) {
    let Some(carry) = &window.tools.supports.carry else {
        return;
    };
    let (from, aimed) = (carry.from, carry.aimed);
    match lone_tip(window) {
        Some(tip) => put_tip(window, tip, &[from + by]),
        None if aimed != by => aim(window, by),
        None => {}
    }
}
