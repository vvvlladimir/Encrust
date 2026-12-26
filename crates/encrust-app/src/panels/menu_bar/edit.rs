//! The Edit menu: history, the selection, the plate, and Find.

use super::{Entry, Item};
use crate::i18n::tr;
use crate::panels::Window;
use crate::shortcuts::Action;
use crate::ui::icon;

pub(super) fn entries(window: &Window) -> Vec<Entry> {
    let history = &window.doc.history;
    let undo = Item::action(Some(icon::UNDO), tr!("action-undo"), Action::Undo);
    let redo = Item::action(Some(icon::REDO), tr!("action-redo"), Action::Redo);
    let mut entries = vec![
        undo.enabled(history.can_undo()).into(),
        redo.enabled(history.can_redo()).into(),
        Entry::Rule,
    ];
    entries.extend(selection_items(window));
    entries.push(Entry::Rule);
    entries.extend(plate_items(window));
    entries.push(Entry::Rule);
    entries.push(Item::action(Some(icon::FIND), tr!("action-find"), Action::Find).into());
    entries
}

/// Every model, none, a copy, gone, and another plate. The first that is off says why.
fn selection_items(window: &Window) -> Vec<Entry> {
    let scene = &window.doc.scene;
    let anything = scene.has_printable(scene.active_plate());
    let picked = !scene.selection().is_empty();
    let why = (!picked).then(|| tr!("menu-pick-first"));
    vec![
        Item::action(
            Some(icon::SELECT_ALL),
            tr!("action-select-all"),
            Action::SelectAll,
        )
        .enabled(anything)
        .into(),
        Item::action(None, tr!("action-deselect"), Action::Deselect)
            .enabled(picked)
            .into(),
        Item::action(
            Some(icon::DUPLICATE),
            tr!("action-duplicate"),
            Action::Duplicate,
        )
        .unless(why)
        .into(),
        Item::action(Some(icon::REMOVE), tr!("action-remove"), Action::Remove)
            .enabled(picked)
            .into(),
        move_to_plate(window).into(),
    ]
}

/// Laying the plate out, turning every model on it, and preparing it for print.
fn plate_items(window: &Window) -> Vec<Entry> {
    let scene = &window.doc.scene;
    let anything = scene.has_printable(scene.active_plate());
    let why = (!anything).then(|| tr!("menu-plate-empty"));
    let arrange = Item::new(
        Some(icon::ARRANGE),
        tr!("menu-arrange-plate"),
        |_, window| {
            let gap_mm = core_edit::defaults::arrange_clearance_mm();
            window.machine.status =
                crate::arrange::arrange_plate(&mut window.doc.scene, &window.doc.plate, gap_mm);
        },
    );
    let can_orient = window.tools.orient.blocker(scene).is_none()
        && !window.tools.orient.is_running()
        && crate::prepare::holding(window.tools).is_none();
    let orient = Item::new(
        Some(icon::AUTO_ORIENT),
        tr!("menu-auto-orient-plate"),
        |_, window| crate::panels::auto_orient(window, None),
    );
    let blocked = crate::prepare::blocker(window.doc, window.tools, window.machine);
    let prepare = Item::new(Some(icon::PREPARE), tr!("menu-prepare"), |_, window| {
        crate::panels::prepare_row::start(window);
    });
    vec![
        arrange.unless(why).into(),
        orient.enabled(can_orient).into(),
        prepare.unless(blocked).into(),
    ]
}

/// Sends everything selected to another plate, the one it stands on ticked. Off with
/// nothing selected, and with only one plate to send it to.
fn move_to_plate(window: &Window) -> Item {
    let scene = &window.doc.scene;
    let plates = scene.plate_names();
    let enabled = !scene.selection().is_empty() && plates.len() > 1;
    let active = scene.active_plate();
    let entries = (0..).zip(plates).map(|(plate, name): (u32, _)| {
        let here = plate == active;
        Item::new(None, name, move |_, window| {
            for id in window.doc.scene.selection().to_vec() {
                window.doc.scene.move_to_plate(id, plate);
            }
        })
        .ticked(here)
        .enabled(!here)
        .into()
    });
    Item::submenu(
        Some(icon::MOVE_TO_PLATE),
        tr!("menu-move-to-plate"),
        entries.collect(),
    )
    .enabled(enabled)
}
