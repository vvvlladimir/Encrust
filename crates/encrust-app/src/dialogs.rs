//! The system's file dialogs. On macOS one runs between two of the window's events: resized inside
//! an event it aborts the process (<https://github.com/rust-windowing/winit/issues/3992>).

use std::cell::Cell;
use std::path::PathBuf;
use std::sync::{Mutex, MutexGuard, PoisonError};

use crate::panels::Window;

type Then = Box<dyn FnOnce(&mut Window<'_>, PathBuf) + Send>;

/// The answers not acted on yet, `None` from a dialog backed out of.
static ANSWERS: Mutex<Vec<(Option<PathBuf>, Then)>> = Mutex::new(Vec::new());

thread_local! {
    static OPEN: Cell<usize> = const { Cell::new(0) };
}

/// Whether a dialog shown by this thread still waits for its answer to be acted on.
pub fn is_open() -> bool {
    OPEN.get() > 0
}

fn answers() -> MutexGuard<'static, Vec<(Option<PathBuf>, Then)>> {
    ANSWERS.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Shows the dialog `ask` runs, and has the path named in it handed to `then` by [`take`]: at the
/// end of this frame, on macOS of a later one. A dialog backed out of hands over nothing.
pub fn show(
    ask: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    then: impl FnOnce(&mut Window<'_>, PathBuf) + Send + 'static,
) {
    OPEN.set(OPEN.get() + 1);
    #[cfg(target_os = "macos")]
    let window = crate::system_open::window();
    let answer = move || {
        let path = ask();
        answers().push((path, Box::new(then)));
        #[cfg(target_os = "macos")]
        if let Some(window) = window {
            window.request_repaint();
        }
    };
    // Asked from a thread, `rfd` runs the dialog on the main one as soon as this frame is over.
    #[cfg(target_os = "macos")]
    std::thread::spawn(answer);
    #[cfg(not(target_os = "macos"))]
    answer();
}

/// Acts on the answers given since it was last called.
pub fn take(window: &mut Window, ctx: &egui::Context) {
    let answers = std::mem::take(&mut *answers());
    OPEN.set(OPEN.get().saturating_sub(answers.len()));
    if !answers.is_empty() {
        ctx.request_repaint();
    }
    for (path, then) in answers {
        if let Some(path) = path {
            then(window, path);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::mpsc;
    use std::time::Duration;

    use super::*;
    use crate::panels::fixtures::Parts;
    use crate::state::Doc;
    use crate::workspace::Tool;

    /// The dialog waits for the frame to end, so a frame that waited for the dialog would time out.
    #[test]
    #[cfg(target_os = "macos")]
    fn a_dialog_does_not_hold_the_frame_that_asks() {
        let (frame_over, frame) = mpsc::channel();
        let (answered, answer) = mpsc::channel();
        show(
            move || frame.recv_timeout(Duration::from_secs(5)).ok(),
            move |_, path| answered.send(path).expect("the test still waits"),
        );
        frame_over
            .send(PathBuf::from("bust.stl"))
            .expect("the dialog is still open");
        assert_eq!(first_answer(&answer), Some(PathBuf::from("bust.stl")));
    }

    #[test]
    fn a_dialog_backed_out_of_does_nothing() {
        let (answered, answer) = mpsc::channel::<PathBuf>();
        show(
            || None,
            move |_, path| answered.send(path).expect("the test still waits"),
        );
        assert!(is_open(), "until the window has heard of it");
        assert_eq!(first_answer(&answer), None);
    }

    /// Takes answers as the frames of a window do, until one comes or none can any more.
    fn first_answer(answer: &mpsc::Receiver<PathBuf>) -> Option<PathBuf> {
        let mut parts = Parts::of(Doc::default(), Tool::Supports);
        loop {
            take(&mut parts.window(), &egui::Context::default());
            match answer.recv_timeout(Duration::from_millis(10)) {
                Ok(path) => return Some(path),
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}
