use std::path::Path;

use anyhow::Context as _;
use printer_profiles::Connection;

use crate::file_name::{file_name, plate_stems};
use crate::i18n::tr;
#[cfg(not(target_arch = "wasm32"))]
use crate::job::{SlicedFormat, applied_to, dialog_filters};
use crate::network::{Reach, temporary_path};
use crate::panels::{Window, destination};
use crate::scene::PlateKey;
use crate::state::Machine;
use crate::ui::{companion_square, icon, primary_button, split_primary, theme};

pub(super) mod every_plate;

pub use every_plate::{offer as every_plate_offer, open_send_sheet};

/// What the keyboard shortcut and the File menu do: this plate into a file, refused for the
/// same reasons the press is greyed out.
pub fn slice_this_plate(window: &mut Window) {
    slice_to_file(window, Run::ThisPlate);
}

/// Every plate of the project, each into a file of its own beside the one the user names.
pub fn slice_every_plate(window: &mut Window) {
    slice_to_file(window, Run::EveryPlate);
}

fn slice_to_file(window: &mut Window, run: Run) {
    let can = match run {
        Run::ThisPlate => can_slice(window),
        Run::EveryPlate => (window.machine.slicing)
            .every_plate_blocker(&window.doc.scene)
            .is_none(),
    };
    if !can {
        return;
    }
    start(window, run, Via::File);
}

/// Whether a slice into a file may start: the press, the File menu and the key ask alike.
pub fn can_slice(window: &Window) -> bool {
    let slicing = &window.machine.slicing;
    slicing.job.is_none() && slicing.blocker(&window.doc.scene).is_none()
}

/// The plate card's primary action and its square: Slice and send, held while it runs, then
/// Start print; Slice to a file alone without a machine to take it (ADR 0348, 0382).
pub fn ui(ui: &mut egui::Ui, window: &mut Window) {
    let blocker = window.machine.slicing.blocker(&window.doc.scene);
    let free = can_slice(window);
    let bound = bound_machine(window.machine);
    let active = window.doc.scene.active_key();
    let sliced = (bound.as_ref())
        .and_then(|_| window.machine.slicing.kept_for(&window.doc.scene))
        .map(Path::to_path_buf);
    let slot = bound
        .as_ref()
        .and_then(|bound| send_slot(window.machine, bound, (sliced.is_some(), active)));
    let label = tr!(
        "slice-to",
        extension = window.machine.slicing.format.extension()
    );
    let saved_instead = bound
        .as_ref()
        .filter(|_| slot.is_none())
        .and_then(|bound| bound.blocker.as_ref())
        .map(|why| tr!("slice-saved-instead", why = why.clone()));
    let tooltip = tr!("slice-tooltip");
    let file_tip = blocker
        .as_deref()
        .or(saved_instead.as_deref())
        .unwrap_or(&tooltip);
    let every = every_plate::offer(window);
    let (press, every_press) = action_row(
        ui,
        (slot.as_ref(), every.as_ref()),
        (free, blocker.as_deref()),
        (&label, file_tip),
    );
    match press {
        Some(Press::Slice(via)) => start(window, Run::ThisPlate, via),
        Some(Press::SendSliced) => {
            if let Some(path) = sliced {
                window.machine.network.send(path, active);
            }
        }
        Some(Press::StartPrint) => {
            let machine = &mut *window.machine;
            machine.network.start_print(active, &mut machine.status);
        }
        None => {}
    }
    match every_press {
        Some(every_plate::Press::Slice) => slice_every_plate(window),
        Some(every_plate::Press::Send) => every_plate::open_send_sheet(window),
        None => {}
    }
}

/// The card's primary with its every-plate caret, and Slice to a file's square where the
/// primary sends; answers what was pressed (`docs/design/ui-screens.md`).
fn action_row(
    ui: &mut egui::Ui,
    (slot, every): (Option<&SendSlot>, Option<&every_plate::Offer>),
    (free, blocker): (bool, Option<&str>),
    (label, tip): (&str, &str),
) -> (Option<Press>, Option<every_plate::Press>) {
    let face = match slot {
        Some(slot) => send_face(slot, free, blocker),
        None => Face {
            label: label.to_owned(),
            hover: tip.to_owned(),
            enabled: free,
            press: Press::Slice(Via::File),
        },
    };
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme::BUTTON_GAP;
        let room = f32::from(u8::from(slot.is_some())) * (theme::PRIMARY_H + theme::BUTTON_GAP);
        let width = (ui.available_width() - room).max(0.0);
        let (primary, every) = ui
            .allocate_ui(egui::vec2(width, theme::PRIMARY_H), |ui| {
                primary_part(ui, &face, every)
            })
            .inner;
        let file = slot.is_some()
            && companion_square(ui, icon::SLICE_TO_FILE, tip, theme::PRIMARY_H, free).clicked();
        let primary = primary.then_some(face.press);
        (primary.or(file.then_some(Press::Slice(Via::File))), every)
    })
    .inner
}

/// The primary as `face` says, split with the every-plate caret where `every` is offered;
/// answers whether the primary was pressed, and what the caret's menu was.
fn primary_part(
    ui: &mut egui::Ui,
    face: &Face,
    every: Option<&every_plate::Offer>,
) -> (bool, Option<every_plate::Press>) {
    let Some(offer) = every else {
        let pressed = primary_button(ui, &face.label, face.enabled)
            .on_hover_text(&face.hover)
            .clicked();
        return (pressed, None);
    };
    let tip = tr!("slice-every-tooltip", count = offer.count);
    let (main, menu) = split_primary(ui, (&face.label, face.enabled), (&tip, true));
    let pressed = main.on_hover_text(&face.hover).clicked();
    (pressed, every_plate::menu(&menu, offer))
}

/// What the primary says and does: its words, its tooltip, whether it can be pressed.
struct Face {
    label: String,
    hover: String,
    enabled: bool,
    press: Press,
}

/// Slice and send, Send a file already sliced, or Start print once the file has landed.
fn send_face(slot: &SendSlot, free: bool, blocker: Option<&str>) -> Face {
    let (label, tooltip, enabled, press) = match slot.step {
        SendStep::Start => (
            tr!("slice-start-print"),
            tr!("slice-start-tooltip", name = slot.name.clone()),
            true,
            Press::StartPrint,
        ),
        SendStep::Resend => (
            tr!("slice-send-sliced"),
            tr!("slice-send-sliced-tooltip", name = slot.name.clone()),
            true,
            Press::SendSliced,
        ),
        SendStep::Offer | SendStep::Running => (
            tr!("slice-send"),
            tr!("slice-send-tooltip"),
            free && slot.step == SendStep::Offer,
            Press::Slice(Via::Printer),
        ),
    };
    let hover = match slot.step {
        SendStep::Offer => blocker.map_or(tooltip, str::to_owned),
        SendStep::Running => slot.running.clone().unwrap_or(tooltip),
        SendStep::Resend | SendStep::Start => tooltip,
    };
    Face {
        label,
        hover,
        enabled,
        press,
    }
}

/// What the plate's card offers the bound machine, and how far that errand has gone.
struct SendSlot {
    name: String,
    step: SendStep,
    /// What runs for it while it does: the slice, then the upload.
    running: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum SendStep {
    /// Slice and send: the machine answered and is free.
    Offer,
    /// Send: as Offer, but a file sliced from the plate as it stands goes as it is.
    Resend,
    /// Slicing for it, uploading, or starting; its card at the stage's foot tells how far.
    Running,
    /// The file landed and waits for a deliberate press to print.
    Start,
}

/// What the card's buttons were pressed for.
enum Press {
    Slice(Via),
    SendSliced,
    StartPrint,
}

fn send_slot(
    machine: &Machine,
    bound: &Bound,
    (sliced, plate): (bool, PlateKey),
) -> Option<SendSlot> {
    let network = &machine.network;
    let running = match machine.slicing.is_sending() {
        true => Some(tr!("slice-slicing")),
        false => (network.job.as_ref()).map(|_| tr!("network-sending", name = bound.name.clone())),
    };
    Some(SendSlot {
        step: step(
            bound,
            running.is_some(),
            network.sent_here(plate).is_some(),
            sliced,
        )?,
        name: bound.name.clone(),
        running,
    })
}

/// The send slot's step: an errand running wins, then a file waiting to print, then an
/// offer to a machine that answered and is free, for one not asked yet may be switched off.
fn step(bound: &Bound, running: bool, sent: bool, sliced: bool) -> Option<SendStep> {
    let offer = if sliced {
        SendStep::Resend
    } else {
        SendStep::Offer
    };
    match running {
        true => Some(SendStep::Running),
        false if sent => Some(SendStep::Start),
        false => (bound.reach == Reach::Answered && bound.blocker.is_none()).then_some(offer),
    }
}

/// The machine the printer in hand is bound to, as the row needs it: a profile that
/// states no connection, or names no machine, offers no sending at all.
struct Bound {
    name: String,
    reach: Reach,
    /// Why this machine cannot take what the window is set to write, or not now.
    blocker: Option<String>,
}

/// The bound machine once found, the network kept fresh by the printer row over the press.
fn bound_machine(machine: &Machine) -> Option<Bound> {
    let connection = destination::connection(machine);
    let network = &machine.network;
    if connection == Connection::None {
        return None;
    }
    let listed = network.chosen_machine()?;
    let target = network.resolve(listed)?;
    if !target.speaks(connection) {
        return None;
    }
    let name = network.label(&target);
    let sending = network
        .job
        .as_ref()
        .map(|_| tr!("network-sending", name = name.clone()));
    Some(Bound {
        reach: network.reach(&target),
        blocker: sending
            .or_else(|| network.blocker(machine.slicing.format))
            .or_else(|| network.busy()),
        name,
    })
}

/// Where what the press writes goes.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Via {
    File,
    Printer,
}

/// Whether the Slice button cuts what is in front of the user or the whole project.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Run {
    ThisPlate,
    EveryPlate,
}

/// Slices into a file the user names, the dialog opening on the template's name; or, `via` the
/// printer, into the temporary directory and on to the bound printer, fixed now.
fn start(window: &mut Window, run: Run, via: Via) {
    let scene = &window.doc.scene;
    let machine = &mut *window.machine;
    let (slicing, general) = (&mut machine.slicing, &machine.general);
    let name = file_name(scene, slicing, &general.file_name);
    if via == Via::Printer {
        let Some(to) = machine.network.destination() else {
            return;
        };
        slicing.forget_kept(scene.active_key());
        slicing.send_when_written(scene, scene.active_plate(), to);
        let started = slicing
            .start(scene, scene.active_plate(), temporary_path(&name))
            .context(tr!("slice-cannot-send"));
        let _ = machine.status.started(started);
        return;
    }
    ask_path(window, name.clone(), move |window, path| {
        slice_into(window, run, &name, &path);
    });
}

/// Slices into `path`, which the user named where `name` was proposed.
fn slice_into(window: &mut Window, run: Run, name: &str, path: &std::path::Path) {
    let scene = &window.doc.scene;
    let machine = &mut *window.machine;
    let (slicing, general) = (&mut machine.slicing, &machine.general);
    if run == Run::EveryPlate {
        // A name typed over the proposal is the stem every plate's file starts from; the
        // proposal kept is the template, filled for each plate in turn.
        let kept = path.file_stem().and_then(|stem| stem.to_str())
            == name.strip_suffix(&format!(".{}", slicing.format.extension()));
        let template = general.file_name.clone();
        let stems = kept.then(|| plate_stems(scene, slicing, &template));
        slicing.start_all(scene, path, stems.as_deref(), &mut machine.status);
        return;
    }

    let started = slicing
        .start(scene, scene.active_plate(), path.to_path_buf())
        .with_context(|| tr!("slice-cannot-slice-into", path = path.display().to_string()));
    let _ = machine.status.started(started);
}

#[cfg(not(target_arch = "wasm32"))]
fn ask_path(
    window: &mut Window,
    name: String,
    then: impl FnOnce(&mut Window<'_>, std::path::PathBuf) + Send + 'static,
) {
    let slicing = &window.machine.slicing;
    let format = slicing.format;
    // The chosen format goes first, so the dialog offers it; the others this machine can
    // be written into stay reachable, because the name is what decides in the end.
    let mut dialog = rfd::FileDialog::new().set_file_name(name);
    if let Some(folder) = &window.machine.general.sliced_dir {
        dialog = dialog.set_directory(folder);
    }
    let offered = slicing.printer.as_ref().map_or_else(
        || SlicedFormat::CHOICES.to_vec(),
        |printer| SlicedFormat::choices_for(printer).collect(),
    );
    for (label, extension) in dialog_filters(format, offered) {
        dialog = dialog.add_filter(label, &[extension]);
    }
    crate::dialogs::show(move || Some(applied_to(format, dialog.save_file()?)), then);
}

/// A browser asks where a download goes itself, so the file is only named.
#[cfg(target_arch = "wasm32")]
fn ask_path(
    window: &mut Window,
    name: String,
    then: impl FnOnce(&mut Window<'_>, std::path::PathBuf) + Send + 'static,
) {
    then(window, name.into());
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bound(reach: Reach, blocker: Option<&str>) -> Bound {
        Bound {
            name: "Bench A".to_owned(),
            reach,
            blocker: blocker.map(str::to_owned),
        }
    }

    #[test]
    fn only_a_free_machine_that_answered_offers_sending() {
        let offer = |bound: &Bound| step(bound, false, false, false) == Some(SendStep::Offer);
        assert!(offer(&bound(Reach::Answered, None)));
        assert!(
            !offer(&bound(Reach::Unasked, None)),
            "a machine not asked yet may be switched off"
        );
        assert!(!offer(&bound(Reach::Silent, None)));
        assert!(
            step(
                &bound(Reach::Answered, Some("printing")),
                false,
                false,
                false
            )
            .is_none()
        );
    }

    #[test]
    fn a_running_errand_holds_the_press_and_a_landed_file_offers_start() {
        let busy = bound(Reach::Answered, Some("sending"));
        assert!(step(&busy, true, false, false) == Some(SendStep::Running));
        assert!(
            step(&busy, true, true, false) == Some(SendStep::Running),
            "starting the print runs too"
        );
        assert!(step(&bound(Reach::Answered, None), false, true, false) == Some(SendStep::Start));
    }

    /// Another printer than the one the file landed on is offered the file as it was sliced,
    /// not Start print and not a second slice (#313).
    #[test]
    fn a_printer_without_the_sliced_file_is_offered_it_as_it_is() {
        let free = bound(Reach::Answered, None);
        assert!(step(&free, false, false, true) == Some(SendStep::Resend));
        assert!(
            step(&free, false, true, true) == Some(SendStep::Start),
            "the printer holding the file starts it"
        );
        assert!(
            step(
                &bound(Reach::Answered, Some("printing")),
                false,
                false,
                true
            )
            .is_none(),
            "a busy printer is sent nothing"
        );
    }
}
