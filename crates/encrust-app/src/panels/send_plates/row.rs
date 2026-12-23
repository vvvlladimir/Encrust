//! One plate of the Send plates sheet: its switch, then its printer, resin and the machine it
//! goes to, and why it cannot go now.

use egui::{Color32, Ui};
use printer_profiles::NetworkMachine;

use super::Asked;
use crate::i18n::tr;
use crate::panels::Window;
use crate::panels::printer_card::summary;
use crate::panels::slice::every_plate::Way;
use crate::scene::MachineIds;
use crate::settings::{installed_printers, resins_of};
use crate::ui::theme::layout::send_sheet::ROW_GAP;
use crate::ui::{
    DropdownFace, DropdownRow, Lead, boxed, dropdown, dropdown_menu, dropdown_row, on_phone,
    state_word, switch, theme,
};

/// Draws the row of `plate`; answers what it asked.
pub(super) fn ui(ui: &mut Ui, window: &Window, (plate, way): (u32, &Way)) -> Option<Asked> {
    let scene = &window.doc.scene;
    let entry = scene.plates().get(plate as usize)?;
    let models = (scene.objects().iter())
        .filter(|object| object.plate == plate && object.visible)
        .count();
    boxed(ui, |ui| {
        let mut asked = None;
        let held = matches!(way, Way::NoNetwork);
        let mut on = matches!(way, Way::To(_) | Way::Cannot(_));
        let name = tr!(
            "send-plates-plate",
            name = entry.entry.name.clone(),
            count = models
        );
        if ui
            .add_enabled_ui(!held, |ui| switch(ui, &mut on, &name))
            .inner
            .changed()
        {
            asked = Some(Asked::Switch(entry.key));
        }
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = egui::vec2(ROW_GAP, ROW_GAP);
            let room = ui.available_width();
            // On a phone where it goes has a line of its own.
            let (box_w, to_w) = match on_phone(ui.ctx()) {
                true => ((room - ROW_GAP) / 2.0, room),
                false => ((room - 2.0 * ROW_GAP) / 3.0, (room - 2.0 * ROW_GAP) / 3.0),
            };
            asked = machine_boxes(ui, window, plate, box_w).or(asked.take());
            asked = destination_box(ui, window, (plate, way), to_w).or(asked.take());
        });
        if let Way::Cannot(why) = way {
            state_word(ui, why, theme::colors().warn);
        }
        asked
    })
}

/// The printer and resin boxes; answers the machine picked.
fn machine_boxes(ui: &mut Ui, window: &Window, plate: u32, box_w: f32) -> Option<Asked> {
    let names = crate::profiles::plate_machine_names(window);
    let (printer_name, resin_name) = names.get(plate as usize).cloned().unwrap_or_default();
    let machine = window.doc.scene.plates()[plate as usize].machine();
    let printer = printer_box(ui, window, (plate, &machine), (printer_name, box_w));
    let resin = resin_box(ui, window, (plate, &machine), (resin_name, box_w));
    resin.or(printer)
}

/// The printer box: each printer the user has, one picked taking its resin by `resin_on`.
fn printer_box(
    ui: &mut Ui,
    window: &Window,
    (plate, (printer_id, resin_id)): (u32, &MachineIds),
    (name, box_w): (Option<String>, f32),
) -> Option<Asked> {
    let catalogue = &window.machine.slicing.catalogue;
    let label = name.unwrap_or_else(|| tr!("plate-select-printer"));
    let face = DropdownFace::plain(crate::ui::icon::PRINTER, &label);
    let response = dropdown(ui, &face, box_w);
    let picked = dropdown_menu(&response, |ui| {
        let mut picked = None;
        for entry in installed_printers(catalogue) {
            let chosen = printer_id.as_deref() == Some(entry.id.as_str());
            if dropdown_row(ui, &DropdownRow::named(&entry.profile.name, chosen)).clicked() {
                picked = Some(entry.id.clone());
            }
        }
        picked
    })
    .flatten()?;
    let resin = catalogue
        .resin_on(&picked, resin_id.as_deref())
        .map(str::to_owned);
    Some(Asked::Machine(plate, (Some(picked), resin)))
}

/// The resin box: each resin set up on the plate's printer.
fn resin_box(
    ui: &mut Ui,
    window: &Window,
    (plate, (printer_id, resin_id)): (u32, &MachineIds),
    (name, box_w): (Option<String>, f32),
) -> Option<Asked> {
    let catalogue = &window.machine.slicing.catalogue;
    let label = name.unwrap_or_else(|| tr!("send-plates-no-resin"));
    let resins: Vec<(String, String)> = (printer_id.as_deref())
        .map(|id| resins_of(catalogue, id))
        .into_iter()
        .flatten()
        .map(|(id, profile)| (id.to_owned(), profile.name.clone()))
        .collect();
    let face = DropdownFace::plain(crate::ui::icon::RESIN, &label).empty(resins.is_empty());
    let response = dropdown(ui, &face, box_w);
    let picked = dropdown_menu(&response, |ui| {
        let mut picked = None;
        for (id, name) in &resins {
            let chosen = resin_id.as_deref() == Some(id.as_str());
            if dropdown_row(ui, &DropdownRow::named(name, chosen)).clicked() {
                picked = Some(id.clone());
            }
        }
        picked
    })
    .flatten()?;
    Some(Asked::Machine(plate, (printer_id.clone(), Some(picked))))
}

/// The box of where the plate goes: each machine its printer lists in its state, and First
/// free; answers the one picked.
fn destination_box(
    ui: &mut Ui,
    window: &Window,
    (plate, way): (u32, &Way),
    box_w: f32,
) -> Option<Asked> {
    let scene = &window.doc.scene;
    let send_to = scene.plates()[plate as usize].entry.send_to.clone();
    let listed = listed_of(window, plate);
    let first_free = tr!("send-plates-first-free");
    let (label, tint) = destination_face(way, &listed, send_to.as_deref())
        .unwrap_or_else(|| (first_free.clone(), None));
    let lead = tint.map_or(Lead::Glyph(crate::ui::icon::NETWORK), Lead::Dot);
    let face = DropdownFace {
        lead: Some(lead),
        label: &label,
        edited: false,
        count: None,
        empty: matches!(way, Way::NoNetwork),
    };
    let response = dropdown(ui, &face, box_w);
    dropdown_menu(&response, |ui| {
        let mut picked = None;
        if dropdown_row(ui, &DropdownRow::named(&first_free, send_to.is_none())).clicked() {
            picked = Some(Asked::SendTo(plate, None));
        }
        for state in &listed {
            let row = DropdownRow {
                lead: Some(Lead::Dot(state.tint)),
                name: &state.name,
                aside: Some(&state.word),
                chosen: send_to.as_deref() == Some(state.address.as_str()),
            };
            if dropdown_row(ui, &row).clicked() {
                picked = Some(Asked::SendTo(plate, Some(state.address.clone())));
            }
        }
        picked
    })
    .flatten()
}

/// What the box of where the plate goes reads and its dot's tint; `None` for First free.
fn destination_face(
    way: &Way,
    listed: &[Listed],
    send_to: Option<&str>,
) -> Option<(String, Option<Color32>)> {
    match way {
        Way::NoNetwork => Some((tr!("send-plates-no-network"), None)),
        Way::To(to) => {
            let tint = (listed.iter()).find(|state| state.key.as_deref() == Some(to.key.as_str()));
            Some((to.name.clone(), tint.map(|state| state.tint)))
        }
        Way::Off | Way::Cannot(_) => {
            let named = listed
                .iter()
                .find(|state| Some(state.address.as_str()) == send_to)?;
            Some((named.name.clone(), Some(named.tint)))
        }
    }
}

/// One machine a plate's printer lists, as the sheet shows it.
struct Listed {
    address: String,
    /// The key it is known by on the network, once found.
    key: Option<String>,
    name: String,
    word: String,
    tint: Color32,
}

/// The machines `plate`'s printer lists, each in its state.
fn listed_of(window: &Window, plate: u32) -> Vec<Listed> {
    let (_, printer) = window.machine.slicing.printer_of(&window.doc.scene, plate);
    let network = &window.machine.network;
    let state = |machine: &NetworkMachine| {
        let target = network.resolve(machine);
        let reading = target.as_ref().and_then(|target| network.reading(target));
        let (word, tint) = summary(network.reach_of(machine), reading);
        Listed {
            address: machine.address.clone(),
            key: target.as_ref().map(crate::network::Target::key),
            name: machine.label().to_owned(),
            word,
            tint,
        }
    };
    printer.map_or_else(Vec::new, |printer| {
        printer.machines.iter().map(state).collect()
    })
}
