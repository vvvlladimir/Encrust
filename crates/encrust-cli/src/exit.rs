//! How a run ends: the exit codes `docs/cli.md` promises, and the Ctrl-C or SIGTERM that stops one.

use std::any::Any;
use std::fmt;
use std::io;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use anyhow::Result;

/// How a run that did not fail ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit {
    Success,
    /// `--strict`, and a model with defects or one that does not fit.
    Unclean,
    /// A batch in which at least one model failed.
    PartlyFailed,
}

impl Exit {
    pub fn code(self) -> u8 {
        match self {
            Self::Success => 0,
            Self::Unclean => 3,
            Self::PartlyFailed => 4,
        }
    }
}

/// What a shell reports of a process Ctrl-C killed.
const CANCELLED: u8 = 130;

/// The exit code a run's result maps to: an error is 1, and a run the user stopped 130.
pub fn exit_code(result: &Result<Exit>) -> u8 {
    match result {
        Ok(exit) => exit.code(),
        Err(error) if is_cancelled(error) => CANCELLED,
        Err(_) => 1,
    }
}

pub fn is_cancelled(error: &anyhow::Error) -> bool {
    error.chain().any(|cause| cause.is::<Cancelled>())
}

/// The error a run returns once the user stopped it.
#[derive(Debug)]
pub struct Cancelled;

impl fmt::Display for Cancelled {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("cancelled")
    }
}

impl std::error::Error for Cancelled {}

/// What a shell reports of a program killed for writing to a closed pipe.
const PIPE_CLOSED: u8 = 141;

/// `work`'s code, or code 141 without a word once what reads its output has gone away,
/// as `| head` does. `println!` panics there, and unwinding removes what was half written.
pub fn until_the_pipe_closes(work: impl FnOnce() -> u8) -> u8 {
    let told = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        if !is_closed_pipe(info.payload()) {
            told(info);
        }
    }));
    panic::catch_unwind(AssertUnwindSafe(work)).unwrap_or_else(|payload| {
        if is_closed_pipe(payload.as_ref()) {
            PIPE_CLOSED
        } else {
            panic::resume_unwind(payload)
        }
    })
}

/// Whether a panic is `println!`'s or `eprintln!`'s over a pipe nobody reads, told by the number
/// the system gave the error: its words are the system's own.
fn is_closed_pipe(payload: &(dyn Any + Send)) -> bool {
    (payload.downcast_ref::<String>())
        .and_then(|said| said.strip_prefix("failed printing to std"))
        .and_then(|said| said.rsplit_once("(os error ")?.1.strip_suffix(')'))
        .and_then(|number| number.parse().ok())
        .is_some_and(|number| {
            io::Error::from_raw_os_error(number).kind() == io::ErrorKind::BrokenPipe
        })
}

/// Whether the user has asked the run to stop, shared between the Ctrl-C handler and the
/// run it interrupts.
#[derive(Debug, Clone, Default)]
pub struct Stop(Arc<AtomicBool>);

impl Stop {
    /// Asks the run to stop, and says whether it had been asked already.
    pub fn request(&self) -> bool {
        self.0.swap(true, Ordering::Relaxed)
    }

    /// Takes SIGTERM as Ctrl-C is taken: the first asks the run to stop, a second exits at once.
    #[cfg(unix)]
    pub fn request_on_terminate(&self) -> io::Result<()> {
        use signal_hook::{consts::SIGTERM, flag};
        // In this order: the other way round the first signal would find itself asked already.
        flag::register_conditional_shutdown(SIGTERM, CANCELLED.into(), Arc::clone(&self.0))?;
        flag::register(SIGTERM, Arc::clone(&self.0))?;
        Ok(())
    }

    pub fn requested(&self) -> bool {
        self.0.load(Ordering::Relaxed)
    }

    /// Fails with [`Cancelled`] once a stop has been asked for.
    pub fn check(&self) -> Result<()> {
        if self.requested() {
            return Err(Cancelled.into());
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use anyhow::Context;

    use super::*;

    #[test]
    fn a_cancelled_run_exits_130_however_deep_the_context_wraps_it() {
        let stop = Stop::default();
        stop.request();
        let wrapped = stop
            .check()
            .context("writing the stack")
            .context("model.stl");
        assert_eq!(exit_code(&wrapped.map(|()| Exit::Success)), 130);
    }

    #[test]
    fn any_other_error_exits_1() {
        assert_eq!(exit_code(&Err(anyhow::anyhow!("no such file"))), 1);
    }

    #[test]
    fn a_second_request_is_told_the_first_came_before_it() {
        let stop = Stop::default();
        assert!(!stop.request());
        assert!(stop.request(), "the handler hard-exits on this one");
    }
    #[test]
    fn only_a_pipe_nobody_reads_is_told_from_a_panic() {
        let said = |text: &str| is_closed_pipe(&text.to_owned());
        let closed = io::Error::from_raw_os_error(if cfg!(windows) { 232 } else { 32 });
        assert!(said(&format!("failed printing to stdout: {closed}")));
        let full = io::Error::from_raw_os_error(5);
        assert!(!said(&format!("failed printing to stdout: {full}")));
        assert!(!said(&format!("a layer was lost: {closed}")));
    }
}
