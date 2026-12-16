//! What a click on the plate does in each tool, and what a press takes hold of.

use super::*;

/// A click does what the tool says; a double click frames the plate.
pub(super) fn answer_clicks(
    ui: &egui::Ui,
    window: &mut Window,
    rect: egui::Rect,
    (pointer, clicked): (&Pointer, bool),
) {
    if clicked && let Some(position) = pointer.position {
        click(ui, window, rect, egui::Pos2::new(position.x, position.y));
    }
    if pointer.over_viewport
        && ui.input(|i| i.pointer.button_double_clicked(PointerButton::Primary))
    {
        frame_view(
            &window.doc.scene,
            &window.doc.plate,
            &mut window.view.camera,
        );
    }
}

/// What a click on the plate does, which is the tool's to say.
fn click(ui: &egui::Ui, window: &mut Window, rect: egui::Rect, cursor: egui::Pos2) {
    if super::overview::click(window, rect, cursor) {
        return;
    }
    if picks_instead(ui) {
        select_under_cursor(window, rect, cursor, true);
        return;
    }
    let picking = *window.tool == Tool::Position;
    if !picking && takes_the_pick(window, rect, cursor) {
        return;
    }
    match *window.tool {
        // A brush stroke has already painted whatever the click landed on.
        _ if paint::paints_shown(window) => {}
        // Alt is the opposite of a click in modelling tools; other buttons belong to the camera.
        Tool::Paint if window.tools.supports.placing.paints() => {}
        Tool::Relief if window.tools.relief.paints() => {}
        Tool::Paint if ui.input(|input| input.modifiers.alt) => {
            remove_support_under_cursor(window, rect, cursor);
        }
        Tool::Paint => {
            let line = ui.input(|input| input.modifiers.shift);
            place_support_under_cursor(window, rect, cursor, line);
        }
        // Grow waits for a pick (ADR 0485): a click on a model picks it, one on a support
        // was the drag's to take.
        Tool::Supports if picks_the_model(window, rect, cursor) => {
            select_under_cursor(window, rect, cursor, false);
        }
        // The drag has already taken hold of whatever part the press landed on.
        Tool::Supports => {}
        Tool::Hollow if ui.input(|input| input.modifiers.alt) => {
            remove_blocker_under_cursor(window, rect, cursor);
        }
        Tool::Hollow => {
            let rod = ui.input(|input| input.modifiers.shift);
            place_blocker_under_cursor(window, rect, cursor, rod);
        }
        Tool::Drain if ui.input(|input| input.modifiers.alt) => {
            remove_drain_under_cursor(window, rect, cursor);
        }
        Tool::Drain if window.tools.drain.placing == Placing::Channel => {
            add_channel_point_under_cursor(window, rect, cursor);
        }
        Tool::Drain => place_drain_under_cursor(window, rect, cursor),
        Tool::Relief if window.tools.relief.mode == ReliefMode::Text => {
            text::stamp_text_under_cursor(window, rect, cursor);
        }
        Tool::Measure => {
            let alt = ui.input(|input| input.modifiers.alt);
            measure_under_cursor(window, rect, cursor, alt);
        }
        // A brush stroke has already painted whatever the click landed on.
        Tool::Position if window.tools.orient.picking_face => {
            lay_face_under_cursor(window, rect, cursor);
        }
        Tool::Cut => {
            let alt = ui.input(|input| input.modifiers.alt);
            click_cut(window, rect, cursor, alt);
        }
        Tool::Repair if paint::picks_edges(window) => {
            repair::pick_edge(ui.ctx(), window, rect, cursor)
        }
        // The brush has already picked whatever faces the click landed on.
        Tool::Repair if paint::picks_faces(window) => {}
        _ => select_under_cursor(window, rect, cursor, false),
    }
}

/// What a click on the plate does with the Cut tool: a fixing, a point of a line, a cut or a
/// part under it, or else the model.
fn click_cut(window: &mut Window, rect: egui::Rect, cursor: egui::Pos2, alt: bool) {
    let taken = if cut_spots::places(window) {
        cut_spots::click(window, rect, cursor, alt)
    } else if cut_through::picks_through(window) {
        cut_through::pick_under_cursor(window, rect, cursor);
        true
    } else if cut_line::draws_line(window) {
        cut_line::add_line_point_under_cursor(window, rect, cursor, alt);
        true
    } else if cut_parts::picks_part(window) {
        let taken = cut_loops::click(window, rect, cursor, alt)
            || cut_parts::pick_part_under_cursor(window, rect, cursor);
        taken || window.tools.cut.parts.step == PartsStep::Parts
    } else if window.tools.cut.mode == CutMode::Parts && window.tools.cut.picking_part {
        mark_part_under_cursor(window, rect, cursor);
        true
    } else {
        false
    };
    if !taken {
        select_under_cursor(window, rect, cursor, false);
    }
}

/// Whether a press has taken hold of a fixing, a point of a line or a point of a cut, which
/// then neither turns the camera nor slides it.
pub(super) fn holds_cut_point(window: &mut Window, rect: egui::Rect, pointer: &Pointer) -> bool {
    cut_spots::drag(window, rect, pointer)
        || cut_line::drag_line_point(window, rect, pointer)
        || cut_loops::drag_cut_point(window, rect, pointer)
}

/// Whether `tool` reads a shift press that stays put as a click — a line of supports, a rod
/// of blockers; elsewhere shift pans.
pub(super) fn reads_shift_click(tool: Tool, tools: &Tools) -> bool {
    match tool {
        Tool::Paint => !tools.supports.placing.paints(),
        Tool::Hollow => true,
        _ => false,
    }
}

/// Whether this click adds the model under it to the selection or takes it out, in every
/// tool: Cmd held, or Ctrl off a Mac.
pub(super) fn picks_instead(ui: &egui::Ui) -> bool {
    ui.input(|input| input.modifiers.command)
}

/// Whether a click in Supports picks the model under it: only while nothing is picked, and
/// never through a support the press took hold of.
pub(super) fn picks_the_model(window: &Window, rect: egui::Rect, cursor: egui::Pos2) -> bool {
    !window.doc.scene.has_selection()
        && super::picking::grab_under_cursor(window, rect, cursor).is_none()
}
