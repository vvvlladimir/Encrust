//! Every plate holding a model at once, from the plate card's caret and the File menu: each
//! sliced into a file of its own, or sent to its own printer (ADR 0498, 0499).

use printer_profiles::Connection;

use crate::file_name::{file_name, plate_stems};
use crate::i18n::tr;
use crate::network::{Destination, SendSheet, temporary_path};
use crate::panels::Window;
use crate::ui::{MENU_W, MenuRow, icon, menu_row, menu_style, popup_menu};

/// What the every-plate caret offers: how many plates, and why each run cannot start.
pub struct Offer {
    pub(in crate::panels) count: usize,
    pub(in crate::panels) slice_blocker: Option<String>,
    /// `None` where no plate prints on a printer that takes files over the network.
    pub(in crate::panels) send_blocker: Option<Option<String>>,
}

/// Which run the caret's menu was pressed for.
pub enum Press {
    Slice,
    Send,
}

/// What the caret offers, `None` below two plates holding a model.
pub fn offer(window: &Window) -> Option<Offer> {
    let scene = &window.doc.scene;
    let count = scene.printable_plates().count();
    if count < 2 {
        return None;
    }
    let slice_blocker = window.machine.slicing.every_plate_blocker(scene);
    Some(Offer {
        count,
        send_blocker: send_blocker(window),
        slice_blocker,
    })
}

/// Why the Send plates sheet cannot open, `None` inside when it can; `None` where no plate
/// sends. What keeps one plate back is said on its row in the sheet.
fn send_blocker(window: &Window) -> Option<Option<String>> {
    if cfg!(target_arch = "wasm32") || !any_plate_sends(window) {
        return None;
    }
    let busy = window
        .machine
        .slicing
        .job
        .is_some()
        .then(|| tr!("menu-slicing-already"));
    Some(busy.or_else(|| window.machine.network.sending()))
}

/// Whether some plate holding a model prints on a printer that takes files over the network.
fn any_plate_sends(window: &Window) -> bool {
    let scene = &window.doc.scene;
    scene
        .printable_plates()
        .any(|(plate, _)| sends(window, plate))
}

/// Whether `plate` prints on a printer that takes files over the network.
pub fn sends(window: &Window, plate: u32) -> bool {
    let (_, printer) = window.machine.slicing.printer_of(&window.doc.scene, plate);
    printer.is_some_and(|printer| printer.connection != Connection::None)
}

/// What the primary's caret says on hover.
pub fn tip(offer: &Offer) -> String {
    tr!("slice-every-tooltip", count = offer.count)
}

/// The menu the primary's caret opens: Slice all, and Send all where a plate sends.
pub fn menu(caret: &egui::Response, offer: &Offer) -> Option<Press> {
    popup_menu(caret)
        .style(menu_style)
        .width(MENU_W)
        .show(|ui| {
            ui.set_width(MENU_W);
            let slice = tr!("slice-all-files", count = offer.count);
            let row = MenuRow::new(Some(icon::SLICE_TO_FILE), &slice);
            let mut press = menu_row(ui, &row.unless(offer.slice_blocker.as_deref()))
                .clicked()
                .then_some(Press::Slice);
            if let Some(blocker) = &offer.send_blocker {
                let send = tr!("slice-send-all", count = offer.count);
                let row = MenuRow::new(Some(icon::NETWORK), &send).unless(blocker.as_deref());
                if menu_row(ui, &row).clicked() {
                    press = Some(Press::Send);
                }
            }
            press
        })
        .and_then(|shown| shown.inner)
}

/// Opens the Send plates sheet over the window, every plate switched on.
pub fn open_send_sheet(window: &mut Window) {
    window.machine.network.send_sheet = Some(SendSheet::default());
}

/// How one plate holding a model goes in a Send all.
#[derive(Debug, Clone)]
pub enum Way {
    /// Switched off for this run.
    Off,
    /// Its printer takes no files over the network.
    NoNetwork,
    To(Box<Destination>),
    /// Why it cannot go now.
    Cannot(String),
}

/// How each plate holding a model goes, by its index: each switched on on a printer of its
/// own where its profile lists enough, in plate order, as the run will take them (ADR 0499).
pub fn routes(window: &Window, sheet: &SendSheet) -> Vec<(u32, Way)> {
    let scene = &window.doc.scene;
    let slicing = &window.machine.slicing;
    let network = &window.machine.network;
    let mut taken: Vec<String> = Vec::new();
    let way = |plate: u32, key, send_to: Option<&str>, taken: &mut Vec<String>| {
        if !sends(window, plate) {
            return Way::NoNetwork;
        }
        if sheet.skipped.contains(&key) {
            return Way::Off;
        }
        let (Some(id), Some(printer)) = slicing.printer_of(scene, plate) else {
            return Way::Cannot(tr!("slicing-plate-no-printer", number = plate + 1));
        };
        match network.destination_for(id, printer, send_to, taken) {
            Ok(to) => Way::To(Box::new(to)),
            Err(reason) => Way::Cannot(reason),
        }
    };
    (scene.printable_plates())
        .map(|(plate, on_scene)| {
            let send_to = on_scene.entry.send_to.as_deref();
            (plate, way(plate, on_scene.key, send_to, &mut taken))
        })
        .collect()
}

/// Why the sheet's run cannot start: nothing switched on, a plate that cannot go, or what
/// keeps the plates it sends from being cut.
pub fn run_blocker(window: &Window, routes: &[(u32, Way)]) -> Option<String> {
    let going: Vec<u32> = (routes.iter())
        .filter(|(_, way)| matches!(way, Way::To(_) | Way::Cannot(_)))
        .map(|(plate, _)| *plate)
        .collect();
    if going.is_empty() {
        return Some(tr!("send-plates-none"));
    }
    let cannot = routes.iter().find_map(|(plate, way)| match way {
        Way::Cannot(reason) => Some(tr!(
            "slicing-plate-cannot",
            number = plate + 1,
            reason = reason.clone()
        )),
        _ => None,
    });
    let slicing = &window.machine.slicing;
    (cannot.or_else(|| slicing.blocker_of_plates(&window.doc.scene, &going)))
        .or_else(|| window.machine.network.sending())
}

/// Cuts each plate the sheet sends on its own machine into the temporary directory and sends
/// it to its printer, where every one of them can go now; the sheet closes once it starts.
pub fn send_every_plate(window: &mut Window) {
    let Some(sheet) = window.machine.network.send_sheet.take() else {
        return;
    };
    let routes = routes(window, &sheet);
    if let Some(why) = run_blocker(window, &routes) {
        window.machine.status = crate::status::Status::Error(why);
        window.machine.network.send_sheet = Some(sheet);
        return;
    }
    let to: Vec<(u32, Destination)> = (routes.into_iter())
        .filter_map(|(plate, way)| match way {
            Way::To(to) => Some((plate, *to)),
            _ => None,
        })
        .collect();
    let scene = &window.doc.scene;
    let machine = &mut *window.machine;
    let template = machine.general.file_name.clone();
    let output = temporary_path(&file_name(scene, &machine.slicing, &template));
    let stems = plate_stems(scene, &mut machine.slicing, &template);
    let run = (output.as_path(), Some(stems.as_slice()));
    machine
        .slicing
        .send_all(scene, run, &to, &mut machine.status);
}

#[cfg(test)]
mod tests;
