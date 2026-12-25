//! What no output of a run takes the place of: a saved project, and the files the run reads.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::{Result, bail};
use core_pipeline::written_through;

use crate::stage::describes_a_project;

/// The models, plate files or sliced file a run reads, each past a link.
#[derive(Default)]
pub struct FilesRead(HashSet<PathBuf>);

impl FilesRead {
    pub fn of<'a>(files: impl IntoIterator<Item = &'a PathBuf>) -> Self {
        let found = files
            .into_iter()
            .filter_map(|file| file.canonicalize().ok());
        Self(found.collect())
    }

    /// Refuses `output` where writing it, past a link too, would replace one of these files or
    /// make a project, which only `--project-out` does.
    pub fn refuse_output(&self, output: &Path) -> Result<()> {
        let written = written_through(output);
        if self.0.contains(&written) {
            bail!(
                "{} is read from by this run; write under another name",
                output.display()
            );
        }
        let is_project = describes_a_project(output) || describes_a_project(&written);
        if is_project && !written.is_dir() {
            bail!(
                "{} names a project, which only --project-out writes; write under another name",
                output.display()
            );
        }
        Ok(())
    }
}
