//! Every plate holding a model at once, from the plate card's square and the File menu: each
//! sliced into a file of its own, or sent to its own printer (ADR 0498, 0499).

use crate::file_name::{file_name, plate_stems};
use crate::i18n::tr;
use crate::network::{Destination, temporary_path};
use crate::panels::Window;
use crate::ui::{MENU_W, MenuRow, companion_square, icon, menu_row, menu_style, popup_menu, theme};

/// What the every-plate square offers: how many plates, and why each run cannot start.
pub struct Offer {
    pub(in crate::panels) count: usize,
    pub(in crate::panels) slice_blocker: Option<String>,
    /// `None` where no plate prints on a printer that takes files over the network.
    pub(in crate::panels) send_blocker: Option<Option<String>>,
}

/// Which run the square's menu was pressed for.
pub enum Press {
    Slice,
    Send,
}

/// What the square offers, `None` below two plates holding a model.
pub fn offer(window: &Window) -> Option<Offer> {
    let scene = &window.doc.scene;
    let count = scene.printable_plates().count();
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
fn send_blocker(window: &Window, slice_blocker: Option<&String>) -> Option<Option<String>> {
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
    scene.printable_plates().any(|(plate, _)| {
        let (_, printer) = slicing.printer_of(scene, plate);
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

/// Where each plate holding a model goes, fixed now and each on a printer of its own where
/// its profile lists enough, or why the first that cannot go cannot.
fn destinations(window: &Window) -> Result<Vec<(u32, Destination)>, String> {
    let scene = &window.doc.scene;
    let slicing = &window.machine.slicing;
    let network = &window.machine.network;
    let mut taken: Vec<String> = Vec::new();
    let mut to = Vec::new();
    for (plate, on_scene) in scene.printable_plates() {
        let number = plate + 1;
        let (Some(id), Some(printer)) = slicing.printer_of(scene, plate) else {
            return Err(tr!("slicing-plate-no-printer", number = number));
        };
        let destination = network
            .destination_for(id, printer, on_scene.entry.send_to.as_deref(), &mut taken)
            .map_err(|reason| tr!("slicing-plate-cannot", number = number, reason = reason))?;
        to.push((plate, destination));
    }
    Ok(to)
}
