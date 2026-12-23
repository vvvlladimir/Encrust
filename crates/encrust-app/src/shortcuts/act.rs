//! What each action does to the window.

use crate::i18n::tr;
use crate::panels::{
    Window, ask_home, duplicate_selection, frame_view, section, slice_this_plate, toggle_settings,
};
use crate::status::Status;
use crate::workspace::Tool;

use super::Action;

/// Esc over the Machine and resin window: the question or the calculator over it first,
/// then the window itself.
fn leave_machines(machine: &mut crate::state::Machine) {
    let settings = &mut machine.settings;
    if std::mem::take(&mut settings.reset_unreadable) || settings.calculators.open.take().is_some()
    {
        return;
    }
    settings.close_machines();
}

/// Esc answers a question over the window with no, and closes the window when none is asked.
fn leave_settings(machine: &mut crate::state::Machine) {
    let settings = &mut machine.settings;
    if !std::mem::take(&mut settings.reset_unreadable) && settings.leaving.take().is_none() {
        settings.close();
    }
}

/// The printer's sheet over the update sheet, as they are drawn: modal, and Esc has to reach
/// them here for the same reason as the report's.
fn held_by_a_sheet(machine: &mut crate::state::Machine, action: Action) -> bool {
    let leave = matches!(action, Action::Deselect);
    if machine.network.open.is_some() {
        if leave {
            machine.network.open = None;
        }
        return true;
    }
    if machine.updates.sheet {
        if leave {
            machine.updates.sheet = false;
        }
        return true;
    }
    false
}

/// Answers `action` for the modal window in view, if one is, which holds the keyboard
/// until it closes. Answers whether one was.
fn held_by_a_modal(window: &mut Window, action: Action) -> bool {
    // The sheet is a modal: it holds the keyboard until it is closed.
    if window.view.options.sheet {
        if matches!(action, Action::Sheet | Action::Deselect) {
            window.view.options.sheet = false;
            super::keymap::record(None);
        }
        return true;
    }
    // The report sheet is modal as well, and Esc has to reach it here: egui never sees
    // the key, because this is read before its pass.
    if window.machine.report.open {
        if matches!(action, Action::Deselect) {
            window.machine.report.open = false;
        }
        return true;
    }
    if held_by_a_sheet(window.machine, action) {
        return true;
    }
    // The Machine and resin window is modal as well: it holds the keyboard, Esc takes
    // down whatever stands over it first, and undo reaches the form in view.
    if window.machine.settings.machines {
        match action {
            Action::Deselect => leave_machines(window.machine),
            Action::Undo => _ = window.machine.settings.undo(),
            Action::Redo => _ = window.machine.settings.redo(),
            _ => {}
        }
        return true;
    }
    // So is the Settings window, and Esc takes down the question over it first.
    if window.machine.settings.open {
        match action {
            Action::Deselect => leave_settings(window.machine),
            Action::Undo => _ = window.machine.settings.undo(),
            Action::Redo => _ = window.machine.settings.redo(),
            _ => {}
        }
        return true;
    }
    false
}

/// Does what a key asked for. Every action of the table is answered here, so a binding
/// cannot be added without the work behind it.
pub fn act(window: &mut Window, action: Action) {
    // The size of the interface is the whole window's, whatever stands over it.
    let scales = matches!(action, Action::Scale(_));
    if !scales && held_by_a_modal(window, action) {
        return;
    }
    match action {
        Action::Pick(tool) => pick(window, tool),
        Action::Undo => {
            window.doc.history.undo(
                &mut window.doc.scene,
                window.tools,
                &mut window.machine.slicing,
            );
        }
        Action::Redo => {
            window.doc.history.redo(
                &mut window.doc.scene,
                window.tools,
                &mut window.machine.slicing,
            );
        }
        Action::SelectAll => window.doc.scene.select_here(),
        Action::Deselect => deselect(window),
        // A line the Cut tool is drawing goes a point at a time for Backspace.
        Action::Remove if draws_a_line(window) => _ = window.tools.cut.edit_line().take_back(),
        Action::CloseLine => {
            if draws_a_line(window) {
                window.tools.cut.edit_line().close();
            }
        }
        Action::Duplicate => duplicate_selection(window),
        Action::Remove => remove(window),
        Action::ToggleShown => window.doc.scene.toggle_selected_shown(),
        Action::ShowAll => window.doc.scene.show_all_here(),
        Action::View(step) => section::turn_view(window, step),
        Action::Scale(by) => {
            let general = &mut window.machine.general;
            general.interface_scale_percent =
                crate::interface_scale::step(general.interface_scale_percent, by);
        }
        Action::FrameView => frame(window),
        Action::HomeView => ask_home(window),
        Action::AllPlates => crate::panels::toggle_all_plates(window),
        Action::Settings => toggle_settings(window.machine),
        Action::Sheet => window.view.options.sheet = true,
        Action::Find => window.view.options.find = true,
        Action::Step(layers) => section::step(window, layers),
        Action::Play => section::play(window),
        Action::NewPlate => crate::project::new_plate(window),
        Action::NewProject => crate::project::new_project(window),
        Action::OpenProject => crate::project::open_dialog(window),
        Action::SaveProject => {
            crate::project::save_open(window);
        }
        Action::SaveProjectAs => {
            crate::project::save_dialog(window);
        }
        Action::OpenModel => crate::import::open_dialog(window),
        Action::Slice => slice_this_plate(window),
    }
}

/// Opens a tool in the inspector, or folds it away when open already, and in a narrow window
/// puts it down (ADR 0514). The view stays: the layer strip alone switches it (ADR 0218).
pub fn pick(window: &mut Window, tool: Tool) {
    let options = &mut window.view.options;
    if options.narrow.is_some() && options.inspector && window.tool.card() == tool {
        options.inspector = false;
        *window.tool = Tool::Position;
        return;
    }
    options.inspector = *window.tool != tool || !options.inspector;
    *window.tool = tool;
}

/// Drops what is in hand before the selection: a measurement, so Esc on the ruler keeps the
/// selection, a line the Cut tool is drawing, or the points of its plane through three.
fn deselect(window: &mut Window) {
    if *window.tool == Tool::Measure && !window.tools.measure.is_empty() {
        window.tools.measure.clear();
    } else if draws_a_line(window) {
        window.tools.cut.edit_line().clear();
    } else if *window.tool == Tool::Cut && window.tools.cut.through.is_some() {
        window.tools.cut.through = None;
    } else {
        window.tools.orient.stop_picking();
        window.tools.cut.picking_part = false;
        window.doc.scene.clear_selection();
    }
}

/// Whether the Cut tool is drawing a line, with a point of it down.
fn draws_a_line(window: &Window) -> bool {
    *window.tool == Tool::Cut
        && window.tools.cut.draws_line()
        && !window.tools.cut.line_in_hand().is_empty()
}

/// Frames the plate's contents, ending a swing that would take the camera on.
fn frame(window: &mut Window) {
    window.view.turn = None;
    frame_view(
        &window.doc.scene,
        &window.doc.plate,
        &mut window.view.camera,
    );
}

fn remove(window: &mut Window) {
    let gone = window.doc.scene.remove_selected();
    if gone > 0 {
        window.machine.status = Status::Info(tr!("status-removed-models", count = gone));
    }
}
