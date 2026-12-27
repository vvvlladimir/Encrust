//! Files the system asks the window to open: a double-click or *Open with* in a file manager,
//! several at once, and those another copy of the app was started with (ADR 0533).

use std::collections::VecDeque;
use std::path::PathBuf;

use super::{SlicerApp, open_by_what_it_is};
use crate::files::{Handed, PROJECTS, has_extension};
use crate::i18n::tr;
use crate::status::Status;

/// Files waiting for the plate, in the order they open.
#[derive(Debug, Default)]
pub struct SystemFiles {
    waiting: VecDeque<PathBuf>,
    /// Projects named beside another, which a window has no second place for.
    left_out: usize,
}

impl SystemFiles {
    /// Takes files named together: a project first, since it takes the plate's place, then
    /// the models to stand on it.
    pub fn add(&mut self, files: Vec<PathBuf>) {
        let (mut projects, models): (Vec<_>, Vec<_>) = files
            .into_iter()
            .partition(|path| has_extension(path, &PROJECTS));
        self.left_out += projects.len().saturating_sub(1);
        projects.truncate(1);
        self.waiting.extend(projects.into_iter().chain(models));
    }
}

impl SlicerApp {
    /// Opens the files waiting, up to one that has to ask about unsaved work first.
    pub(super) fn open_system_files(&mut self) {
        while !crate::project::is_asking(&self.window()) {
            let Some(path) = self.system_files.waiting.pop_front() else {
                self.tell_of_projects_left_out();
                return;
            };
            open_by_what_it_is(&mut self.window(), Handed::Path(path));
        }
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
