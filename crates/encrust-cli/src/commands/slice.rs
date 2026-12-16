use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, bail};
use core_engine::project::{Manifest, Project};

use crate::args::JobArgs;
use crate::batch::{ModelReport, PlateReport};
use crate::commands::{GlobalArgs, printer};
use crate::exit::{Exit, Stop};
use crate::pipeline::{Outcome, Watch, slice_staged};
use crate::stage::Staged;
use crate::{json, project, recipe, stage};

/// Where the sliced output goes when `-o` does not say.
const OUT: &str = "out";

#[derive(clap::Args, Debug)]
pub struct SliceCommand {
    #[command(flatten)]
    pub plate: PlateArgs,

    /// Where the sliced output goes. The extension picks the container; a name without
    /// one is a directory for a PNG stack. `out` unless a --recipe saves the plate itself.
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Slice every plate of a project holding a model, each into a file named after it
    /// beside the output, as the window's Slice all plates does.
    #[arg(long, conflicts_with = "plate")]
    pub all_plates: bool,

    /// Send each plate --all-plates writes to the printer on the network its project names
    /// for it, as the window's Send all plates does; a plate that cannot go is named at the end.
    #[arg(long, requires = "all_plates")]
    pub send: bool,

    /// Start each plate sent once it is there.
    #[arg(long, requires = "send")]
    pub start: bool,

    #[command(flatten)]
    pub job: JobArgs,
}

/// What goes on the plate: models, or one file that describes a whole plate.
#[derive(clap::Args, Debug)]
pub struct PlateArgs {
    /// Meshes to slice together (`.stl`, `.obj`, `.3mf`), or one plate file (`.toml`) or
    /// project (`.encrust`).
    #[arg(required = true, value_name = "INPUT")]
    pub inputs: Vec<PathBuf>,

    /// Spread the models over the plate, biggest first, rather than leave each where its
    /// file put it.
    #[arg(long)]
    pub arrange: bool,

    /// Which plate of a project to slice, counted from one; the plate it was saved on
    /// without it.
    #[arg(long, value_name = "N")]
    pub plate: Option<u32>,
}

impl PlateArgs {
    /// Refuses a directory, which is a batch's input and not a model.
    pub fn check(&self) -> Result<()> {
        if let Some(dir) = self.inputs.iter().find(|path| path.is_dir()) {
            bail!(
                "{} is a directory; `encrust batch` slices a folder of models",
                dir.display()
            );
        }
        Ok(())
    }

    /// Whether this is one model alone, whose report keeps the shape a batch gives each.
    pub fn is_one_model(&self) -> bool {
        matches!(self.inputs.as_slice(), [only] if !stage::describes_a_plate(only))
    }
}

impl SliceCommand {
    pub fn run(&self, global: &GlobalArgs, stop: &Stop) -> Result<Exit> {
        self.job.profile.refuse_standard_machine()?;
        self.plate.check()?;
        if self.all_plates {
            return self.run_every_plate(global, stop);
        }
        let (report, clean) = self.slice_inputs(global, stop)?;
        if let Some(report) = report {
            json::print(&report)?;
        }
        Ok(self.exit(clean))
    }

    /// Each plate holding a model into its own file, one JSON document over them all.
    fn run_every_plate(&self, global: &GlobalArgs, stop: &Stop) -> Result<Exit> {
        let path = match self.plate.inputs.as_slice() {
            [path] if stage::describes_a_project(path) => path,
            _ => bail!("--all-plates slices the plates of one project (.encrust)"),
        };
        crate::project::refuse_for_projects(&self.job)?;
        if project::shaped_by_flags(&self.job, self.plate.arrange) {
            bail!("--all-plates slices the plates as saved; shape one with --plate N first");
        }
        let opened = project::updated((project::open(path)?, None), &self.job)?;
        let (project, _) = self.job.edits.applied(opened)?;
        let plates = project::printable_plates(&project.manifest);
        if plates.is_empty() {
            bail!("{} holds nothing to print", path.display());
        }
        let mut reports = Vec::with_capacity(plates.len());
        let mut clean = true;
        let files = plates
            .iter()
            .map(|&(plate, name)| {
                Ok(core_engine::PlateFile {
                    plate,
                    name,
                    stem: None,
                    extension: self.extension_of(&project.manifest, plate)?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let output = self.output.clone().unwrap_or_else(|| PathBuf::from(OUT));
        let mut unsent = Vec::new();
        for (plate, output) in core_engine::plate_outputs(&output, &files) {
            stop.check()?;
            if global.talks() {
                println!("Plate {} into {}", plate + 1, output.display());
            }
            let (mut report, plate_clean) =
                self.slice_plate(path, &project, plate, &output, global, stop)?;
            clean &= plate_clean;
            if self.send {
                let sent = self.send_plate(&project.manifest, plate, &output, global, stop);
                let sent = match sent {
                    Ok(sent) => sent,
                    Err(error) if crate::exit::is_cancelled(&error) => return Err(error),
                    Err(error) => {
                        unsent.push(format!("plate {}: {error:#}", plate + 1));
                        serde_json::json!({ "error": format!("{error:#}") })
                    }
                };
                if let Some(report) = report.as_mut() {
                    report["sent"] = sent;
                }
            }
            reports.extend(report);
        }
        if global.json {
            json::print(&serde_json::json!({ "plates": reports }))?;
        }
        if !unsent.is_empty() {
            bail!("not every plate was sent: {}", unsent.join("; "));
        }
        Ok(self.exit(clean))
    }

    /// Sends `output`, the file of `plate`, to the printer the project names for it, or
    /// `--send-to`, and starts it under `--start`; answers what its report says of it.
    fn send_plate(
        &self,
        manifest: &Manifest,
        plate: u32,
        output: &Path,
        global: &GlobalArgs,
        stop: &Stop,
    ) -> Result<serde_json::Value> {
        let printer = project::machine(manifest, plate, &self.job)?.printer;
        let asked = self.job.profile.send_to.as_deref();
        let machine = printer::machine_at(Some(&printer), asked.or(manifest.send_to_of(plate)))?;
        let wire = machine.wire()?;
        let file = printer::upload(&wire, output, global.shows_progress(), stop)?;
        if self.start {
            printer::start_on(&wire, &file, stop)?;
        }
        if global.talks() {
            match self.start {
                true => println!("{} is printing {file}", wire.name()),
                false => println!("{file} is on {}", wire.name()),
            }
        }
        Ok(serde_json::json!({ "printer": machine.address, "file": file, "started": self.start }))
    }

    /// The container `plate` is written into when it prints on another printer than the plate
    /// the project was saved on, which `-o` names; none of its own under `--printer`.
    fn extension_of(&self, manifest: &Manifest, plate: u32) -> Result<Option<&'static str>> {
        if self.job.profile.profile.is_some() || self.job.profile.printer_id().is_some() {
            return Ok(None);
        }
        let printer = project::machine(manifest, plate, &self.job)?.printer;
        let typed_for = manifest.machine_of(manifest.active_plate).0;
        let printer_id = manifest.machine_of(plate).0;
        Ok(core_engine::plate_extension(
            printer_id, typed_for, &printer,
        ))
    }

    /// Slices what the inputs stage, the `--plate` of a project if given, into the output.
    fn slice_inputs(
        &self,
        global: &GlobalArgs,
        stop: &Stop,
    ) -> Result<(Option<serde_json::Value>, bool)> {
        let started = Instant::now();
        let output = self.output_asked()?;
        let watch = global.watch(stop);
        let plate = &self.plate;
        let mut staged =
            stage::stage(&plate.inputs, plate.arrange, plate.plate, &self.job, &watch)?;
        match output {
            Some(output) => self.finish(&mut staged, &output, global, &watch, started),
            None => self.saved(&mut staged, global, started),
        }
    }

    /// Where the final plate goes: `-o`, else `out`, or nowhere for a recipe that saves it.
    fn output_asked(&self) -> Result<Option<PathBuf>> {
        if let Some(output) = &self.output {
            return Ok(Some(output.clone()));
        }
        let Some(asked) = self.job.recipe.as_deref() else {
            return Ok(Some(PathBuf::from(OUT)));
        };
        if !recipe::Asked::of(&self.job)?.is_some_and(|recipe| recipe.saves()) {
            bail!(
                "--recipe {asked} has no save step and -o was not given, so nothing would be \
                 written; give -o, or a save step"
            );
        }
        Ok(None)
    }

    /// The report of a plate a recipe's save step wrote, which stands for `-o`'s.
    fn saved(
        &self,
        staged: &mut Staged,
        global: &GlobalArgs,
        started: Instant,
    ) -> Result<(Option<serde_json::Value>, bool)> {
        let Some(saved) = staged.saved.take() else {
            bail!("the recipe's save step did not run, so nothing was written; give -o");
        };
        let outcome = Outcome {
            parts: std::mem::take(&mut staged.parts),
            output: saved.output,
            slice: saved.slice,
            raster: saved.raster,
        };
        self.reported(&outcome, global, started)
    }

    fn slice_plate(
        &self,
        path: &Path,
        project: &Project,
        plate: u32,
        output: &Path,
        global: &GlobalArgs,
        stop: &Stop,
    ) -> Result<(Option<serde_json::Value>, bool)> {
        let started = Instant::now();
        let watch = global.watch(stop);
        let mut staged = project::stage(path, project, Some(plate), (&self.job, &None))?;
        self.finish(&mut staged, output, global, &watch, started)
    }

    /// Cuts the staged plate into `output`; answers its report under `--json` and whether it
    /// came out clean.
    fn finish(
        &self,
        staged: &mut Staged,
        output: &Path,
        global: &GlobalArgs,
        watch: &Watch,
        started: Instant,
    ) -> Result<(Option<serde_json::Value>, bool)> {
        let (slice, raster) = slice_staged(staged, output, &self.job, watch)?;
        let outcome = Outcome {
            parts: std::mem::take(&mut staged.parts),
            output: output.to_owned(),
            slice,
            raster,
        };
        self.reported(&outcome, global, started)
    }

    /// The JSON report of `outcome` under `--json`, and whether it came out clean.
    fn reported(
        &self,
        outcome: &Outcome,
        global: &GlobalArgs,
        started: Instant,
    ) -> Result<(Option<serde_json::Value>, bool)> {
        let clean = outcome.is_clean();
        if !global.json {
            return Ok((None, clean));
        }
        let report = if self.plate.is_one_model() {
            serde_json::to_value(ModelReport::sliced(outcome, started.elapsed()))
        } else {
            serde_json::to_value(PlateReport::sliced(
                &self.plate.inputs,
                outcome,
                started.elapsed(),
            ))
        };
        Ok((Some(report?), clean))
    }

    fn exit(&self, clean: bool) -> Exit {
        if self.job.strict && !clean {
            Exit::Unclean
        } else {
            Exit::Success
        }
    }
}
