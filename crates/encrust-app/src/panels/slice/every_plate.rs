//! Every plate holding a model at once, from the plate card's square and the File menu: each
//! sliced into a file of its own, or sent to its own printer (ADR 0498, 0499).

use crate::file_name::{file_name, plate_stems};
use crate::i18n::tr;
use crate::network::{Destination, temporary_path};
use crate::panels::Window;
use crate::slicing::Slicing;
use crate::ui::{MENU_W, MenuRow, companion_square, icon, menu_row, menu_style, popup_menu, theme};

/// What the every-plate square offers: how many plates, and why each run cannot start.
pub struct Offer {
    count: usize,
    slice_blocker: Option<String>,
    /// `None` where no plate prints on a printer that takes files over the network.
    send_blocker: Option<Option<String>>,
}

/// Which run the square's menu was pressed for.
pub enum Press {
    Slice,
    Send,
}

/// What the square offers, `None` below two plates holding a model.
pub fn offer(window: &Window) -> Option<Offer> {
    let scene = &window.doc.scene;
    let count = Slicing::printable_plates(scene);
    if count < 2 {
        return None;
    }
    let slice_blocker = window.machine.slicing.every_plate_blocker(scene);
    Some(Offer {
        count,
        send_blocker: send_blocker(window, slice_blocker.as_ref()),
        slice_blocker,
    })
}

/// Why Send all cannot start, `None` inside when it can; `None` where no plate sends.
pub fn send_blocker(window: &Window, slice_blocker: Option<&String>) -> Option<Option<String>> {
    if cfg!(target_arch = "wasm32") || !any_plate_sends(window) {
        return None;
    }
    let network = &window.machine.network;
    let blocker = (slice_blocker.cloned())
        .or_else(|| network.sending())
        .or_else(|| destinations(window).err());
    Some(blocker)
}

/// Whether some plate holding a model prints on a printer that takes files over the network.
fn any_plate_sends(window: &Window) -> bool {
    let scene = &window.doc.scene;
    let slicing = &window.machine.slicing;
    (scene.plates().iter().enumerate())
        .filter(|(plate, _)| scene.has_printable(*plate as u32))
        .any(|(plate, entry)| {
            let printer = match plate as u32 == scene.active_plate() {
                true => slicing.printer.as_ref(),
                false => (entry.printer.as_deref())
                    .and_then(|id| slicing.catalogue.printer(id).ok())
                    .map(|entry| &entry.profile),
            };
            printer.is_some_and(|printer| printer.connection != printer_profiles::Connection::None)
        })
}

/// The square beside the plate card's primary, and the menu it opens.
pub fn square(ui: &mut egui::Ui, offer: &Offer) -> Option<Press> {
    let tip = tr!("slice-every-tooltip", count = offer.count);
    let response = companion_square(ui, icon::ALL_PLATES, &tip, theme::PRIMARY_H, true);
    let response = response.on_hover_text(&tip);
    popup_menu(&response)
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

/// Cuts every plate holding a model on its own machine into the temporary directory and sends
/// each to its own printer, where every one of them can go now.
pub fn send_every_plate(window: &mut Window) {
    let blocker = window
        .machine
        .slicing
        .every_plate_blocker(&window.doc.scene);
    let to = match blocker.map_or_else(|| destinations(window), Err) {
        Ok(to) => to,
        Err(why) => {
            window.machine.status = crate::status::Status::Error(why);
            return;
        }
    };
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

/// Where each plate holding a model goes, fixed now, or why the first that cannot go cannot.
fn destinations(window: &Window) -> Result<Vec<(u32, Destination)>, String> {
    let scene = &window.doc.scene;
    let slicing = &window.machine.slicing;
    let network = &window.machine.network;
    (scene.plates().iter().enumerate())
        .filter(|(plate, _)| scene.has_printable(*plate as u32))
        .map(|(plate, entry)| {
            let number = plate + 1;
            let cannot =
                |reason: String| tr!("slicing-plate-cannot", number = number, reason = reason);
            let (id, printer) = match plate as u32 == scene.active_plate() {
                true => (slicing.printer_id.clone(), slicing.printer.clone()),
                false => {
                    let id = entry.printer.clone();
                    let found = id
                        .as_deref()
                        .and_then(|id| slicing.catalogue.printer(id).ok());
                    (id, found.map(|entry| entry.profile.clone()))
                }
            };
            let (Some(id), Some(printer)) = (id, printer) else {
                return Err(tr!("slicing-plate-no-printer", number = number));
            };
            let send_to = entry.send_to.as_deref();
            let to = network
                .destination_for(&id, &printer, send_to)
                .map_err(cannot)?;
            Ok((plate as u32, to))
        })
        .collect()
}
