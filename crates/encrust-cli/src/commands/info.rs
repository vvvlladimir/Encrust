use std::num::NonZeroU32;
use std::path::PathBuf;

use anyhow::{Context, Result};

use crate::commands::GlobalArgs;
use crate::exit::Exit;
use crate::outputs::FilesRead;
use crate::{json, sliced_read};

#[derive(clap::Args, Debug)]
pub struct InfoCommand {
    /// Sliced file in any container this writes, whoever wrote it.
    pub file: PathBuf,

    /// Report one layer instead of decoding them all, counted from one as a printer's
    /// screen counts: where it sits, how long it burns and how much of the panel it lights.
    #[arg(long, value_name = "N")]
    pub layer: Option<NonZeroU32>,

    /// Where `--layer` writes its image.
    #[arg(long, value_name = "PATH", requires = "layer")]
    pub png: Option<PathBuf>,

    /// Where the file's own preview picture is written, as a PNG.
    #[arg(long, value_name = "PATH", conflicts_with = "layer")]
    pub thumbnail: Option<PathBuf>,
}

/// The document `info --layer N --json` prints: the layer, and the image where one was
/// asked for.
#[derive(serde::Serialize)]
struct OneLayer<'a, L: serde::Serialize> {
    layer: L,
    #[serde(skip_serializing_if = "Option::is_none")]
    png: Option<&'a std::path::Path>,
}

/// The document `info --json` prints: the file, and its preview's path where one was asked for.
#[derive(serde::Serialize)]
struct WholeFile<'a, F: serde::Serialize> {
    #[serde(flatten)]
    file: F,
    #[serde(skip_serializing_if = "Option::is_none")]
    thumbnail: Option<&'a std::path::Path>,
}

impl InfoCommand {
    pub fn run(&self, global: &GlobalArgs) -> Result<Exit> {
        for picture in self.png.iter().chain(&self.thumbnail) {
            FilesRead::of([&self.file]).refuse_output(picture)?;
        }
        if let Some(number) = self.layer {
            let layer = sliced_read::layer(&self.file, number.get())?;
            if let Some(png) = &self.png {
                core_pipeline::replace_with(png, layer.png()?)
                    .with_context(|| format!("cannot write {}", png.display()))?;
            }
            if global.json {
                json::print(&OneLayer {
                    layer: layer.document(),
                    png: self.png.as_deref(),
                })?;
            } else if !global.quiet {
                print!("{layer}");
                if let Some(png) = &self.png {
                    println!("  {:<14}{}", "written to", png.display());
                }
            }
            return Ok(Exit::Success);
        }
        let info = sliced_read::read(&self.file)?;
        if let Some(thumbnail) = &self.thumbnail {
            core_pipeline::replace_with(thumbnail, info.preview_png()?)
                .with_context(|| format!("cannot write {}", thumbnail.display()))?;
        }
        if global.json {
            json::print(&WholeFile {
                file: info.document(),
                thumbnail: self.thumbnail.as_deref(),
            })?;
        } else if !global.quiet {
            print!("{info}");
            if let Some(thumbnail) = &self.thumbnail {
                println!("  {:<14}{}", "preview to", thumbnail.display());
            }
        }
        Ok(Exit::Success)
    }
}
