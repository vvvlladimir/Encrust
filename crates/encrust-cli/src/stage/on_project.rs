//! A saved plate shaped by the flags: the objects `--only` names, else every one on the plate,
//! repaired, placed, modelled and finished by the edits a run of models makes (ADR 0458).

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result, bail};
use core_edit::ObjectId;
use core_engine::project::{Project, SlicingState};

use super::document::{Seed, Staging};
use super::joint::CutReports;
use super::{Finished, Part, Shaping, finished, landing, laying, modelled, placed, repaired};
use crate::args::JobArgs;
use crate::pipeline::{OrientSummary, Watch, saved_model_report};
use crate::profiles::Chosen;
use crate::recipe;

/// What shaping a plate found of its objects, which the project written does not hold.
#[derive(Default)]
pub(crate) struct Told {
    pub(super) cuts: CutReports,
    oriented: HashMap<ObjectId, OrientSummary>,
    finished: HashMap<ObjectId, Finished>,
}

impl Told {
    /// Gives each of `parts` its cut, the way the search stood it, the drains found, the
    /// supports a repair removed and the contacts no column could stand under.
    pub(crate) fn give(mut self, parts: &mut [Part]) {
        self.cuts.give(parts);
        for part in parts {
            let Some(id) = part.id else { continue };
            part.oriented = self.oriented.remove(&id);
            let Some(done) = self.finished.remove(&id) else {
                continue;
            };
            part.drains = done.drains;
            if let (Some(stands), Some(asked)) = (&mut part.supports, done.supports) {
                stands.unheld = asked.unheld;
            }
        }
    }
}

/// `project`'s plate `plate` with every flag given made as edits of the objects they shape,
/// then spread over the plate where `arrange`.
pub(crate) fn shaped(
    path: &Path,
    (mut project, seed): (Project, Seed),
    plate: u32,
    (job, arrange): (&JobArgs, bool),
    watch: &Watch,
) -> Result<((Project, Seed), Told)> {
    let machine = crate::project::machine(&project.manifest, plate, job)?;
    let stand_in = crate::project::stands_in(&machine, job);
    let named = project.manifest.machine_of(plate).0;
    // The standard machine only checks: a plate it stands in for keeps the layout of its own.
    let printer_changed =
        !stand_in && !job.profile.standard_machine && machine.printer_id.as_deref() != named;
    let printer = (!stand_in).then_some(&machine.printer);
    let drift_mm = machine.resin.compensation.fit_drift_mm();
    project.manifest.active_plate = plate;
    let only = job.only.iter().copied().map(ObjectId).collect();
    let mut staging = Staging::of_project(project, plate, only, seed);
    let unknown = staging.unknown_only();
    if !unknown.is_empty() {
        let ids: Vec<String> = unknown.iter().map(|id| id.0.to_string()).collect();
        bail!(
            "--only {} names no object of plate {}",
            ids.join(","),
            plate + 1
        );
    }
    let first = staging.targets(0).first().copied();
    let mesh = first.and_then(|id| staging.mesh(id));
    let mesh = mesh.context("the plate holds no model for the flags to shape")?;
    let mut found = vec![(saved_model_report(path, &mesh, printer)?, None)];
    let entries = [(path.to_path_buf(), Shaping::of(job)?)];
    job.hollow.check_flags()?;
    if printer_changed {
        landing::onto_the_plate(&mut staging, printer, watch)?;
    }
    repaired::repaired(&mut staging, &mut found, &entries, watch)?;
    placed::placed(
        &mut staging,
        &mut found,
        &entries,
        (machine.printer_id.as_deref(), printer),
        watch,
    )?;
    repaired::pressed(&mut staging, &entries, watch)?;
    modelled::modelled(
        &mut staging,
        (&job.model, core_engine::drift_of(&machine.resin)),
        None,
        watch,
    )?;
    super::refuse_past_any_stack(&staging, job, machine.resin.layer_height_mm)?;
    let finished = finished::finished(&mut staging, &entries, (printer, drift_mm), watch)?;
    let mut oriented = staging.take_oriented();
    oriented.extend(first.zip(found.pop().and_then(|(_, oriented)| oriented)));
    let told = Told {
        cuts: std::mem::take(&mut staging.cuts),
        oriented,
        finished: finished.into_iter().collect(),
    };
    staging = answered(staging, path, &machine, job, watch)?;
    placed::copied(&mut staging, &entries, printer, watch)?;
    if arrange {
        laying::arranged(&mut staging, &entries, printer, watch)?;
    }
    Ok((staging.into_project(), told))
}

/// Refuses several projects every flag that shapes models; a run that only draws or writes
/// them keeps `--only`, which picks objects of the plate once laid.
pub(super) fn refuse_for_several(job: &JobArgs) -> Result<()> {
    let mut shaping = job.clone();
    if job.profile.shapes_only {
        shaping.only.clear();
    }
    if crate::project::shaped_by_flags(&shaping, false) {
        bail!(
            "several projects take no flag that shapes models; write them to one with \
             --project-out first, then give the flags on that project"
        );
    }
    Ok(())
}

/// `staging` with Check's answers the flags ask for, on the machine the run slices for.
fn answered(
    staging: Staging,
    path: &Path,
    machine: &core_engine::Machine,
    job: &JobArgs,
    watch: &Watch,
) -> Result<Staging> {
    if !job.fixes.asked() {
        return Ok(staging);
    }
    let chosen = Chosen {
        printer: Some(machine.printer.clone()),
        material: machine.resin.clone(),
        invented_exposure: false,
    };
    let ctx = recipe::Ctx {
        job,
        chosen: &chosen,
        watch,
    };
    recipe::answered(staging, path, &ctx)
}

/// `opened` with `plate` on the printer and resin the flags name by id, every plate on them
/// where asked, and sent to `--send-to` (ADR 0498, 0499); a changed machine drops kept steps.
/// A printer named alone takes its resin as the window's does (`Catalogue::resin_on`).
pub(crate) fn named_on_plate(
    (mut project, seed): (Project, Seed),
    plate: u32,
    job: &JobArgs,
) -> Result<(Project, Seed)> {
    let manifest = &mut project.manifest;
    let flags = &job.profile;
    let (was_printer, was_resin) = manifest.machine_of(plate);
    let named_printer = match (&flags.profile, flags.printer.as_deref()) {
        (None, Some(id)) => Some(id),
        _ => None,
    };
    let resin = match (&flags.material, &flags.resin, named_printer) {
        (None, Some(id), _) => Some(id.clone()),
        (None, None, Some(id)) if Some(id) != was_printer => {
            let catalogue = crate::profiles::catalogue()?;
            catalogue.resin_on(id, was_resin).map(str::to_owned)
        }
        _ => was_resin.map(str::to_owned),
    };
    let printer = named_printer.or(was_printer).map(str::to_owned);
    let mut changed = manifest.machine_of(plate) != (printer.as_deref(), resin.as_deref());
    if changed {
        if plate == manifest.active_plate
            && let Some(id) = printer.as_deref().filter(|id| Some(*id) != was_printer)
        {
            let catalogue = crate::profiles::catalogue()?;
            manifest.slicing.format = SlicingState::on(&catalogue.printer(id)?.profile).format;
        }
        manifest.set_machine(plate, printer, resin);
        // Refused here, before `--project-out` keeps a plate that names what cannot be printed on.
        crate::project::machine(manifest, plate, job)?;
    }
    if job.edits.machine_on_every_plate {
        changed |= manifest.share_machine(plate);
    }
    if let Some(address) = &flags.send_to {
        manifest.set_send_to(plate, Some(address.clone()));
    }
    Ok(match changed {
        true => (project, None),
        false => (project, seed),
    })
}
