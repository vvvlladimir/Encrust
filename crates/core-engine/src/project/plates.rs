//! Each plate of a project, and the printer and resin it prints on (ADR 0498).

use serde::{Deserialize, Serialize};

use super::Manifest;

/// One plate as the project names it: what the plate bar calls it, and the catalogue ids of
/// the machine it prints on, which the file names but does not carry (ADR 0261).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct PlateEntry {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub printer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resin: Option<String>,
    /// The address of the printer, among those its profile lists, the plate is sent to;
    /// `None` for the one last chosen for that profile (ADR 0499).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub send_to: Option<String>,
}

impl PlateEntry {
    /// A plate called `name` on the printer and resin of these ids.
    pub fn on(name: impl Into<String>, printer: Option<String>, resin: Option<String>) -> Self {
        Self {
            name: name.into(),
            printer,
            resin,
            send_to: None,
        }
    }

    /// Puts it on the printer and resin of these ids; moved to another printer, it forgets
    /// where it was sent, an address that printer does not list.
    pub fn put_on(&mut self, printer: Option<String>, resin: Option<String>) {
        if self.printer != printer {
            self.send_to = None;
        }
        (self.printer, self.resin) = (printer, resin);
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

    /// The address `plate` is sent to, as [`Manifest::plate`] finds it.
    pub fn send_to_of(&self, plate: u32) -> Option<&str> {
        self.plate(plate)?.send_to.as_deref()
    }

    /// Puts `plate` on the printer and resin of these ids as [`PlateEntry::put_on`], naming
    /// the plates up to it where they are not.
    pub fn set_machine(&mut self, plate: u32, printer: Option<String>, resin: Option<String>) {
        self.plate_mut(plate).put_on(printer, resin);
    }

    /// Sends `plate` to the printer at `address`, `None` for the one last chosen for its
    /// printer, naming the plates up to it where they are not.
    pub fn set_send_to(&mut self, plate: u32, address: Option<String>) {
        self.plate_mut(plate).send_to = address;
    }

    /// The entry of `plate`, the plates up to it named first on the first plate's machine.
    fn plate_mut(&mut self, plate: u32) -> &mut PlateEntry {
        let (printer, resin) = self.machine_of(0);
        let first = PlateEntry::on("", printer.map(str::to_owned), resin.map(str::to_owned));
        while self.plates.len() <= plate as usize {
            let name = format!("Plate {}", self.plates.len() + 1);
            self.plates.push(PlateEntry {
                name,
                ..first.clone()
            });
        }
        &mut self.plates[plate as usize]
    }
}

#[cfg(test)]
mod tests {
    use crate::project::Manifest;

    #[test]
    fn a_plate_put_on_another_printer_forgets_where_it_was_sent() {
        let mut manifest = Manifest::new(Some("a".to_owned()), Some("grey".to_owned()));
        manifest.set_send_to(0, Some("10.0.0.2".to_owned()));
        manifest.set_machine(0, Some("a".to_owned()), Some("clear".to_owned()));
        assert_eq!(
            manifest.send_to_of(0),
            Some("10.0.0.2"),
            "same printer, kept"
        );
        manifest.set_machine(0, Some("b".to_owned()), Some("clear".to_owned()));
        assert_eq!(manifest.send_to_of(0), None);
    }

    #[test]
    fn a_plate_past_the_named_ones_is_named_when_its_machine_is_set() {
        let mut manifest = Manifest::new(Some("a".to_owned()), Some("grey".to_owned()));
        manifest.set_machine(2, Some("b".to_owned()), None);
        assert_eq!(manifest.plates.len(), 3);
        assert_eq!(
            manifest.machine_of(1),
            (Some("a"), Some("grey")),
            "on the first's machine"
        );
        assert_eq!(manifest.machine_of(2), (Some("b"), None));
        assert_eq!(manifest.plates[2].name, "Plate 3");
    }
}
