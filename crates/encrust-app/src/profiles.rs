//! The printer and resin pickers, and the File menu's imports of a machine or a resin.

use printer_profiles::{Kind, MaterialProfile, PrinterProfile};

use crate::arrange::onto_the_plate;
use crate::files::{self, Handed, Wanted};
use crate::i18n::tr;
use crate::job::SlicedFormat;
use crate::network::{Network, Reach};
use crate::panels::Window;
use crate::plate::BuildPlate;
use crate::settings::{Library, installed, installed_printers};
use crate::state::Machine;
use crate::status::Status;
use crate::ui::{
    Aside, ChooserRow, Lead, chooser_foot, chooser_group, chooser_row, hairline, hint, icon, theme,
};

/// The user's machines, each with its maker, the file it is sliced into and whether it
/// answers on the network; then the ways to add one and into Machine and resin.
pub fn printer_menu(ui: &mut egui::Ui, window: &mut Window) {
    let chosen = window.machine.slicing.printer_id.clone();
    let mut picked: Option<(String, PrinterProfile)> = None;
    chooser_group(ui, &tr!("picker-your-machines"));
    let mut listed = false;
    for entry in installed_printers(&window.machine.slicing.catalogue) {
        listed = true;
        let profile = &entry.profile;
        let detail = machine_detail(profile);
        let row = ChooserRow {
            lead: Lead::Glyph(icon::PRINTER),
            name: &profile.name,
            detail: &detail,
            aside: answers(&window.machine.network, profile).map(Aside::Dot),
            chosen: chosen.as_deref() == Some(entry.id.as_str()),
        };
        if chooser_row(ui, &row).clicked() {
            picked = Some((entry.id.clone(), profile.clone()));
        }
    }
    if !listed {
        hint(ui, &tr!("picker-no-machine"));
    }
    hairline(ui);
    if chooser_foot(ui, icon::ADD, &tr!("picker-add-machine")).clicked() {
        ui.close();
        crate::panels::open_machines(window.machine);
        window.machine.settings.library = Some(Library::default());
        return;
    }
    if let Some((id, profile)) = picked {
        ui.close();
        apply_printer(window, profile, Some(id));
    }
}

fn machine_detail(profile: &PrinterProfile) -> String {
    let format = SlicedFormat::from(profile.output).or_default_for(profile);
    tr!(
        "picker-machine-detail",
        maker = profile.manufacturer.clone(),
        extension = format.extension()
    )
}

/// The colour of the dot a machine's row carries: `ok` while a printer it lists answers,
/// `text_low` while none does; no dot for a machine that lists none.
fn answers(network: &Network, profile: &PrinterProfile) -> Option<egui::Color32> {
    let colors = theme::colors();
    if profile.machines.is_empty() {
        return None;
    }
    let answered = profile
        .machines
        .iter()
        .any(|machine| network.reach_of(machine) == Reach::Answered);
    Some(if answered { colors.ok } else { colors.text_low })
}

/// The printer in hand's resins with their colour, kind, layer height and exposure, then
/// the way to its resins in Machine and resin.
pub fn resin_menu(ui: &mut egui::Ui, machine: &mut Machine) {
    let slicing = &mut machine.slicing;
    let chosen = slicing.resin_id.clone();
    let printer_id = slicing.printer_id.clone();
    let printer_name = slicing.printer.as_ref().map(|printer| printer.name.clone());
    if let Some(name) = &printer_name {
        chooser_group(ui, &tr!("picker-on-machine", name = name.clone()));
    }
    let mut picked: Option<(String, MaterialProfile)> = None;
    let mut listed = false;
    for entry in slicing.catalogue.resins() {
        let here = installed(&entry.source)
            && printer_id
                .as_deref()
                .is_none_or(|id| entry.profile.is_tuned_for(id));
        if !here {
            continue;
        }
        listed = true;
        let tuned = match printer_id.as_deref() {
            Some(id) => entry.profile.for_printer(id),
            None => entry.profile.clone(),
        };
        let detail = tr!(
            "picker-resin-detail",
            kind = tuned.details.kind.clone(),
            layer = format!("{:.0}", tuned.layer_height_mm * 1000.0)
        );
        let exposure = tr!("value-s", value = format!("{:.2}", tuned.exposure_s));
        let row = ChooserRow {
            lead: Lead::Dot(theme::resin_swatch(tuned.details.color)),
            name: &entry.profile.name,
            detail: &detail,
            aside: Some(Aside::Text(&exposure)),
            chosen: chosen.as_deref() == Some(entry.id.as_str()),
        };
        if chooser_row(ui, &row).clicked() {
            picked = Some((entry.id.clone(), entry.profile.clone()));
        }
    }
    if !listed {
        hint(ui, &tr!("picker-no-resin"));
    }
    hairline(ui);
    let printer = slicing.printer_id.clone();
    if printer.is_some() && chooser_foot(ui, icon::ADD, &tr!("picker-add-resin")).clicked() {
        ui.close();
        machine
            .settings
            .open_machines(&slicing.catalogue, printer.as_deref(), None);
        return;
    }
    if let Some((id, resin)) = picked {
        ui.close();
        slicing.resin_id = Some(id);
        slicing.set_material(resin);
    }
}

/// Asks for a machine's file, keeps it among the user's machines and stands the plate
/// under it.
pub fn open_printer(window: &mut Window) {
    if let Some(file) = files::pick(Wanted::PrinterProfile) {
        import_printer(window, &file);
    }
}

/// Keeps a machine the user handed over, and stands the plate under it.
pub fn import_printer(window: &mut Window, file: &Handed) {
    let Some(id) = crate::exchange::import_file(window.machine, Kind::Printer, file, None) else {
        return;
    };
    if let Ok(entry) = window.machine.slicing.catalogue.printer(&id) {
        let profile = entry.profile.clone();
        apply_printer(window, profile, Some(id));
    }
}

/// Stands the plate under a new printer: a model it still holds stays, one it does not moves
/// onto it. The printers on the network follow the profile, which lists them (ADR 0265).
pub fn apply_printer(window: &mut Window, profile: PrinterProfile, id: Option<String>) {
    let plate = BuildPlate::from_profile(&profile);
    window.machine.network.bind_to(id.clone(), Some(&profile));
    learn_printer_names(window.machine);
    window.machine.slicing.set_printer(profile, id);
    stand_on(window, plate);
}

/// Keeps the printer and resin in hand the ones of the plate in front: a plate brought to the
/// front stands under its own, a printer or resin picked becomes the plate's (ADR 0498), and
/// the printer it is sent to is bound (ADR 0499).
pub fn follow_plate(window: &mut Window) {
    let scene = &mut window.doc.scene;
    let active = scene.active_plate();
    let Some(plate) = scene.plates().get(active as usize).cloned() else {
        return;
    };
    let followed = window.machine.slicing.follow(&plate);
    if let Some(named) = followed.named {
        // The address it was sent to is one the printer it leaves listed.
        if named.0 != plate.printer {
            scene.set_plate_send_to(active, None);
        }
        scene.set_plate_machine(active, named);
    }
    if followed.taken {
        plate_follows_printer(window);
    }
    send_where_the_plate_goes(window);
}

/// Turns the bound printer to the one the plate in front is sent to, where its printer lists
/// it (ADR 0499).
fn send_where_the_plate_goes(window: &mut Window) {
    let scene = &window.doc.scene;
    let plate = scene.plates().get(scene.active_plate() as usize);
    let Some(address) = plate.and_then(|plate| plate.send_to.as_deref()) else {
        return;
    };
    let network = &mut window.machine.network;
    let listed = network.listed().iter().any(|m| m.address == address);
    if listed && network.chosen_address() != Some(address) {
        network.choose(address.to_owned());
    }
}

/// What each plate prints on, as its hover names it: the printer and resin of the ids it
/// names, the ones in hand for the plate in front.
pub fn plate_machines(window: &Window) -> Vec<String> {
    let pair = |(printer, resin): (Option<String>, Option<String>)| {
        let printer = printer.unwrap_or_else(|| tr!("plate-select-printer"));
        match resin {
            Some(resin) => tr!("name-and-detail", name = printer, detail = resin),
            None => printer,
        }
    };
    plate_machine_names(window).into_iter().map(pair).collect()
}

/// The names of the printer and resin each plate prints on, where it names one the catalogue
/// has; the ones in hand for the plate in front.
pub fn plate_machine_names(window: &Window) -> Vec<(Option<String>, Option<String>)> {
    let slicing = &window.machine.slicing;
    let catalogue = &slicing.catalogue;
    let active = window.doc.scene.active_plate() as usize;
    let in_hand = slicing.printer.as_ref().map(|printer| printer.name.clone());
    let named = |id: Option<&str>, resin: bool| {
        let id = id?;
        let name = match resin {
            true => catalogue.resin(id).ok()?.profile.name.clone(),
            false => catalogue.printer(id).ok()?.profile.name.clone(),
        };
        Some(name)
    };
    (window.doc.scene.plates().iter().enumerate())
        .map(|(index, plate)| match index == active {
            true => (
                in_hand.clone(),
                slicing.has_resin().then(|| slicing.resin_name()),
            ),
            false => (
                named(plate.printer.as_deref(), false),
                named(plate.resin.as_deref(), true),
            ),
        })
        .collect()
}

/// Redraws the plate under the printer in hand and binds the network to it; the models
/// stay where they stand.
pub fn plate_follows_printer(window: &mut Window) {
    let slicing = &window.machine.slicing;
    let Some(profile) = slicing.printer.as_ref() else {
        return;
    };
    window.doc.plate = BuildPlate::from_profile(profile);
    window
        .machine
        .network
        .bind_to(slicing.printer_id.clone(), Some(profile));
}

/// Follows a saved edit of `profile`, the printer in use: an edit that moves the plate stands
/// everything on it again; any other redraws the plate, the models staying where they stand.
pub fn printer_edited(window: &mut Window, profile: PrinterProfile, id: String) {
    let moves_the_plate = window.machine.slicing.printer.as_ref().is_none_or(|old| {
        old.build_volume != profile.build_volume
            || old.display != profile.display
            || old.output != profile.output
    });
    if moves_the_plate {
        apply_printer(window, profile, Some(id));
        return;
    }
    window.machine.slicing.printer = Some(profile);
    plate_follows_printer(window);
}

/// Takes the machine out from under the plate: the default envelope, nothing bound and
/// nothing to slice for. It is what removing the last machine leaves (BUG-14).
pub fn clear_printer(window: &mut Window) {
    window.machine.network.bind_to(None, None);
    window.machine.slicing.clear_printer();
    stand_on(window, BuildPlate::default());
}

/// Tells the network what every profile calls its printers, after a profile changed.
pub fn learn_printer_names(machine: &mut crate::state::Machine) {
    let profiles = machine
        .slicing
        .catalogue
        .printers()
        .map(|entry| &entry.profile);
    machine.network.learn_names(profiles);
}

/// Stands the plate on a new build volume: each model stays where it is, and what the new
/// plate no longer holds moves to the free place nearest it (#295, ADR 0488).
fn stand_on(window: &mut Window, plate: BuildPlate) {
    window.doc.plate = plate;
    let (scene, plate) = (&mut window.doc.scene, &window.doc.plate);
    match onto_the_plate(scene, plate) {
        Ok(notes) => {
            if let Some((first, rest)) = notes.split_first() {
                window.machine.status = Status::noted(first.clone(), rest.to_vec());
            }
        }
        Err(refused) => window.machine.status = refused,
    }
    crate::panels::frame_view(
        &window.doc.scene,
        &window.doc.plate,
        &mut window.view.camera,
    );
}

/// Asks for a resin's file, keeps it on the machine in hand and prints with it.
pub fn open_material(machine: &mut Machine) {
    if let Some(file) = files::pick(Wanted::ResinProfile) {
        import_material(machine, &file);
    }
}

/// Keeps a resin the user handed over, set up on the machine in hand, and prints with it.
pub fn import_material(machine: &mut Machine, file: &Handed) {
    let printer = machine.slicing.printer_id.clone();
    let Some(id) = crate::exchange::import_file(machine, Kind::Resin, file, printer.as_deref())
    else {
        return;
    };
    let slicing = &mut machine.slicing;
    if let Ok(entry) = slicing.catalogue.resin(&id) {
        let resin = entry.profile.clone();
        slicing.resin_id = Some(id);
        slicing.set_material(resin);
    }
}

#[cfg(test)]
mod tests {
    use printer_profiles::Catalogue;

    use super::*;

    #[test]
    fn a_machine_row_names_the_file_its_firmware_reads() {
        let catalogue = Catalogue::bundled().expect("the shipped catalogue parses");
        for (id, maker, extension) in [
            ("anycubic-photon-mono-4-ultra", "Anycubic", "pm4u"),
            ("anycubic-photon-mono-m7-pro", "Anycubic", "pwsz"),
            ("creality-ld-002h", "Creality", "ctb"),
            ("elegoo-saturn-4-ultra", "Elegoo", "goo"),
        ] {
            let printer = catalogue.printer(id).expect("shipped");
            assert_eq!(
                machine_detail(&printer.profile),
                tr!(
                    "picker-machine-detail",
                    maker = maker,
                    extension = extension
                ),
                "{id} is sliced into .{extension}"
            );
        }
    }
}
