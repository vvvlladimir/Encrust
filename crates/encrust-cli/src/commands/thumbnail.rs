use std::path::{Path, PathBuf};

use anyhow::{Context, Result};

use crate::commands::GlobalArgs;
use crate::exit::Exit;
use crate::json;
use crate::outputs::FilesRead;

#[derive(clap::Args, Debug)]
pub struct ThumbnailCommand {
    /// Project or sliced file, in any container this reads.
    pub file: PathBuf,

    /// Where the picture is written, as a PNG.
    #[arg(value_name = "PNG")]
    pub picture: PathBuf,

    /// Longest side of the picture, pixels; one the file holds smaller stays as it is.
    #[arg(long, value_name = "PX", default_value_t = 512,
          value_parser = clap::value_parser!(u32).range(1..))]
    pub size: u32,
}

/// The document `thumbnail --json` prints.
#[derive(serde::Serialize)]
struct Written<'a> {
    thumbnail: &'a Path,
    width_px: u32,
    height_px: u32,
}

impl ThumbnailCommand {
    pub fn run(&self, global: &GlobalArgs) -> Result<Exit> {
        FilesRead::of([&self.file]).refuse_output(&self.picture)?;
        let picture = core_engine::file_picture(&self.file, self.size)
            .with_context(|| format!("no picture for {}", self.file.display()))?;
        core_pipeline::replace_with(&self.picture, core_format::encode_colour(&picture)?)
            .with_context(|| format!("cannot write {}", self.picture.display()))?;
        if global.json {
            json::print(&Written {
                thumbnail: &self.picture,
                width_px: picture.width_px(),
                height_px: picture.height_px(),
            })?;
        } else if !global.quiet {
            println!("{}", self.picture.display());
        }
        Ok(Exit::Success)
    }
}
