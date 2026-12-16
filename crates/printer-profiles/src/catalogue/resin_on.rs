//! The resin a printer is put on with, one rule for the window and the command line (ADR 0158).

use super::{Catalogue, Source};

impl Catalogue {
    /// The resin to print on `printer` with: `resin` where it is set up on it, else the first
    /// of the user's set up on it; `None` where they have none there.
    pub fn resin_on<'a>(&'a self, printer: &str, resin: Option<&'a str>) -> Option<&'a str> {
        let set_up = |id: &&str| {
            self.resin(id)
                .is_ok_and(|e| e.profile.is_tuned_for(printer))
        };
        resin.filter(set_up).or_else(|| {
            (self.resins())
                .find(|e| matches!(e.source, Source::User(_)) && e.profile.is_tuned_for(printer))
                .map(|e| e.id.as_str())
        })
    }
}

#[cfg(test)]
mod tests {
    use crate::{MaterialProfile, PrinterTuning};

    use super::super::tests::in_its_own_dir;

    const MARS: &str = "elegoo-mars-3-pro";
    const SATURN: &str = "elegoo-saturn-4-ultra";

    fn tuned_for(printer: &str) -> MaterialProfile {
        let mut resin = MaterialProfile::default();
        resin
            .printers
            .insert(printer.to_owned(), PrinterTuning::default());
        resin
    }

    #[test]
    fn a_resin_set_up_on_the_printer_is_kept_and_another_gives_way_to_its_first() {
        in_its_own_dir("resin-on", |_, mut catalogue| {
            catalogue
                .save_resin("grey", &tuned_for(MARS))
                .expect("writable");
            catalogue
                .save_resin("clear", &tuned_for(SATURN))
                .expect("writable");
            assert_eq!(catalogue.resin_on(MARS, Some("grey")), Some("grey"));
            assert_eq!(catalogue.resin_on(SATURN, Some("grey")), Some("clear"));
            assert_eq!(catalogue.resin_on(SATURN, None), Some("clear"));
            assert_eq!(
                catalogue.resin_on("elegoo-mars-4-ultra", Some("grey")),
                None
            );
        });
    }
}
