use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::{Result, bail};
use core_engine::project::{Manifest, Project};

use crate::args::JobArgs;
use crate::batch::{ModelReport, PlateReport};
use crate::commands::GlobalArgs;
use crate::exit::{Exit, Stop};
use crate::outputs::{FilesRead, refuse_same, refuse_twice};
use crate::pipeline::{Outcome, Watch, slice_staged};
use crate::sliced_file::refuse_unknown_container;
use crate::stage::Staged;
use crate::{json, plate_file, project, recipe, stage};

mod sending;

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
    /// for it, as the window's Send all plates does; nothing is cut unless every one can go.
    #[arg(long, requires = "all_plates")]
    pub send: bool,

    /// Start each plate sent once it is there.
    #[arg(long, requires = "send")]
    pub start: bool,

    /// Leave plate N, counted from one, out of --all-plates, as a plate switched off in the
    /// window's Send plates; repeat it for more.
    #[arg(long = "skip-plate", value_name = "N", requires = "all_plates")]
    pub skip_plates: Vec<u32>,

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
    /// Refuses a directory, which is a batch's input and not a model, and loops written over
    /// what the plate is read from.
    pub fn check(&self, job: &JobArgs) -> Result<()> {
        if let Some(dir) = self.inputs.iter().find(|path| path.is_dir()) {
            bail!(
                "{} is a directory; `encrust batch` slices a folder of models",
                dir.display()
            );
        }
        let Some(loops) = &job.model.parts_loops_out else {
            return Ok(());
        };
        refuse_same(loops, "--project-out", &job.edits.project_out)?;
        self.refuse_read(loops, job)
    }

    /// Refuses `output` where it is a file the run reads, a project, or a file `job` writes
    /// beside it: what a run makes of a model never takes the model's place.
    pub fn refuse_writing_over(&self, output: &Path, job: &JobArgs) -> Result<()> {
        refuse_twice(output, job)?;
        self.refuse_read(output, job)
    }

    fn refuse_read(&self, output: &Path, job: &JobArgs) -> Result<()> {
        let mut read = self.inputs.clone();
        for file in &self.inputs {
            if stage::describes_a_plate(file) && !stage::describes_a_project(file) {
                read.extend(plate_file::model_paths(file)?);
            }
        }
        FilesRead::of(read.iter().chain(job.files_read())).refuse_output(output)
    }

    /// Whether this is one model alone, whose report keeps the shape a batch gives each.
    pub fn is_one_model(&self) -> bool {
        matches!(self.inputs.as_slice(), [only] if !stage::describes_a_plate(only))
    }
}

impl SliceCommand {
    pub fn run(&self, global: &GlobalArgs, stop: &Stop) -> Result<Exit> {
        self.job.profile.refuse_standard_machine()?;
        self.plate.check(&self.job)?;
        if let Some(output) = &self.output {
            refuse_unknown_container(output)?;
        }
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
        let path = &self.plate.inputs[0];
        let watch = global.watch(stop);
        let project =
            project::every_plate(&self.plate.inputs, (&self.job, self.plate.arrange), &watch)?;
        let mut plates = project::printable_plates(&project.manifest);
        plates.retain(|(plate, _)| !self.skip_plates.contains(&(plate + 1)));
        if plates.is_empty() {
            bail!("{} holds nothing to print", path.display());
        }
        let mut reports = Vec::with_capacity(plates.len());
        let mut clean = true;
        let files = self.plate_files(&project.manifest, &plates)?;
        let output = self.output.clone().unwrap_or_else(|| PathBuf::from(OUT));
        let outputs = core_engine::plate_outputs(&output, &files);
        for (_, output) in &outputs {
            self.plate.refuse_writing_over(output, &self.job)?;
        }
        let to = self.destinations(&project.manifest, &plates)?;
        let mut unsent = Vec::new();
        for (plate, output) in outputs {
            stop.check()?;
            if global.talks() {
                println!("Plate {} into {}", plate + 1, output.display());
            }
            let (mut report, plate_clean) =
                self.slice_plate(path, &project, plate, &output, global, stop)?;
            clean &= plate_clean;
            if let Some(to) = to.iter().find(|to| to.plate == plate) {
                let sent = self.sent(to, &output, (global, stop), &mut unsent)?;
                if let Some(report) = report.as_mut() {
                    report["sent"] = sent;
                }
            }
            reports.extend(report);
        }
        // Kept whatever was not sent: the plates cut from it stand.
        watch.held.settle(self.job.strict && !clean)?;
        if global.json {
            json::print(&serde_json::json!({ "plates": reports }))?;
        }
        if !unsent.is_empty() {
            bail!("not every plate was sent: {}", unsent.join("; "));
        }
        Ok(self.exit(clean))
    }

    /// Where each of `plates` goes under `--send`, every printer reached first; none without.
    fn destinations(
        &self,
        manifest: &Manifest,
        plates: &[(u32, &str)],
    ) -> Result<Vec<sending::PlateDestination>> {
        if !self.send {
            return Ok(Vec::new());
        }
        let numbers: Vec<u32> = plates.iter().map(|&(plate, _)| plate).collect();
        sending::destinations(manifest, &numbers, &self.job)
    }

    /// Each of `plates` as a file of the run, in its own printer's container.
    fn plate_files<'m>(
        &self,
        manifest: &Manifest,
        plates: &[(u32, &'m str)],
    ) -> Result<Vec<core_engine::PlateFile<'m>>> {
        (plates.iter())
            .map(|&(plate, name)| {
                Ok(core_engine::PlateFile {
                    plate,
                    name,
                    stem: None,
                    extension: self.extension_of(manifest, plate)?,
                })
            })
            .collect()
    }

    /// What sending `output` to `to` reports; a failed upload is named in `unsent` and the run
    /// goes on, a cancelled one ends it.
    fn sent(
        &self,
        to: &sending::PlateDestination,
        output: &Path,
        (global, stop): (&GlobalArgs, &Stop),
        unsent: &mut Vec<String>,
    ) -> Result<serde_json::Value> {
        match to.send(output, self.start, global, stop) {
            Ok(sent) => Ok(sent),
            Err(error) if crate::exit::is_cancelled(&error) => Err(error),
            Err(error) => {
                unsent.push(format!("plate {}: {error:#}", to.plate + 1));
                Ok(serde_json::json!({ "error": format!("{error:#}") }))
            }
        }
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
        if let Some(output) = &output {
            self.plate.refuse_writing_over(output, &self.job)?;
        }
        let watch = global.watch(stop);
        let plate = &self.plate;
        let mut staged =
            stage::stage(&plate.inputs, plate.arrange, plate.plate, &self.job, &watch)?;
        let Some(output) = output else {
            let (report, clean) = self.saved(&mut staged, global, started)?;
            watch.held.settle(self.job.strict && !clean)?;
            return Ok((report, clean));
        };
        self.finish(&mut staged, &output, global, &watch, started)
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
