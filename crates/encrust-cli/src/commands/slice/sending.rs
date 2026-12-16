//! Where each plate of `slice --all-plates --send` goes, every printer reached and asked
//! before any plate is cut, as the window's Send all; a plate on a printer that takes no
//! files over the network is written and not sent (ADR 0499).

use std::path::Path;

use anyhow::{Context, Result, bail};
use core_engine::project::Manifest;
use printer_link::Wire;
use printer_profiles::{Connection, PrinterProfile};

use crate::args::JobArgs;
use crate::commands::{GlobalArgs, printer};
use crate::exit::Stop;
use crate::project;

/// The printer one plate goes to, reached.
pub(super) struct PlateDestination {
    pub plate: u32,
    address: String,
    wire: Wire,
}

/// Where each of `plates` goes: `--send-to` for a lone plate, else the address its project
/// names, else a listed printer no other plate takes; refused unless every one answers, free.
pub(super) fn destinations(
    manifest: &Manifest,
    plates: &[u32],
    job: &JobArgs,
) -> Result<Vec<PlateDestination>> {
    let asked = job.profile.send_to.as_deref();
    if asked.is_some() && plates.len() > 1 {
        bail!(
            "--send-to names one printer for {} plates; put each plate's on it with \
             --plate N --send-to ADDRESS --project-out",
            plates.len()
        );
    }
    let mut taken: Vec<String> = Vec::new();
    let mut to = Vec::with_capacity(plates.len());
    for &plate in plates {
        let printer = project::machine(manifest, plate, job)?.printer;
        if printer.connection == Connection::None {
            continue;
        }
        refuse_unlisted(&printer, asked)
            .with_context(|| format!("plate {} cannot go", plate + 1))?;
        let bound = asked.or(manifest.send_to_of(plate));
        let taken_now: Vec<&str> = taken.iter().map(String::as_str).collect();
        let first = reached(&printer, (plate, bound), &taken_now);
        let tried = printer.machine_for(None, None, &taken_now);
        let free = || {
            (printer.machines.iter())
                .filter(|m| !taken_now.contains(&m.address.trim()))
                .filter(|m| tried.is_none_or(|tried| tried.address != m.address))
                .find_map(|m| reached(&printer, (plate, Some(&m.address)), &taken_now).ok())
        };
        let destination = match (first, bound) {
            (Err(_), None) if let Some(free) = free() => free,
            (first, _) => first.with_context(|| format!("plate {} cannot go", plate + 1))?,
        };
        taken.push(destination.address.clone());
        to.push(destination);
    }
    Ok(to)
}

/// `plate`'s printer at the machine `bound` names, else the first free one `machine_for`
/// picks, once it answers and is not printing.
fn reached(
    printer: &PrinterProfile,
    (plate, bound): (u32, Option<&str>),
    taken: &[&str],
) -> Result<PlateDestination> {
    let machine = printer::machine_for(Some(printer), bound, taken)?;
    let wire = machine.wire()?;
    let state = printer_link::state(&wire)
        .with_context(|| format!("cannot ask {} what it is doing", wire.name()))?;
    if state.busy {
        bail!("{} is printing", wire.name());
    }
    Ok(PlateDestination {
        plate,
        address: machine.address,
        wire,
    })
}

/// Refuses a `--send-to` the plate's printer does not list, rather than sending elsewhere.
fn refuse_unlisted(printer: &PrinterProfile, asked: Option<&str>) -> Result<()> {
    match asked {
        Some(address) if printer.machine_at(address).is_none() => {
            bail!("{} lists no printer at {address}", printer.name)
        }
        _ => Ok(()),
    }
}

impl PlateDestination {
    /// Sends `output` there, and starts it where `start`; answers what its report says.
    pub fn send(
        &self,
        output: &Path,
        start: bool,
        global: &GlobalArgs,
        stop: &Stop,
    ) -> Result<serde_json::Value> {
        let wire = &self.wire;
        let file = printer::upload(wire, output, global.shows_progress(), stop)?;
        if start {
            printer::start_on(wire, &file, stop)?;
        }
        if global.talks() {
            match start {
                true => println!("{} is printing {file}", wire.name()),
                false => println!("{file} is on {}", wire.name()),
            }
        }
        Ok(serde_json::json!({ "printer": self.address, "file": file, "started": start }))
    }
}

#[cfg(test)]
mod tests {
    use printer_profiles::{NetworkMachine, PrinterProfile};

    use super::refuse_unlisted;

    #[test]
    fn a_send_to_the_printer_does_not_list_is_refused() {
        let printer = PrinterProfile {
            machines: vec![NetworkMachine {
                name: String::new(),
                address: "10.0.0.1".to_owned(),
                board: None,
            }],
            ..PrinterProfile::default()
        };
        assert!(refuse_unlisted(&printer, Some(" 10.0.0.1")).is_ok());
        let error = refuse_unlisted(&printer, Some("10.0.0.9")).expect_err("not listed");
        assert!(error.to_string().contains("10.0.0.9"), "{error:#}");
    }
}
