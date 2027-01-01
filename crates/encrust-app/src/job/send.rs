use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Sender, TryRecvError};

use crate::i18n::tr;
use crate::job::reports::{Reports, reports_apart};
use printer_link::{SendError, Transfer, Wire};

/// What a job does to the printer it is pointed at.
pub enum Action {
    /// Send a file; it stays where it is, for whoever owns it.
    Upload { path: PathBuf },
    /// Start a file already on the printer.
    StartPrint { filename: String },
}

/// One errand to run against one printer, off the window's thread.
pub struct SendRequest {
    /// What the printer is called in front of the user.
    pub name: String,
    /// What the window remembers the printer by; see `Target::key`.
    pub key: String,
    pub wire: Wire,
    pub action: Action,
}

/// One message from the errand to the window.
#[derive(Debug, Clone, PartialEq)]
pub enum SendProgress {
    Uploading { sent_bytes: u64, total_bytes: u64 },
    Finished(SendOutcome),
}

/// How an errand ended.
#[derive(Debug, Clone, PartialEq)]
pub enum SendOutcome {
    /// The file is on the printer under this name, and can be started.
    Sent {
        printer: String,
        filename: String,
    },
    Printing {
        printer: String,
        filename: String,
    },
    Cancelled,
    /// The error chain flattened into one line, as the window has nowhere to print it.
    Failed(String),
}

/// A transfer or a print command running on its own thread.
pub struct SendJob {
    progress: Reports<SendProgress>,
    cancel: Arc<AtomicBool>,
    printer: String,
    key: String,
    sent_bytes: u64,
    total_bytes: u64,
    starting: bool,
    counts_bytes: bool,
}

impl SendJob {
    /// Starts the errand. The thread is detached and dropping the handle cancels it.
    pub fn spawn(request: SendRequest) -> Self {
        let (sender, progress, apart) = reports_apart();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);
        let printer = request.name.clone();
        let key = request.key.clone();
        let starting = matches!(request.action, Action::StartPrint { .. });
        let counts_bytes = request.wire.counts_bytes();

        #[cfg(not(target_arch = "wasm32"))]
        crate::job::spawn_apart(apart, move || {
            let outcome = run(&request, &worker_cancel, &sender, &mut from_disk);
            let _ = sender.send(SendProgress::Finished(outcome));
        });
        #[cfg(target_arch = "wasm32")]
        crate::web::thread::spawn_async(Some(apart), move || async move {
            let outcome = run_from_page(&request, &worker_cancel, &sender).await;
            let _ = sender.send(SendProgress::Finished(outcome));
        });

        Self {
            progress,
            cancel,
            printer,
            key,
            sent_bytes: 0,
            total_bytes: 0,
            starting,
            counts_bytes,
        }
    }

    /// Takes everything reported since the last frame, and the outcome once it ends.
    pub fn poll(&mut self) -> Option<SendOutcome> {
        loop {
            match self.progress.try_recv() {
                Ok(SendProgress::Uploading {
                    sent_bytes,
                    total_bytes,
                }) => {
                    self.sent_bytes = sent_bytes;
                    self.total_bytes = total_bytes;
                }
                Ok(SendProgress::Finished(outcome)) => return Some(outcome),
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    return Some(SendOutcome::Failed(tr!("job-thread-stopped-network")));
                }
            }
        }
    }

    /// The key of the printer the errand runs against.
    pub fn key(&self) -> &str {
        &self.key
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelling(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    /// Share of the file that has reached the printer, or `None` before the first packet
    /// and on a protocol that does not count them.
    pub fn fraction(&self) -> Option<f32> {
        (self.total_bytes > 0).then(|| self.sent_bytes as f32 / self.total_bytes as f32)
    }

    pub fn label(&self) -> String {
        if self.is_cancelling() {
            return tr!("job-cancelling");
        }
        if self.starting {
            return tr!("job-send-starting", printer = self.printer.clone());
        }
        // Without a byte count there is nothing to tell connecting from sending, so the
        // label says the thing that is true of both.
        match self.fraction().is_some() || !self.counts_bytes {
            true => tr!("network-sending", name = self.printer.clone()),
            false => tr!("job-send-connecting", printer = self.printer.clone()),
        }
    }
}

/// A job whose handle is gone has nobody left to report to.
impl Drop for SendJob {
    fn drop(&mut self) {
        self.cancel();
    }
}

/// Sends the file at a path to a printer: progress heard, a cancel asked for.
type Upload<'a> = dyn FnMut(&Wire, &Path, &mut dyn FnMut(Transfer), &dyn Fn() -> bool) -> Result<String, SendError>
    + 'a;

#[cfg(not(target_arch = "wasm32"))]
fn from_disk(
    wire: &Wire,
    path: &Path,
    progress: &mut dyn FnMut(Transfer),
    cancelled: &dyn Fn() -> bool,
) -> Result<String, SendError> {
    printer_link::upload(wire, path, progress, cancelled)
}

/// The errand on a page, whose file is opened first: only then may the worker block.
#[cfg(target_arch = "wasm32")]
async fn run_from_page(
    request: &SendRequest,
    cancel: &AtomicBool,
    sender: &Sender<SendProgress>,
) -> SendOutcome {
    let mut kept = match &request.action {
        Action::Upload { path } => match crate::web::files::open_to_send(path).await {
            Ok(file) => Some(file),
            Err(error) => {
                return SendOutcome::Failed(tr!("web-cannot-keep", error = error.to_string()));
            }
        },
        Action::StartPrint { .. } => None,
    };
    let outcome = run(
        request,
        cancel,
        sender,
        &mut |wire, path, progress, cancelled| {
            let name = path.file_name().unwrap_or_default().to_string_lossy();
            match kept.as_mut() {
                Some(file) => printer_link::upload_contents(wire, &name, file, progress, cancelled),
                None => Err(SendError::NeedsAPath {
                    printer: wire.name().to_owned(),
                }),
            }
        },
    );
    if let (SendOutcome::Sent { filename, .. }, Some(file)) = (&outcome, kept.as_mut()) {
        crate::web::pictures::keep(&request.wire, filename, file).await;
    }
    outcome
}

fn run(
    request: &SendRequest,
    cancel: &AtomicBool,
    sender: &Sender<SendProgress>,
    upload: &mut Upload<'_>,
) -> SendOutcome {
    let printer = request.name.clone();
    let cancelled = || cancel.load(Ordering::Relaxed);
    let finished = match &request.action {
        Action::Upload { path } => {
            let mut progress = |transfer: Transfer| {
                let _ = sender.send(SendProgress::Uploading {
                    sent_bytes: transfer.sent_bytes,
                    total_bytes: transfer.total_bytes,
                });
            };
            upload(&request.wire, path, &mut progress, &cancelled)
                .map(|filename| SendOutcome::Sent { printer, filename })
        }
        Action::StartPrint { filename } => {
            printer_link::start_print(&request.wire, filename).map(|()| SendOutcome::Printing {
                printer,
                filename: filename.clone(),
            })
        }
    };
    finished.unwrap_or_else(|error| failed(&error))
}

/// The window has one line to print a failure in, so the error chain is flattened.
fn failed(error: &SendError) -> SendOutcome {
    match error.is_cancelled() {
        true => SendOutcome::Cancelled,
        false => SendOutcome::Failed(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::job::reports::{counting, reports};
    use net_prusalink::Link;
    use net_sdcp::{Printer, Transport};
    use std::net::IpAddr;
    use std::sync::atomic::AtomicU32;

    fn a_printer() -> Printer {
        Printer {
            name: "Saturn".into(),
            model: "Saturn 4 Ultra".into(),
            brand: "ELEGOO".into(),
            address: IpAddr::from([127, 0, 0, 1]),
            mainboard_id: "ff".into(),
            brand_id: "00".into(),
            firmware: String::new(),
            protocol: String::new(),
            transport: Transport::WebSocket,
        }
    }

    /// A handle with no worker behind it, so the counters can be driven by hand.
    fn idle_job(progress: Reports<SendProgress>, starting: bool) -> SendJob {
        SendJob {
            progress,
            cancel: Arc::new(AtomicBool::new(false)),
            printer: a_printer().name,
            key: "sdcp:aa".to_owned(),
            sent_bytes: 0,
            total_bytes: 0,
            starting,
            counts_bytes: true,
        }
    }

    #[test]
    fn a_transfer_without_a_packet_yet_has_no_fraction() {
        let (_sender, progress) = reports();
        let job = idle_job(progress, false);
        assert_eq!(job.fraction(), None);
        assert_eq!(job.label(), "Connecting to Saturn");
    }

    #[test]
    fn the_fraction_follows_the_bytes_that_land() {
        let (sender, progress) = reports();
        let mut job = idle_job(progress, false);
        sender
            .send(SendProgress::Uploading {
                sent_bytes: 1024 * 1024,
                total_bytes: 4 * 1024 * 1024,
            })
            .expect("the job holds the receiver");
        assert_eq!(job.poll(), None, "an unfinished job has no outcome");
        assert_eq!(job.fraction(), Some(0.25));
        assert_eq!(job.label(), "Sending to Saturn");
    }

    #[test]
    fn a_protocol_that_counts_nothing_still_says_it_is_sending() {
        let (_sender, progress) = reports();
        let mut job = idle_job(progress, false);
        job.counts_bytes = false;
        assert_eq!(job.fraction(), None);
        assert_eq!(job.label(), "Sending to Saturn");
    }

    #[test]
    fn starting_a_print_says_so_rather_than_counting_bytes() {
        let (_sender, progress) = reports();
        assert_eq!(idle_job(progress, true).label(), "Starting Saturn");
    }

    #[test]
    fn cancelling_shows_in_the_label() {
        let (_sender, progress) = reports();
        let job = idle_job(progress, false);
        job.cancel();
        assert!(job.is_cancelling());
        assert_eq!(job.label(), "Cancelling");
    }

    #[test]
    fn a_worker_that_dies_without_an_outcome_is_a_failure() {
        let (sender, progress) = reports();
        let mut job = idle_job(progress, false);
        assert_eq!(job.poll(), None, "an empty channel means still running");
        drop(sender);
        let Some(SendOutcome::Failed(message)) = job.poll() else {
            panic!("a dead worker must end the job");
        };
        assert!(message.contains("stopped"), "got {message}");
    }

    /// BUG: a transfer whose thread trapped in a browser was shown as running for good.
    #[test]
    fn a_thread_lost_with_its_channel_open_ends_the_transfer_as_a_failure() {
        static LOST: AtomicU32 = AtomicU32::new(0);
        let (_sender, progress) = counting(&LOST);
        let mut job = idle_job(progress, false);
        assert_eq!(job.poll(), None, "still running");
        LOST.fetch_add(1, Ordering::Relaxed);
        assert!(matches!(job.poll(), Some(SendOutcome::Failed(_))));
    }

    #[test]
    fn a_failed_transfer_leaves_the_file_to_whoever_owns_it() {
        let path = std::env::temp_dir().join("encrust-send-kept.goo");
        std::fs::write(&path, b"not a real stack").expect("the temporary directory is writable");
        let (sender, _progress) = reports();
        let request = SendRequest {
            name: a_printer().name,
            key: "sdcp:aa".to_owned(),
            wire: Wire::Sdcp(a_printer()),
            action: Action::Upload { path: path.clone() },
        };
        let outcome = run(&request, &AtomicBool::new(false), &sender, &mut from_disk);
        assert!(matches!(outcome, SendOutcome::Failed(_)), "nothing listens");
        assert!(path.exists(), "another printer may still be sent the file");
        std::fs::remove_file(&path).expect("the test wrote the file");
    }

    #[test]
    fn a_prusa_machine_that_is_not_there_fails_rather_than_hangs() {
        let path = std::env::temp_dir().join("encrust-send-prusa.sl1");
        std::fs::write(&path, b"not a real archive").expect("the temporary directory is writable");
        let (sender, _progress) = reports();
        let request = SendRequest {
            name: "sl1.local".to_owned(),
            key: "prusa:127.0.0.1:1".to_owned(),
            wire: Wire::Prusa(Link::api_key("127.0.0.1:1", "key")),
            action: Action::Upload { path: path.clone() },
        };
        let outcome = run(&request, &AtomicBool::new(false), &sender, &mut from_disk);
        assert!(matches!(outcome, SendOutcome::Failed(_)), "nothing listens");
        std::fs::remove_file(&path).expect("the test wrote the file");
    }
}
