mod marks;

use marks::{import_mark, meeting_mark, trouble};

use egui::{Sense, vec2};

use core_edit::ranges;
use core_engine::project::PieceRole;

use crate::arrange::{copies_of, lay_out_array};
use crate::files::{self, Wanted};
use crate::i18n::tr;
use crate::meeting::Meeting;
use crate::panels::{Window, plate_strip};
use crate::project;
use crate::repair::removes_supports;
use crate::scene::{ObjectId, Scene, SceneObject};
use crate::shortcuts::{self, Action};
use crate::ui::theme::layout::scene_panel::{HEADER_H, PLATES_MARGIN, POPUP_W};
use crate::ui::{
    Inline, MENU_W, MenuRow, blocked_hover, body_and_foot, count_row, empty_state, hairline,
    heading, icon, inline_button, menu_row, menu_sub, secondary_button, small_icon_button, theme,
    tone,
};
use crate::ui::{ModelRow, model_row, name_line};

/// The models card at the right of the stage: which plate, what stands on it, what can be
/// done to it. Scrolls past `max_h` points; see `docs/decisions/0221`.
pub fn ui(ui: &mut egui::Ui, window: &mut Window, max_h: f32) {
    egui::Frame::new()
        .inner_margin(PLATES_MARGIN)
        .show(ui, |ui| {
            let room = ui.available_width();
            let machines = crate::profiles::plate_machines(window);
            let all_plates = window.view.options.all_plates;
            let was = window.doc.scene.active_plate();
            let strip = plate_strip::ui(ui, &mut window.doc.scene, (&machines, all_plates), room);
            if strip.added {
                crate::profiles::follow_plate(window);
            }
            if strip.shown && window.doc.scene.active_plate() != was {
                crate::profiles::follow_plate(window);
                crate::panels::fly_to_front(ui, window, was);
            }
            if strip.overview {
                crate::panels::toggle_all_plates(window);
            }
            if let Some(before) = strip.shared {
                window.doc.history.record_machines(before);
            }
        });
    hairline(ui);
    header(ui, window);
    hairline(ui);
    body_and_foot(ui, max_h, window, rows, actions);
}

/// The card's heading: *Models*, the open project, how many models the tools are aimed
/// at, and the way to add another model.
fn header(ui: &mut egui::Ui, window: &mut Window) {
    let picked = window.doc.scene.selection().len();
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HEADER_H), Sense::hover());
    let inner = rect
        .shrink2(vec2(theme::PANEL_PAD, 0.0))
        .with_max_x(rect.right() - theme::ROW_GAP);
    ui.scope_builder(
        egui::UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(egui::Align::Center)),
        |ui| {
            ui.spacing_mut().item_spacing.x = theme::BUTTON_GAP;
            heading(ui, &tr!("models-title"), None);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if window.sheet_out()
                    && small_icon_button(ui, icon::CANCEL, &tr!("models-close")).clicked()
                {
                    window.show_models(false);
                }
                let tooltip = shortcuts::tooltip(Action::OpenModel);
                if small_icon_button(ui, icon::ADD, &tooltip).clicked() {
                    crate::import::open_dialog(window);
                }
                if picked > 0 {
                    tone(
                        ui,
                        &tr!("models-picked", count = picked),
                        theme::colors().accent_soft,
                    );
                }
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    project_name(ui, &window.doc.project);
                });
            });
        },
    );
}

/// What project is open, if one is, cut short to the room the heading leaves it.
fn project_name(ui: &mut egui::Ui, opened: &project::Opened) {
    let Some(name) = opened.name() else {
        return;
    };
    name_line(ui, &tr!("models-project", name = name.to_owned()));
}

/// What can be done to what stands on the plate. These belong to the contents rather
/// than to a tool, so they sit under the list and no tool panel repeats them.
fn actions(ui: &mut egui::Ui, window: &mut Window) {
    hairline(ui);
    egui::Frame::new()
        .inner_margin(theme::TOOLBAR_PAD)
        .show(ui, |ui| {
            let picked: Vec<ObjectId> = window.doc.scene.selection().to_vec();
            let aimed = !picked.is_empty();
            ui.spacing_mut().item_spacing.x = 0.0;
            ui.columns(4, |columns| {
                cell(&mut columns[0], aimed, |ui| duplicate(ui, window, &picked));
                cell(&mut columns[1], aimed, |ui| array(ui, window, &picked));
                cell(&mut columns[2], true, |ui| {
                    if small_icon_button(ui, icon::ARRANGE, &tr!("models-arrange")).clicked() {
                        window.machine.status = crate::arrange::arrange_plate(
                            &mut window.doc.scene,
                            &window.doc.plate,
                            core_edit::defaults::arrange_clearance_mm(),
                        );
                    }
                });
                cell(&mut columns[3], aimed, |ui| {
                    let tooltip = shortcuts::tooltip(Action::Remove);
                    if small_icon_button(ui, icon::REMOVE, &tooltip).clicked() {
                        window.doc.scene.remove_selected();
                    }
                });
            });
        });
}

/// One action in its share of the row, centred in it.
fn cell(ui: &mut egui::Ui, enabled: bool, add: impl FnOnce(&mut egui::Ui)) {
    ui.add_enabled_ui(enabled, |ui| {
        ui.vertical_centered(add);
    });
}

/// Every copy works on the whole selection, so a plate of four does not
/// need the same button pressed four times.
fn duplicate(ui: &mut egui::Ui, window: &mut Window, picked: &[ObjectId]) {
    let tooltip = if picked.len() > 1 {
        tr!("models-duplicate", count = picked.len())
    } else {
        shortcuts::tooltip(Action::Duplicate)
    };
    if small_icon_button(ui, icon::DUPLICATE, &tooltip).clicked() {
        duplicate_selection(window);
    }
}

/// A copy of everything picked, laid down beside what it came from, on free room where
/// beside is taken, and picked in its turn.
pub fn duplicate_selection(window: &mut Window) {
    let picked: Vec<ObjectId> = window.doc.scene.selection().to_vec();
    let asked = (None, core_edit::defaults::arrange_clearance_mm());
    match copies_of(&mut window.doc.scene, &window.doc.plate, &picked, asked) {
        Ok(copies) => window.doc.scene.select_many(&copies),
        Err(refused) => window.machine.status = refused,
    }
}

/// The grid's columns and rows, behind the button that lays it out over the plate.
/// The popup stays open on a click inside, which a field needs to open for typing.
fn array(ui: &mut egui::Ui, window: &mut Window, picked: &[ObjectId]) {
    let response = small_icon_button(ui, icon::ARRAY, &tr!("models-array"));
    crate::ui::popup_menu(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(POPUP_W);
            let array = &mut window.tools.array;
            let (columns, rows) = (tr!("models-columns"), tr!("models-rows"));
            count_row(
                ui,
                &columns,
                &mut array.columns,
                "",
                0.05,
                ranges::ARRAY_SIDE,
            );
            count_row(ui, &rows, &mut array.rows, "", 0.05, ranges::ARRAY_SIDE);
            ui.add_space(theme::NOTE_GAP);
            if secondary_button(ui, icon::ARRAY, &tr!("models-lay-out")).clicked()
                && let Some(id) = picked.first()
            {
                let grid = (window.tools.array.columns, window.tools.array.rows);
                let grid = (grid.0 as usize, grid.1 as usize);
                let asked = (grid, core_edit::defaults::arrange_clearance_mm());
                let laid = lay_out_array(&mut window.doc.scene, &window.doc.plate, *id, asked);
                if let Err(refused) = laid {
                    window.machine.status = refused;
                }
            }
        });
}

/// No model on this plate: what is missing, and the way to put one there.
fn empty_plate(ui: &mut egui::Ui, window: &mut Window) {
    egui::Frame::new()
        .inner_margin(theme::PANEL_MARGIN)
        .show(ui, |ui| {
            empty_state(
                ui,
                icon::EMPTY_PLATE,
                &tr!("stage-empty"),
                &tr!("stage-empty-how"),
            );
            let open = ui.vertical_centered(|ui| {
                inline_button(ui, Inline::new(&tr!("stage-open")).glyph(icon::OPEN)).clicked()
            });
            if open.inner
                && let Some(file) = files::pick(Wanted::ModelOrProject)
            {
                crate::app::open_by_what_it_is(window, file);
            }
            ui.add_space(theme::ITEM_GAP);
        });
}

fn rows(ui: &mut egui::Ui, window: &mut Window) {
    // What a click means, as every list on the desktop reads it: plain picks one, cmd
    // adds or drops one, shift takes everything between the last pick and this.
    let (spanning, adding) = ui.input(|input| (input.modifiers.shift, input.modifiers.command));
    let plates = window.doc.scene.plate_names();
    let active = window.doc.scene.active_plate();
    let mut select = None;
    let mut clicked = None;

    if window.doc.scene.here().next().is_none() {
        empty_plate(ui, window);
        return;
    }
    let meets = met_names(&window.doc.scene, &window.doc.meeting);
    let scene = &mut window.doc.scene;
    for (object, meets) in scene.here().zip(&meets) {
        let selected = scene.is_selected(object.id);
        match row(ui, object, (selected, meets), &plates, active) {
            Some(Clicked::Select) => select = Some(object.id),
            Some(what) => clicked = Some((object.id, what)),
            None => {}
        }
    }

    if let Some(id) = select {
        match (spanning, adding) {
            (true, _) => scene.select_span_to(id),
            (false, true) => scene.toggle_selected(id),
            (false, false) => scene.select(Some(id)),
        }
    }
    match clicked {
        Some((id, Clicked::Visibility)) => {
            if let Some(object) = scene.get_mut(id) {
                object.visible = !object.visible;
            }
        }
        // What a row's own menu does is done to everything picked, like every button under
        // the list: a plate of four is not moved one row at a time.
        Some((id, Clicked::MoveTo(plate))) => {
            for id in with_the_selection(scene, id) {
                scene.move_to_plate(id, plate);
            }
        }
        Some((id, Clicked::Repair)) => {
            let state = window.tools.repair.state.plain();
            window.doc.repairs.start(scene, id, state);
        }
        Some((id, Clicked::FlyToMeeting)) => {
            window.doc.meeting.fly_to(scene, |ids| ids.contains(&id))
        }
        Some((_, Clicked::Select)) | None => {}
    }
}

/// The models one row's menu works on: everything picked when the row is one of them, and
/// the row alone when it is not.
fn with_the_selection(scene: &Scene, id: ObjectId) -> Vec<ObjectId> {
    if scene.is_selected(id) {
        scene.selection().to_vec()
    } else {
        vec![id]
    }
}

enum Clicked {
    Select,
    Visibility,
    MoveTo(u32),
    Repair,
    FlyToMeeting,
}

/// The names of the models each model on the plate in hand meets, in the order of its rows.
fn met_names(scene: &Scene, meeting: &Meeting) -> Vec<Vec<String>> {
    let name = |id| scene.get(id).map(|object| object.name.title());
    scene
        .here()
        .map(|object| {
            meeting
                .met_by(scene, object.id)
                .into_iter()
                .filter_map(name)
                .collect()
        })
        .collect()
}

/// Each step of `object`'s name in the ink of its kind: what a cut or a split left, a dowel,
/// a plug.
fn inked_steps(object: &SceneObject) -> Vec<(String, egui::Color32)> {
    let [piece, dowel, plug] = theme::colors().piece_ink;
    let ink = |role| match role {
        PieceRole::Lower | PieceRole::Upper | PieceRole::Part(_) => piece,
        PieceRole::Dowel(_) => dowel,
        PieceRole::Plug(_) => plug,
    };
    (object.name.steps().into_iter())
        .map(|(role, word)| (word, ink(role)))
        .collect()
}

/// One model: whether it is drawn and what it is called, with what import found about it
/// and the models it meets at the end of the row.
fn row(
    ui: &mut egui::Ui,
    object: &SceneObject,
    (selected, meets): (bool, &[String]),
    plates: &[String],
    active: u32,
) -> Option<Clicked> {
    let (title, steps) = (object.name.title(), inked_steps(object));
    let eye_name = tr!("models-show", name = title.clone());
    let model = ModelRow {
        name: &title,
        stem: object.name.stem(),
        steps: &steps,
        visible: object.visible,
        selected,
        eye_name: &eye_name,
        eye_id: ui.id().with(object.id),
    };
    let (mut repair, mut fly) = (false, false);
    let pressed = model_row(ui, &model, |ui, rect, end| {
        let (end, gap) = match trouble(&object.summary) {
            Some((mark, lines)) => {
                let (left, asked) = import_mark(ui, rect, object, end, mark, &lines);
                repair = asked;
                (left, theme::ITEM_GAP)
            }
            None => (end, 0.0),
        };
        if meets.is_empty() {
            return end;
        }
        let (left, pressed) = meeting_mark(ui, rect, object, end - gap, meets);
        fly |= pressed;
        left
    });
    let asked = row_menu(&pressed.row, object, plates, active);
    if let Some(asked) = asked {
        return Some(asked);
    }
    if repair {
        return Some(Clicked::Repair);
    }
    if fly {
        return Some(Clicked::FlyToMeeting);
    }
    if pressed.eye.clicked() {
        return Some(Clicked::Visibility);
    }
    if pressed.row.clicked() {
        return Some(Clicked::Select);
    }
    None
}

/// The row's own menu, where a model is where the hand already is: sending it to another
/// plate, and repairing it when it came in broken.
fn row_menu(
    response: &egui::Response,
    object: &SceneObject,
    plates: &[String],
    active: u32,
) -> Option<Clicked> {
    let mut clicked = None;
    crate::ui::context_menu(response, |ui| {
        ui.set_width(MENU_W);
        let repair = tr!("notice-repair");
        let row = MenuRow::new(Some(icon::REPAIR), &repair);
        if !object.summary.is_sound() {
            let button = blocked_hover(menu_row(ui, &row), removes_supports([object]));
            if button.clicked() {
                clicked = Some(Clicked::Repair);
                ui.close();
            }
        }
        let move_to = tr!("menu-move-to-plate");
        let row = MenuRow::new(Some(icon::MOVE_TO_PLATE), &move_to).enabled(plates.len() > 1);
        menu_sub(ui, &row, |ui| {
            for (plate, name) in (0u32..).zip(plates) {
                let here = plate == active;
                if menu_row(ui, &MenuRow::new(None, name).ticked(here).enabled(!here)).clicked() {
                    clicked = Some(Clicked::MoveTo(plate));
                    ui.close();
                }
            }
        });
    });
    clicked
}

#[cfg(test)]
mod tests;
