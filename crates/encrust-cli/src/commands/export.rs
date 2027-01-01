use std::io;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use core_engine::{ExportedModel, export_models};
use core_mesh_io::{ExportPart, MeshFormat, write_mesh_until};
use serde::Serialize;

use crate::args::{JobArgs, warn_of_unexposed};
use crate::commands::GlobalArgs;
use crate::commands::slice::PlateArgs;
use crate::exit::{Exit, Stop};
use crate::json;
use crate::plate_objects::only;
use crate::stage::{self, Staged};

#[derive(clap::Args, Debug)]
pub struct ExportCommand {
    #[command(flatten)]
    pub plate: PlateArgs,

    /// Where the models go: `.3mf` keeps each model and its supports a named object,
    /// `.stl` puts every triangle in one list.
    #[arg(short, long, value_name = "PATH")]
    pub output: PathBuf,

    /// Leave the supports and the raft out, writing the models alone.
    #[arg(long)]
    pub without_supports: bool,

    #[command(flatten)]
    pub job: JobArgs,
}

impl ExportCommand {
    pub fn run(&self, global: &GlobalArgs, stop: &Stop) -> Result<Exit> {
        self.plate.check(&self.job)?;
        let Ok(format) = MeshFormat::for_path(&self.output) else {
            bail!(
                "{}: export writes a .3mf or an .stl, named by the extension",
                self.output.display()
            );
        };
        self.plate.refuse_writing_over(&self.output, &self.job)?;
        let watch = global.watch(stop);
        let plate = &self.plate;
        warn_of_unexposed(&self.job, "export writes the models");
        let job = self.job.shaping_only();
        let staged = stage::stage(&plate.inputs, plate.arrange, plate.plate, &job, &watch)?;
        if self.job.strict && !staged.parts.iter().all(stage::Part::is_clean) {
            watch.held.settle(true)?;
            Report::default().print(global)?;
            return Ok(Exit::Unclean);
        }
        let names = names(&staged);
        let models = only(&self.job.only, staged.models, &staged.model_ids)?;
        let names = only(&self.job.only, names, &staged.model_ids)?;
        if models.is_empty() {
            bail!("no model of the plate is left to export");
        }
        stop.check()?;
        let exported = export_models(&models, !self.without_supports);
        let parts: Vec<ExportPart<'_>> = (names.iter().zip(&exported))
            .map(|(name, model)| ExportPart {
                name,
                body: &model.body,
                supports: Some(&model.supports),
            })
            .collect();
        let written = core_pipeline::replace_file(&self.output, |sink| {
            write_mesh_until(format, &parts, sink, &|| stop.requested()).map_err(io::Error::other)
        });
        if written.is_err() {
            stop.check()?;
        }
        written.with_context(|| format!("cannot write {}", self.output.display()))?;
        watch.held.settle(false)?;
        let report = Report::of(&self.output, &names, &exported);
        report.print(global)?;
        Ok(Exit::Success)
    }
}

/// What each model is called: its object's name, a plug its holder's.
fn names(staged: &Staged) -> Vec<String> {
    let by_index = staged.parts.len() == staged.models.len();
    (0..staged.models.len())
        .map(|index| {
            let id = staged.model_ids.get(index);
            let part = match id {
                Some(id) if !by_index => staged.parts.iter().find(|part| part.id == Some(*id)),
                _ => staged.parts.get(index),
            };
            part.map_or_else(|| format!("model {}", index + 1), |part| part.name.clone())
        })
        .collect()
}

/// What `export` wrote, as `--json` gives it; no path where `--strict` wrote nothing.
#[derive(Serialize, Default)]
struct Report {
    path: Option<PathBuf>,
    models: Vec<ModelReport>,
}

#[derive(Serialize)]
struct ModelReport {
    name: String,
    triangles: usize,
    support_triangles: usize,
    /// Its drain holes could not be cut exactly, so the file has it whole there.
    holes_left_out: bool,
}

impl Report {
    fn of(path: &Path, names: &[String], exported: &[ExportedModel]) -> Self {
        let models = (names.iter().zip(exported))
            .map(|(name, model)| ModelReport {
                name: name.clone(),
                triangles: model.body.faces.len(),
                support_triangles: model.supports.faces.len(),
                holes_left_out: model.holes_left_out,
            })
            .collect();
        Self {
            path: Some(path.to_owned()),
            models,
        }
    }

    fn print(&self, global: &GlobalArgs) -> Result<()> {
        if global.json {
            return json::print(self);
        }
        for model in self.models.iter().filter(|model| model.holes_left_out) {
            eprintln!(
                "warning: the drain holes of {} could not be cut, so it is written whole",
                model.name
            );
        }
        if let Some(path) = &self.path
            && global.talks()
        {
            println!("Exported to {}", path.display());
            for model in &self.models {
                println!(
                    "  {:<28}{} triangles, {} in its supports",
                    model.name, model.triangles, model.support_triangles
                );
            }
        }
        Ok(())
    }
}
