//! Files the system asks the window to open: a double-click or *Open with* in a file manager,
//! several at once, and those another copy of the app was started with (ADR 0533).

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use super::{SlicerApp, open_by_what_it_is};
use crate::files::{Handed, PROJECTS, has_extension};
use crate::i18n::tr;
use crate::status::Status;

/// How long no file may come before the ones waiting open: Explorer starts a copy of the app
/// for each file of a selection, and all of them stand on one plate.
const QUIET: Duration = Duration::from_millis(300);

/// Files waiting for the plate, in the order they open.
#[derive(Debug, Default)]
pub struct SystemFiles {
    waiting: VecDeque<PathBuf>,
    /// Projects named beside another, which a window has no second place for.
    left_out: usize,
    /// The first frame that saw the last of them; `None` until one has.
    quiet_since: Option<Instant>,
    /// The project held back by the question about unsaved work.
    asked_for: Option<PathBuf>,
}

impl SystemFiles {
    /// Takes files to open with those still waiting: a project first, since it takes the
    /// plate's place, then the models to stand on it.
    pub fn add(&mut self, files: Vec<PathBuf>) {
        let (mut projects, models): (Vec<_>, Vec<_>) = (self.waiting.drain(..))
            .chain(files)
            .partition(|path| has_extension(path, &PROJECTS));
        self.left_out += projects.len().saturating_sub(1);
        projects.truncate(1);
        self.waiting.extend(projects.into_iter().chain(models));
        self.quiet_since = None;
    }

    /// Whether no more files are likely to come beside those waiting.
    fn is_ready(&mut self) -> bool {
        let since = self.quiet_since.get_or_insert_with(Instant::now);
        since.elapsed() >= QUIET
    }

    /// Lets the files go that were to stand on a project the user kept their plate over.
    fn settle_question(&mut self, open: Option<&Path>) {
        if self
            .asked_for
            .take()
            .is_some_and(|asked| open != Some(&asked))
        {
            self.waiting.clear();
            self.left_out = 0;
        }
    }
}

impl SlicerApp {
    /// Opens the files waiting, up to one that has to ask about unsaved work first.
    pub(super) fn open_system_files(&mut self, ctx: &egui::Context) {
        if crate::project::is_asking(&self.window()) {
            return;
        }
        self.system_files
            .settle_question(self.doc.project.path.as_deref());
        if !self.system_files.waiting.is_empty() && !self.system_files.is_ready() {
            ctx.request_repaint_after(QUIET);
            return;
        }
        while let Some(path) = self.system_files.waiting.pop_front() {
            open_by_what_it_is(&mut self.window(), Handed::Path(path.clone()));
            if crate::project::is_asking(&self.window()) {
                self.system_files.asked_for = Some(path);
                return;
            }
        }
        self.tell_of_projects_left_out();
    }

    fn tell_of_projects_left_out(&mut self) {
        let count = std::mem::take(&mut self.system_files.left_out);
        if count > 0 {
            self.machine.status = Status::Info(tr!("projects-left-out", count = count));
        }
    }

    /// Takes the files other copies of the app were started with, and comes to the front.
    pub(super) fn take_from_other_copies(
        &mut self,
        batches: Vec<Vec<PathBuf>>,
        ctx: &egui::Context,
    ) {
        if batches.is_empty() {
            return;
        }
        for files in batches {
            self.system_files.add(files);
        }
        for command in [
            egui::ViewportCommand::Minimized(false),
            egui::ViewportCommand::Focus,
            // Wayland lets no window take the focus itself, only ask to be looked at.
            egui::ViewportCommand::RequestUserAttention(egui::UserAttentionType::Informational),
        ] {
            ctx.send_viewport_cmd(command);
        }
        ctx.request_repaint();
    }
}

#[cfg(test)]
mod tests;
