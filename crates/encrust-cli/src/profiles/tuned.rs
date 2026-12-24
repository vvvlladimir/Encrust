//! A resin set up on the printer a run names, by id or by file.

use std::path::Path;

use anyhow::Result;
use printer_profiles::{Catalogue, MaterialProfile, PrinterProfile};

use super::catalogue;

/// The printer a run prints on, as it was named.
pub(crate) enum OnPrinter<'a> {
    /// By its id in the catalogue.
    Id(&'a str),
    /// By a file, which may be one of the catalogue's printers written out.
    File(&'a Path, &'a PrinterProfile),
}

/// `resin` as `printer` starts from it, saying which of its tables the run cannot take: one for
/// a printer the catalogue has none of, or any where the printer's file is none of them.
pub(crate) fn tuned_on(
    resin: &MaterialProfile,
    printer: Option<&OnPrinter<'_>>,
) -> Result<MaterialProfile> {
    if resin.printers.is_empty() {
        return Ok(resin.clone());
    }
    let catalogue = catalogue()?;
    warn_of_unknown_printers(resin, &catalogue);
    let id = match printer {
        None => None,
        Some(OnPrinter::Id(id)) => Some(*id),
        Some(OnPrinter::File(path, profile)) => {
            let id = catalogue.id_of_printer(profile);
            if id.is_none() {
                tracing::warn!(
                    "{} is no printer of your catalogue, by its maker and name, so {}'s own \
                     numbers are used and none of those it has for one printer",
                    path.display(),
                    resin.name
                );
            }
            id
        }
    };
    Ok(id.map_or_else(|| resin.clone(), |id| resin.starting_point(id)))
}

fn warn_of_unknown_printers(resin: &MaterialProfile, catalogue: &Catalogue) {
    for id in catalogue.unknown_printers_of(resin) {
        tracing::warn!(
            "{} has numbers for {id}, and no printer of your catalogue has that id: they are \
             used by none",
            resin.name
        );
    }
}
