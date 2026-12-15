use super::Network;
use crate::i18n::tr;
use crate::job::{Action, SendJob, SendOutcome, SendRequest};
use crate::status::Status;
use std::path::{Path, PathBuf};

/// Where a stack goes when it is written only to be sent.
pub fn temporary_path(name: &str) -> PathBuf {
    std::env::temp_dir().join(name)
}

/// A file the window wrote for itself is deleted once another takes its place; one the
/// user named is theirs and stays.
pub fn is_temporary(path: &Path) -> bool {
    path.starts_with(std::env::temp_dir())
}

impl Network {
    /// Sends a file to the bound printer; the file stays, for whoever owns it to delete.
    pub fn send(&mut self, path: PathBuf) {
        let Some(target) = self.target() else {
            return;
        };
        let (name, key, wire) = (self.label(&target), target.key(), target.wire());
        self.sent.remove(&key);
        self.job = Some(SendJob::spawn(SendRequest {
            name,
            key,
            wire,
            action: Action::Upload { path },
        }));
    }

    /// Sends a file sliced anew: what landed on any printer before is an older plate, and
    /// none of them is offered to start it any more.
    pub fn send_new(&mut self, path: PathBuf) {
        self.sent.clear();
        self.send(path);
    }

    /// Why no other file may go up now: an upload or a start already runs, on its file.
    pub fn sending(&self) -> Option<String> {
        self.job.as_ref().map(SendJob::label)
    }

    /// The file waiting to be started on the bound printer, which only that printer holds.
    pub fn sent_here(&self) -> Option<&str> {
        let key = self.target()?.key();
        self.sent.get(&key).map(String::as_str)
    }

    /// The bound printer a sliced file picked from disk goes to, by name, and why it cannot
    /// take one now; `None` while the profile in hand sends to no printer over `connection`.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn offer_picked(
        &self,
        connection: printer_profiles::Connection,
    ) -> Option<(String, Option<String>)> {
        if connection == printer_profiles::Connection::None {
            return None;
        }
        let listed = self.chosen_machine()?;
        let answering = self
            .resolve(listed)
            .filter(|target| self.reach(target) == super::Reach::Answered);
        let Some(target) = answering else {
            let name = listed.label().to_owned();
            return Some((
                name.clone(),
                Some(tr!("network-not-answering", name = name)),
            ));
        };
        let name = self.label(&target);
        let refused = if !target.speaks(connection) {
            Some(tr!(
                "slice-speaks-other",
                name = name.clone(),
                theirs = target.protocol().label(),
                ours = super::connection_label(connection)
            ))
        } else if self.job.is_some() {
            Some(tr!("network-sending", name = name.clone()))
        } else {
            self.busy()
        };
        Some((name, refused))
    }

    /// Starts the file last sent to the bound printer, the one the user watched land there.
    pub fn start_print(&mut self, status: &mut Status) {
        let (Some(filename), Some(target)) = (self.sent_here().map(str::to_owned), self.target())
        else {
            return;
        };
        let (name, key, wire) = (self.label(&target), target.key(), target.wire());
        *status = Status::Info(tr!(
            "network-starting",
            file = filename.clone(),
            name = name.clone()
        ));
        self.job = Some(SendJob::spawn(SendRequest {
            name,
            key,
            wire,
            action: Action::StartPrint { filename },
        }));
    }

    /// Drains the scan and the errand into the stage notice. Returns whether either is
    /// still running, which is what tells the window to keep repainting.
    pub fn poll(&mut self, status: &mut Status) -> bool {
        for watch in self.watches.values_mut() {
            while let Ok(reading) = watch.reports.try_recv() {
                watch.last = Some(reading);
            }
        }
        let extras = &mut self.extras;
        self.out
            .retain(|out| !out.take(extras.entry(out.key.clone()).or_default()));
        if !self.hold {
            for (key, errand) in self.wanted_pictures() {
                self.ask(&key, errand);
            }
        }
        let errands = !self.out.is_empty();
        self.take_scan() | self.take_job(status) | errands
    }

    pub(super) fn take_job(&mut self, status: &mut Status) -> bool {
        let Some(job) = self.job.as_mut() else {
            return false;
        };
        let Some(outcome) = job.poll() else {
            return true;
        };
        let key = job.key().to_owned();
        self.job = None;
        match outcome {
            SendOutcome::Sent { printer, filename } => {
                *status = Status::Info(tr!(
                    "network-sent",
                    file = filename.clone(),
                    printer = printer.clone()
                ));
                self.sent.insert(key, filename);
            }
            SendOutcome::Printing { printer, filename } => {
                *status = Status::Info(tr!(
                    "network-printing",
                    printer = printer.clone(),
                    file = filename.clone()
                ));
                self.sent.remove(&key);
            }
            SendOutcome::Cancelled => *status = Status::Info(tr!("network-cancelled")),
            SendOutcome::Failed(message) => {
                *status = Status::failed(&anyhow::Error::msg(message));
            }
        }
        false
    }
}

#[cfg(test)]
mod tests;
