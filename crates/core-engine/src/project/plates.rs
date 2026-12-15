//! Each plate of a project, and the printer and resin it prints on (ADR 0496).

use serde::{Deserialize, Serialize};

use super::Manifest;

/// One plate as the project names it: what the plate bar calls it, and the catalogue ids of
/// the machine it prints on, which the file names but does not carry (ADR 0261).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlateEntry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resin: Option<String>,
}

impl PlateEntry {
    /// A plate called `name` on the printer and resin of these ids.
    pub fn on(name: impl Into<String>, printer: Option<String>, resin: Option<String>) -> Self {
        Self {
            name: name.into(),
            printer,
            resin,
        }
    }
}

impl Manifest {
    /// The entry of `plate`; a plate an object stands on past the named ones prints on the
    /// first plate's machine.
    pub fn plate(&self, plate: u32) -> Option<&PlateEntry> {
        self.plates.get(plate as usize).or(self.plates.first())
    }

    /// The printer and resin ids of `plate`, as [`Manifest::plate`] finds it.
    pub fn machine_of(&self, plate: u32) -> (Option<&str>, Option<&str>) {
        self.plate(plate).map_or((None, None), |entry| {
            (entry.printer.as_deref(), entry.resin.as_deref())
        })
    }

    /// Puts `plate` on the printer and resin of these ids; a plate not named is left alone.
    pub fn set_machine(&mut self, plate: u32, printer: Option<String>, resin: Option<String>) {
        if let Some(entry) = self.plates.get_mut(plate as usize) {
            entry.printer = printer;
            entry.resin = resin;
        }
    }
}
