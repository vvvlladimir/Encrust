use super::{Network, Target};
use crate::i18n::tr;
use crate::job::{Action, SendJob, SendOutcome, SendRequest};
use crate::scene::PlateKey;
use crate::status::Status;
use printer_link::Wire;
use std::path::{Path, PathBuf};

/// Where a stack goes when it is written only to be sent.
#[cfg(not(target_arch = "wasm32"))]
pub fn temporary_path(name: &str) -> PathBuf {
    temporary_dir().join(name)
}

/// A folder of its own each time: a page's storage deletes a file in its own time, which must
/// not be that of the next one by the same name.
#[cfg(target_arch = "wasm32")]
pub fn temporary_path(name: &str) -> PathBuf {
    let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH);
    let folder = now.map_or(0, |since| since.as_millis()).to_string();
    temporary_dir().join(folder).join(name)
}

#[cfg(not(target_arch = "wasm32"))]
fn temporary_dir() -> PathBuf {
    std::env::temp_dir()
}

/// Only a name: `web::files` keeps what is written under it in the browser's own storage.
#[cfg(target_arch = "wasm32")]
fn temporary_dir() -> PathBuf {
    PathBuf::from("/to-send")
}

/// Deletes a file the window wrote for itself. One that is gone already is no trouble.
pub fn delete_temporary(path: &Path) {
    #[cfg(not(target_arch = "wasm32"))]
    let _ = std::fs::remove_file(path);
    #[cfg(target_arch = "wasm32")]
    crate::web::files::forget_to_send(path);
}

/// A file the window wrote for itself is deleted once another takes its place; one the
/// user named is theirs and stays.
pub fn is_temporary(path: &Path) -> bool {
    path.starts_with(temporary_dir())
}

/// The Send plates sheet while it is open: the plates switched off for this run, which
/// last no longer than the sheet (`docs/design/ui-screens/windows.md`).
#[derive(Debug, Default)]
pub struct SendSheet {
    pub skipped: std::collections::HashSet<PlateKey>,
}

/// Where a file goes, fixed when the send was asked for: a plate brought to the front while
/// its file is cut does not turn it to the printer of another (ADR 0499).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Destination {
    /// What the printer is called in front of the user.
    pub name: String,
    /// What the window remembers it by; see `Target::key`.
    pub key: String,
    pub wire: Wire,
}

impl Destination {
    pub(super) fn of(network: &Network, target: &Target<'_>) -> Self {
        Self {
            name: network.label(target),
            key: target.key(),
            wire: target.wire(),
        }
    }
}

/// A file a printer holds and has not started, and the plate it was cut from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Landed {
    pub file: String,
    pub plate: PlateKey,
}

/// A file waiting its turn to go up, one errand running at a time.
pub(super) struct Upload {
    to: Destination,
    path: PathBuf,
    plate: PlateKey,
}

impl Network {
    /// Where the bound printer is, as a file asked for now is sent there.
    pub fn destination(&self) -> Option<Destination> {
        Some(Destination::of(self, &self.target()?))
    }

    /// Sends a file of `plate` to the bound printer; the file stays, for whoever owns it to
    /// delete.
    pub fn send(&mut self, path: PathBuf, plate: PlateKey) {
        if let Some(to) = self.destination() {
            self.send_to(to, path, plate);
        }
    }

    /// Sends a file of `plate` to `to`, after the files waiting before it.
    pub fn send_to(&mut self, to: Destination, path: PathBuf, plate: PlateKey) {
        self.uploads.push_back(Upload { to, path, plate });
        self.next_upload();
    }

    /// Sends a file of `plate` sliced anew: what landed of that plate on any printer before is
    /// an older plate, and none of them is offered to start it any more; other plates' stay.
    pub fn send_new(&mut self, to: Destination, path: PathBuf, plate: PlateKey) {
        self.sent.retain(|_, landed| landed.plate != plate);
        self.send_to(to, path, plate);
    }

    /// Starts the next file waiting, while no errand runs.
    fn next_upload(&mut self) {
        if self.job.is_some() {
            return;
        }
        let Some(Upload { to, path, plate }) = self.uploads.pop_front() else {
            return;
        };
        self.sent.remove(&to.key);
        self.uploading = Some(plate);
        self.job = Some(SendJob::spawn(SendRequest {
            name: to.name,
            key: to.key,
            wire: to.wire,
            action: Action::Upload { path },
        }));
    }

    /// Why no other file may go up now: an upload or a start already runs, on its file, or
    /// files wait their turn.
    pub fn sending(&self) -> Option<String> {
        self.job.as_ref().map(SendJob::label).or_else(|| {
            let next = self.uploads.front()?;
            Some(tr!("network-sending", name = next.to.name.clone()))
        })
    }

    /// The file of `plate` waiting to be started on the bound printer, which only that printer
    /// holds.
    pub fn sent_here(&self, plate: PlateKey) -> Option<&str> {
        let key = self.target()?.key();
        let landed = self.sent.get(&key).filter(|landed| landed.plate == plate)?;
        Some(landed.file.as_str())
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

    /// Starts the file of `plate` last sent to the bound printer, the one the user watched land
    /// there.
    pub fn start_print(&mut self, plate: PlateKey, status: &mut Status) {
        let filename = self.sent_here(plate).map(str::to_owned);
        let (Some(filename), Some(target)) = (filename, self.target()) else {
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
        let plate = self.uploading.take();
        match outcome {
            SendOutcome::Sent { printer, filename } => {
                *status = Status::Info(tr!(
                    "network-sent",
                    file = filename.clone(),
                    printer = printer.clone()
                ));
                if let Some(plate) = plate {
                    let landed = Landed {
                        file: filename,
                        plate,
                    };
                    self.sent.insert(key, landed);
                }
            }
            SendOutcome::Printing { printer, filename } => {
                *status = Status::Info(tr!(
                    "network-printing",
                    printer = printer.clone(),
                    file = filename.clone()
                ));
                self.sent.remove(&key);
            }
            SendOutcome::Cancelled => {
                self.uploads.clear();
                *status = Status::Info(tr!("network-cancelled"));
            }
            SendOutcome::Failed(message) => self.failed.push(message),
        }
        self.next_upload();
        if self.job.is_none() && !self.failed.is_empty() {
            let failed = std::mem::take(&mut self.failed).join("; ");
            *status = Status::failed(&anyhow::Error::msg(failed));
        }
        self.job.is_some()
    }
}

#[cfg(test)]
mod tests;
