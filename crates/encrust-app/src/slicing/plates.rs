//! Each plate's machine taken into hand with the plate, and its print settings parked while
//! it is out of sight (ADR 0498).

use std::collections::HashMap;

use printer_profiles::{MaterialProfile, PrinterProfile};

use super::{PrintSettings, Slicing};
use crate::i18n::tr;
use crate::job::SlicedFormat;
use crate::scene::{PlateKey, Scene, ScenePlate};

/// The catalogue ids of a printer and a resin.
pub type MachineIds = (Option<String>, Option<String>);

/// Which plate's machine is in hand, and what each plate left keeps of the panel.
#[derive(Default)]
pub struct PlateHands {
    bound: Option<Bound>,
    parked: HashMap<PlateKey, Parked>,
}

/// The plate whose machine is in hand, and the ids its entry named when it was taken.
struct Bound {
    key: PlateKey,
    named: MachineIds,
}

/// What a plate out of sight keeps of the Print settings panel; none of it is saved (ADR 0380).
#[derive(Clone)]
struct Parked {
    print: PrintSettings,
    format: SlicedFormat,
}

/// The printer and resin in hand, and the panel over them, as a run on another plate puts
/// them back.
struct Hand {
    printer: Option<PrinterProfile>,
    printer_id: Option<String>,
    base_material: MaterialProfile,
    resin_id: Option<String>,
    chosen_resin: bool,
    parked: Parked,
}

/// The printer and resin a plate named that this catalogue does not have, which the
/// window kept its own in place of.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NotHere {
    pub printer: Option<String>,
    pub resin: Option<String>,
}

impl NotHere {
    /// What the status line says of them, or `None` when both were found.
    pub fn note(&self) -> Option<String> {
        match (&self.printer, &self.resin) {
            (None, None) => None,
            (Some(printer), None) => {
                Some(tr!("project-missing-printer", printer = printer.clone()))
            }
            (None, Some(resin)) => Some(tr!("project-missing-resin", resin = resin.clone())),
            (Some(printer), Some(resin)) => Some(tr!(
                "project-missing-both",
                printer = printer.clone(),
                resin = resin.clone()
            )),
        }
    }
}

/// What following the plate in front asks of the window.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Followed {
    /// The ids the plate is to name: those in hand, where they differ from what it named.
    pub named: Option<MachineIds>,
    /// Whether the plate's own printer and resin were taken into hand, so the build plate is
    /// drawn under them again.
    pub taken: bool,
}

impl Slicing {
    /// Keeps `plate`, the one in front, and the machine in hand one: a plate come to the front
    /// brings its machine and panel, and a printer or resin picked becomes the plate's.
    pub fn follow(&mut self, plate: &ScenePlate) -> Followed {
        let named = plate.machine();
        let held = self.machine_ids();
        match &self.plates.bound {
            Some(bound) if bound.key == plate.key && bound.named == named => {
                if held == named {
                    return Followed::default();
                }
                self.bind_to(plate.key, held.clone());
                return Followed {
                    named: Some(held),
                    taken: false,
                };
            }
            Some(bound) if bound.key != plate.key => self.park(bound.key),
            _ => {}
        }
        self.take_plate(plate);
        let now = self.machine_ids();
        self.bind_to(plate.key, now.clone());
        Followed {
            named: (now != named).then_some(now),
            taken: true,
        }
    }

    /// Makes `plate` the one whose machine is in hand, as it stands: what a project opened
    /// onto it has just taken.
    pub fn bind(&mut self, plate: &ScenePlate) {
        self.bind_to(plate.key, self.machine_ids());
    }

    fn bind_to(&mut self, key: PlateKey, named: MachineIds) {
        self.plates.bound = Some(Bound { key, named });
    }

    /// Takes the printer of this id where it is the user's and the resin where the catalogue
    /// has it; answers those not here. An id not here, or none, keeps the one in hand.
    pub fn take_machine(&mut self, (printer, resin): MachineIds) -> NotHere {
        let mut not_here = NotHere::default();
        if let Some(id) = printer {
            match self.yours(&id).cloned() {
                Some(profile) => self.set_printer(profile, Some(id)),
                None => not_here.printer = Some(id),
            }
        }
        if let Some(id) = resin {
            match self.catalogue.resin(&id) {
                Ok(entry) => {
                    let resin = entry.profile.clone();
                    self.resin_id = Some(id);
                    self.set_material(resin);
                }
                Err(_) => not_here.resin = Some(id),
            }
        }
        // A resin not set up on the machine in hand gives way to one that is, or to none.
        self.reload_resin();
        not_here
    }

    /// Takes `plate`'s printer and resin into hand, with the panel it was left with.
    fn take_plate(&mut self, plate: &ScenePlate) -> NotHere {
        let not_here = self.take_machine(plate.machine());
        self.take_profile_settings();
        if let Some(parked) = self.plates.parked.get(&plate.key).cloned() {
            self.put_print_settings(parked.print);
            self.set_format(parked.format);
        }
        not_here
    }

    fn park(&mut self, key: PlateKey) {
        let parked = self.parked();
        self.plates.parked.insert(key, parked);
    }

    fn parked(&self) -> Parked {
        Parked {
            print: self.print_settings(),
            format: self.format,
        }
    }

    fn hand(&self) -> Hand {
        Hand {
            printer: self.printer.clone(),
            printer_id: self.printer_id.clone(),
            base_material: self.base_material.clone(),
            resin_id: self.resin_id.clone(),
            chosen_resin: self.chosen_resin,
            parked: self.parked(),
        }
    }

    fn put_hand(&mut self, hand: Hand) {
        self.printer = hand.printer;
        self.printer_id = hand.printer_id;
        self.base_material = hand.base_material;
        self.resin_id = hand.resin_id;
        self.chosen_resin = hand.chosen_resin;
        self.put_print_settings(hand.parked.print);
        self.format = hand.parked.format;
        self.chosen += 1;
    }

    /// The id and profile of the printer `plate` prints on: the one in hand for the plate in
    /// front, else the catalogue's of the id it names.
    pub fn printer_of<'a>(
        &'a self,
        scene: &'a Scene,
        plate: u32,
    ) -> (Option<&'a str>, Option<&'a PrinterProfile>) {
        if plate == scene.active_plate() {
            return (self.printer_id.as_deref(), self.printer.as_ref());
        }
        let id = scene
            .plates()
            .get(plate as usize)
            .and_then(|e| e.entry.printer.as_deref());
        let profile = id
            .and_then(|id| self.catalogue.printer(id).ok())
            .map(|e| &e.profile);
        (id, profile)
    }

    /// The printer and resin of these ids the window would not find, as `take_machine` would.
    fn not_here(&self, (printer, resin): &MachineIds) -> NotHere {
        NotHere {
            printer: printer.clone().filter(|id| self.yours(id).is_none()),
            resin: resin.clone().filter(|id| self.catalogue.resin(id).is_err()),
        }
    }

    /// The printer of this id, where it is the user's: a shipped machine the user never added
    /// is still in the library, but not theirs.
    fn yours(&self, id: &str) -> Option<&PrinterProfile> {
        let entry = self.catalogue.printer(id).ok()?;
        crate::settings::installed(&entry.source).then_some(&entry.profile)
    }

    /// The container `plate` is written into where it is not the one the output was named
    /// for: the one picked for it while it was in front, else its printer's.
    fn extension_of(&self, plate: &ScenePlate) -> Option<&'static str> {
        let in_hand = self
            .plates
            .bound
            .as_ref()
            .is_some_and(|b| b.key == plate.key);
        let id = plate.entry.printer.as_deref().filter(|_| !in_hand)?;
        let printer = &self.catalogue.printer(id).ok()?.profile;
        let own = core_engine::plate_extension(Some(id), self.printer_id.as_deref(), printer);
        let picked = (self.plates.parked.get(&plate.key))
            .map(|parked| parked.format)
            .filter(|format| SlicedFormat::choices_for(printer).any(|f| f == *format))
            .filter(|format| own.is_some() || *format != self.format);
        picked.map(SlicedFormat::extension).or(own)
    }

    /// What `work` answers with `plate`'s printer, resin and panel in hand, told which of them
    /// are not here; the ones in hand are put back after.
    pub fn on_machine_of<R>(
        &mut self,
        scene: &Scene,
        plate: u32,
        work: impl FnOnce(&mut Self, NotHere) -> R,
    ) -> R {
        let entry = scene.plates().get(plate as usize);
        let in_hand = |entry: &ScenePlate| {
            (self.plates.bound.as_ref()).is_some_and(|bound| bound.key == entry.key)
        };
        let Some(entry) = entry.filter(|entry| !in_hand(entry)) else {
            return work(self, NotHere::default());
        };
        let back = self.hand();
        let not_here = self.take_plate(entry);
        let answer = work(self, not_here);
        self.put_hand(back);
        answer
    }
}

mod run;

pub use run::Queued;

#[cfg(test)]
mod tests;
