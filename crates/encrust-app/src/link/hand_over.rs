//! Handing the files a second copy of the app was started with to the window already open
//! (`docs/design/window-link.md`). macOS does this itself.

use std::fs::File;
use std::io::{BufRead, BufReader, Write};
use std::net::{Ipv4Addr, SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use agent_link::{Header, OPEN_SCHEMA, OpenFiles, ShowReply, Signed, WindowFile};

use super::listen::default_file;

/// How long the window may take to answer; its listener does without a frame.
const ANSWER_WAIT: Duration = Duration::from_secs(2);
/// How long a copy started beside others waits for the first of them to open its window.
const TURN_WAIT: Duration = Duration::from_secs(30);
const TURN_POLL: Duration = Duration::from_millis(100);

/// The right to open the window, held until it listens, so of several copies started at once
/// one opens it and the rest hand their files over.
#[derive(Debug)]
pub struct Turn(#[expect(dead_code, reason = "its lock ends with it")] Option<File>);

/// What became of the files.
#[derive(Debug)]
pub enum Handing {
    /// An open window took them.
    Taken,
    /// None did: this copy opens its own.
    Open(Turn),
}

/// Hands `files` to the open window, waiting for one that another copy is just opening.
pub fn hand_over(files: &[PathBuf]) -> Handing {
    match default_file() {
        Some(file) => hand_to(&file, files, TURN_WAIT),
        None => Handing::Open(Turn(None)),
    }
}

/// [`hand_over`] to the window that `file` names.
pub(super) fn hand_to(file: &Path, files: &[PathBuf], patience: Duration) -> Handing {
    let started = Instant::now();
    loop {
        if sent(file, files).is_some() {
            return Handing::Taken;
        }
        let Some(lock) = lock_beside(file) else {
            return Handing::Open(Turn(None));
        };
        if lock.try_lock().is_ok() {
            // The copy that held it may have opened its window since the files were refused.
            return match sent(file, files) {
                Some(()) => Handing::Taken,
                None => Handing::Open(Turn(Some(lock))),
            };
        }
        if started.elapsed() >= patience {
            return Handing::Open(Turn(None));
        }
        std::thread::sleep(TURN_POLL);
    }
}

fn lock_beside(file: &Path) -> Option<File> {
    std::fs::create_dir_all(file.parent()?).ok()?;
    File::create(file.with_file_name("opening.lock")).ok()
}

/// `Some` once the window `file` names has said it takes them.
fn sent(file: &Path, files: &[PathBuf]) -> Option<()> {
    let window: WindowFile = serde_json::from_slice(&std::fs::read(file).ok()?).ok()?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, window.port));
    let mut stream = TcpStream::connect_timeout(&address, ANSWER_WAIT).ok()?;
    stream.set_read_timeout(Some(ANSWER_WAIT)).ok()?;
    let body = OpenFiles {
        files: files
            .iter()
            .filter_map(|f| std::path::absolute(f).ok())
            .collect(),
    };
    let header = Header {
        schema: OPEN_SCHEMA,
        token: window.token,
    };
    let mut line = serde_json::to_vec(&Signed {
        header,
        body: &body,
    })
    .ok()?;
    line.push(b'\n');
    let_to_the_front(window.pid);
    stream.write_all(&line).ok()?;
    let mut answer = String::new();
    BufReader::new(stream).read_line(&mut answer).ok()?;
    let reply: ShowReply = serde_json::from_str(&answer).ok()?;
    reply.shown.then_some(())
}

/// Windows lets a window come to the front only on the word of the program just started.
fn let_to_the_front(pid: u32) {
    #[cfg(windows)]
    {
        // SAFETY: takes a process id and touches no memory of ours.
        let allowed =
            unsafe { windows::Win32::UI::WindowsAndMessaging::AllowSetForegroundWindow(pid) };
        if let Err(error) = allowed {
            tracing::debug!(%error, "the open window may stay behind");
        }
    }
    #[cfg(not(windows))]
    let _ = pid;
}
