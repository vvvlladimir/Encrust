use printer_profiles::Connection;

use crate::i18n::tr;
use crate::network::access::usable;
use crate::panels::Window;
use crate::panels::printer_card::{self, Chosen};
use crate::state::Machine;
use crate::ui::theme;

/// The printer this plate's file goes to, as a row of the plate's card over Slice: its name
/// and state, the others the profile lists, a new scan and its sheet (ADR 0348).
pub fn ui(ui: &mut egui::Ui, window: &mut Window) {
    let connection = connection(window.machine);
    if connection == Connection::None || window.machine.network.listed().is_empty() {
        return;
    }
    window
        .machine
        .network
        .keep_fresh(ui.input(|input| input.time));
    let network = &window.machine.network;
    let warning = network
        .target()
        .filter(|target| !target.speaks(connection))
        .map(|target| {
            tr!(
                "slice-speaks-other",
                name = network.label(&target),
                theirs = target.protocol().label(),
                ours = crate::network::connection_label(connection)
            )
        });
    let chosen = printer_card::destination(ui, network, warning);
    ui.add_space(theme::ITEM_GAP);
    match chosen {
        Some(Chosen::Pick(address)) => {
            let doc = &mut *window.doc;
            let before = doc.scene.plates().to_vec();
            doc.scene
                .set_plate_send_to(doc.scene.active_plate(), Some(address.clone()));
            doc.history.record_machines(before);
            window.machine.network.choose(address);
        }
        Some(Chosen::Open(key)) => window.machine.network.open = Some(key),
        Some(Chosen::Scan) => window.machine.network.scan(),
        None => {}
    }
}

/// How the printer in hand takes its files from this build (ADR 0515).
pub(super) fn connection(machine: &Machine) -> Connection {
    let printer = machine.slicing.printer.as_ref();
    printer.map_or(Connection::None, |profile| usable(profile.connection))
}
