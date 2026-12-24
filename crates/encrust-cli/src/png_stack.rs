use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use core_analysis::Measured;

use core_pipeline::Tolerance;
use core_raster::{LayerRuns, RasterSettings};
use core_slicer::{Solid, Windows};

use crate::exit::Stop;
use crate::raster_report::RasterReport;
use crate::slice_report::SliceReport;
use crate::stack::{report_for, stream_into};

/// Slices and rasterises into `stack` as `layer_NNNN.png`, a window at a time.
#[allow(clippy::too_many_arguments)]
pub fn write_stack(
    solid: &Solid,
    windows: &Windows,
    slice: &mut SliceReport,
    settings: &RasterSettings,
    stack: &mut NewStack,
    tolerance: &Tolerance,
    window: usize,
    fold: Measured,
    stop: &Stop,
) -> Result<RasterReport> {
    let mut report = report_for(stack.directory.clone(), settings, fold);
    windows.stream(solid, |sliced| {
        stop.check()?;
        slice.absorb(sliced);
        stream_into(
            &mut report,
            &sliced.layers,
            windows.plan(),
            tolerance,
            window,
            to_png,
            |png| stack.push(&png),
        )
    })?;
    Ok(report)
}

/// A stack written aside, in a folder inside its directory, whose layers replace those of the
/// stack before only by [`NewStack::keep`]; dropped before that, it is removed.
pub struct NewStack {
    directory: PathBuf,
    aside: PathBuf,
    written: usize,
    /// Whether this run made the directory, and so takes it back with the stack.
    created: bool,
}

impl NewStack {
    /// An empty stack for `directory`, refused where a layer's name is taken by a folder.
    pub fn beside(directory: &Path) -> Result<Self> {
        let created = !directory.exists();
        let stack = Self {
            directory: directory.to_owned(),
            aside: directory.join(format!("encrust-{}.part", std::process::id())),
            written: 0,
            created,
        };
        fs::create_dir_all(&stack.aside)
            .with_context(|| format!("cannot create {}", directory.display()))?;
        if let Some(taken) = layers_in(directory)?.iter().find(|path| path.is_dir()) {
            bail!("{} is a folder, not a layer", taken.display());
        }
        Ok(stack)
    }

    fn push(&mut self, png: &[u8]) -> Result<()> {
        let path = layer_path(&self.aside, self.written);
        self.written += 1;
        fs::write(&path, png).with_context(|| format!("cannot write {}", path.display()))
    }

    /// Takes the layers of the stack before out of the directory and puts these in.
    pub fn keep(mut self) -> Result<()> {
        for old in layers_in(&self.directory)? {
            fs::remove_file(&old).with_context(|| format!("cannot remove {}", old.display()))?;
        }
        self.created = false;
        for index in 0..self.written {
            let path = layer_path(&self.directory, index);
            fs::rename(layer_path(&self.aside, index), &path)
                .with_context(|| format!("cannot write {}", path.display()))?;
        }
        Ok(())
    }
}

impl Drop for NewStack {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.aside);
        if self.created {
            // Fails, and so keeps the directory, if anything else has landed in it since.
            let _ = fs::remove_dir(&self.directory);
        }
    }
}

/// Expands a layer into the same 8-bit greyscale PNG the archive containers hold one of
/// per layer, which is why the encoding lives beside what every format shares.
fn to_png(layer: &LayerRuns) -> Result<Vec<u8>> {
    core_format::encode_grey(layer).context("cannot encode a layer as a PNG")
}

fn layer_path(directory: &Path, index: usize) -> PathBuf {
    directory.join(format!("layer_{index:04}.png"))
}

/// Everything in `directory` under a name [`layer_path`] gives.
fn layers_in(directory: &Path) -> Result<Vec<PathBuf>> {
    let mut layers = Vec::new();
    for entry in
        fs::read_dir(directory).with_context(|| format!("cannot read {}", directory.display()))?
    {
        let path = entry?.path();
        if is_layer(&path) {
            layers.push(path);
        }
    }
    Ok(layers)
}

fn is_layer(path: &Path) -> bool {
    let index = (path.file_name().and_then(|name| name.to_str()))
        .and_then(|name| name.strip_prefix("layer_")?.strip_suffix(".png"))
        .and_then(|digits| digits.parse().ok());
    index.is_some_and(|index| path.file_name() == layer_path(Path::new(""), index).file_name())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn layer_numbers_are_padded_so_they_sort() {
        assert_eq!(
            layer_path(Path::new("out"), 7),
            PathBuf::from("out/layer_0007.png")
        );
    }

    #[test]
    fn only_a_name_the_stack_gives_is_a_layer() {
        for layer in ["out/layer_0007.png", "out/layer_12345.png"] {
            assert!(is_layer(Path::new(layer)), "{layer}");
        }
        for other in ["layer_7.png", "layer_0007.jpg", "layer_top.png", "0007.png"] {
            assert!(!is_layer(Path::new(other)), "{other}");
        }
    }
}
