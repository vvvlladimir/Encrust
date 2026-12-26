//! `estimate --all-plates`: each plate holding a model checked on its own printer and resin,
//! the plates `slice --all-plates` would cut (ADR 0498).

use std::time::Instant;

use anyhow::{Result, bail};
use serde_json::json;

use super::EstimateCommand;
use crate::batch::EstimateReport;
use crate::commands::GlobalArgs;
use crate::exit::{Exit, Stop};
use crate::pipeline::Watch;
use crate::stage::Part;
use crate::{estimate, json, project};

impl EstimateCommand {
    /// Checks each plate holding a model; one JSON document over them all, a report a plate.
    pub(super) fn run_every_plate(&self, global: &GlobalArgs, stop: &Stop) -> Result<Exit> {
        let inputs = &self.plate.inputs;
        let watch = Watch {
            writes: false,
            ..global.watch(stop)
        };
        let project = project::every_plate(inputs, (&self.job, self.plate.arrange), &watch)?;
        let plates = project::printable_plates(&project.manifest);
        if plates.is_empty() {
            bail!("{} holds nothing to print", inputs[0].display());
        }
        let mut reports = Vec::with_capacity(plates.len());
        let mut clean = true;
        for (plate, name) in plates {
            stop.check()?;
            let started = Instant::now();
            let mut staged = project::stage(&inputs[0], &project, Some(plate), (&self.job, &None))?;
            let estimate =
                estimate::estimate(&mut staged, &self.job.raster, self.quick_check, &watch)?;
            clean &= staged.parts.iter().all(Part::is_clean) && estimate.is_clean();
            if global.talks() {
                print!("Plate {} ({name})\n{estimate}", plate + 1);
            }
            let report = EstimateReport::of(inputs, &staged.parts, &estimate, started.elapsed());
            let (printer, resin) = project.manifest.machine_of(plate);
            reports.push(json!({
                "plate": plate + 1,
                "name": name,
                "printer": printer,
                "resin": resin,
                "report": report,
            }));
        }
        let refused = self.job.strict && !clean;
        watch.held.settle(refused)?;
        if global.json {
            json::print(&json!({ "plates": reports }))?;
        }
        Ok(match refused {
            true => Exit::Unclean,
            false => Exit::Success,
        })
    }
}
