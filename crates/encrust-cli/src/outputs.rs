//! What no output of a run takes the place of, a saved project and the files the run reads, and
//! the files it writes beside its main one, held until it ends well.

use std::cell::RefCell;
use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use core_pipeline::{NewFile, written_through};

use crate::args::JobArgs;
use crate::stage::describes_a_project;

/// The files a run reads, each where [`place_of`] finds it.
#[derive(Default)]
pub struct FilesRead(HashSet<PathBuf>);

impl FilesRead {
    pub fn of<'a>(files: impl IntoIterator<Item = &'a PathBuf>) -> Self {
        Self(files.into_iter().map(|file| place_of(file)).collect())
    }

    /// Refuses `output` where writing it, past a link too, would replace one of these files or
    /// make a project, which only `--project-out` does.
    pub fn refuse_output(&self, output: &Path) -> Result<()> {
        let written = written_through(output);
        if self.0.contains(&place_of(output)) {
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

/// The file writing to `path` reaches, one name however it was typed: past its links and `..`,
/// and case folded where macOS and Windows take `Part` and `part` for one file.
fn place_of(path: &Path) -> PathBuf {
    let written = written_through(path);
    let whole = std::path::absolute(&written).unwrap_or(written);
    let resolved = whole.ancestors().find_map(|dir| {
        let rest = whole.strip_prefix(dir).ok()?;
        Some(dir.canonicalize().ok()?.join(rest))
    });
    let place = resolved.unwrap_or(whole);
    if cfg!(any(target_os = "macos", windows)) {
        return place.to_string_lossy().to_lowercase().into();
    }
    place
}

/// Refuses `output` where `job` writes its loops or its project to the same file, which one of
/// the two would lose.
pub fn refuse_twice(output: &Path, job: &JobArgs) -> Result<()> {
    refuse_same(output, "--parts-loops-out", &job.model.parts_loops_out)?;
    refuse_same(output, "--project-out", &job.edits.project_out)
}

/// Refuses `output` where `flag` names `other` the same file.
pub fn refuse_same(output: &Path, flag: &str, other: &Option<PathBuf>) -> Result<()> {
    if (other.as_deref()).is_some_and(|other| place_of(other) == place_of(output)) {
        bail!(
            "{} is written by {flag} too; write under another name",
            output.display()
        );
    }
    Ok(())
}

/// Files a run wrote aside, which take their place only once the run has ended well: one that
/// fails, is stopped or is refused by `--strict` leaves what stood there.
#[derive(Default)]
pub struct Held(RefCell<Vec<HeldFile>>);

struct HeldFile {
    file: NewFile,
    path: PathBuf,
    /// Run once the file is in its place.
    kept: Box<dyn FnOnce(&Path)>,
}

impl Held {
    /// Holds `file`, written for `path`; `kept` is told once it stands there.
    pub(crate) fn hold(&self, file: NewFile, path: &Path, kept: impl FnOnce(&Path) + 'static) {
        self.0.borrow_mut().push(HeldFile {
            file,
            path: path.to_owned(),
            kept: Box::new(kept),
        });
    }

    /// Writes `text` aside for `path` and holds it.
    pub(crate) fn hold_text(&self, path: &Path, text: &str) -> Result<()> {
        let written = NewFile::beside(path).and_then(|mut file| {
            file.sink().write_all(text.as_bytes())?;
            Ok(file)
        });
        let file = written.with_context(|| format!("cannot write {}", path.display()))?;
        self.hold(file, path, |_| ());
        Ok(())
    }

    /// Ends the run: every file held takes its place, or none where `--strict` `refused` it.
    pub fn settle(&self, refused: bool) -> Result<()> {
        for HeldFile { file, path, kept } in self.0.take() {
            if refused {
                tracing::warn!("--strict: {} was not kept", path.display());
                continue;
            }
            file.keep()
                .with_context(|| format!("cannot write {}", path.display()))?;
            kept(&path);
        }
        Ok(())
    }
}
