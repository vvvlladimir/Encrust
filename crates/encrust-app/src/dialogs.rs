//! The system's file dialogs. On macOS one runs between two of the window's events: resized inside
//! an event it aborts the process (<https://github.com/rust-windowing/winit/issues/3992>). On Linux
//! one runs on a thread: a window that answers no ping for some seconds is offered to be killed.

use std::cell::RefCell;
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use crate::panels::Window;

#[cfg(target_os = "macos")]
mod between_events;
#[cfg(all(test, target_os = "macos"))]
pub use between_events::run_waiting;

type Then = Box<dyn FnOnce(&mut Window<'_>, PathBuf)>;

/// The dialog on screen, and what is to be done with the path named in it.
struct Asked {
    answer: Receiver<Option<PathBuf>>,
    then: Then,
}

/// Wakes the window when dropped, so a dialog that failed is noticed as one answered is.
#[cfg(unix)]
struct Waking(Option<egui::Context>);

#[cfg(unix)]
impl Drop for Waking {
    fn drop(&mut self) {
        if let Some(context) = &self.0 {
            context.request_repaint();
        }
    }
}

thread_local! {
    static ASKED: RefCell<Option<Asked>> = const { RefCell::new(None) };
}

/// Whether a dialog still waits for its answer to be acted on.
pub fn is_open() -> bool {
    ASKED.with_borrow(Option::is_some)
}

/// Shows the dialog `ask` runs, unless one is open, and has the path named in it handed to `then`
/// by [`take`]: on Windows at the end of this frame, elsewhere of a later one.
pub fn show(
    ask: impl FnOnce() -> Option<PathBuf> + Send + 'static,
    then: impl FnOnce(&mut Window<'_>, PathBuf) + 'static,
) {
    if is_open() {
        return;
    }
    let (answered, answer) = channel();
    let then = Box::new(then);
    ASKED.set(Some(Asked { answer, then }));
    #[cfg(unix)]
    let waking = Waking(crate::handed::context());
    let run = move || {
        // Dropped after `answered`, so the window wakes to an answer or to its absence.
        #[cfg(unix)]
        let _waking = waking;
        let answered = answered;
        // Nobody listens once the window is gone.
        let _ = answered.send(ask());
    };
    #[cfg(target_os = "macos")]
    between_events::run(run);
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        // A thread that does not start drops `answered`, which `take` reads as backed out of.
        let _ = std::thread::Builder::new()
            .name("file-dialog".to_owned())
            .spawn(run);
    }
    #[cfg(not(unix))]
    run();
}

/// Drops what is typed and clicked in the window under a dialog, whose answer is for the plate it
/// was opened over. What lets go of a key or a button stays, or it would be held for ever.
pub fn hold_back(events: &mut Vec<egui::Event>) {
    use egui::{Event, TouchPhase};

    if !is_open() {
        return;
    }
    events.retain(|event| {
        matches!(
            event,
            Event::Key { pressed: false, .. }
                | Event::PointerButton { pressed: false, .. }
                | Event::PointerGone
                | Event::WindowFocused(_)
                | Event::Touch {
                    phase: TouchPhase::End | TouchPhase::Cancel,
                    ..
                }
        )
    });
}

/// Acts on the answer once it is given; a dialog backed out of does nothing.
pub fn take(window: &mut Window, ctx: &egui::Context) {
    let answered = ASKED.with_borrow_mut(|asked| {
        let path = match asked.as_ref()?.answer.try_recv() {
            Ok(path) => path,
            Err(TryRecvError::Empty) => return None,
            Err(TryRecvError::Disconnected) => None,
        };
        Some((asked.take()?.then, path))
    });
    let Some((then, path)) = answered else {
        return;
    };
    ctx.request_repaint();
    if let Some(path) = path {
        then(window, path);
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
    #[cfg(unix)]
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

    /// BUG: asked for from another thread, a save panel expanded by its arrow could not be resized.
    #[test]
    #[cfg(target_os = "macos")]
    fn a_dialog_runs_on_the_thread_that_asks() {
        let (asked, thread) = mpsc::channel();
        let (answered, answer) = mpsc::channel();
        show(
            move || {
                let _ = asked.send(std::thread::current().id());
                Some(PathBuf::from("bust.stl"))
            },
            move |_, path| answered.send(path).expect("the test still waits"),
        );
        assert_eq!(first_answer(&answer), Some(PathBuf::from("bust.stl")));
        assert_eq!(thread.try_recv(), Ok(std::thread::current().id()));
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

    /// BUG: on Linux a dialog held the window's thread, and the desktop offered to kill Encrust.
    #[test]
    #[cfg(all(unix, not(target_os = "macos")))]
    fn a_dialog_runs_off_the_thread_that_asks() {
        let (asked, thread) = mpsc::channel();
        show(
            move || {
                let _ = asked.send(std::thread::current().id());
                None
            },
            |_, _| {},
        );
        let ran_on = thread.recv_timeout(Duration::from_secs(5));
        assert_ne!(
            ran_on.expect("the dialog runs"),
            std::thread::current().id()
        );
    }

    #[test]
    fn a_dialog_that_ends_without_an_answer_is_backed_out_of() {
        let (answered, answer) = channel();
        let then = Box::new(|_: &mut Window<'_>, _| panic!("no path was named"));
        ASKED.set(Some(Asked { answer, then }));
        drop(answered);
        let mut parts = Parts::of(Doc::default(), Tool::Supports);
        take(&mut parts.window(), &egui::Context::default());
        assert!(!is_open(), "the window is let go of");
    }

    #[test]
    fn only_releases_reach_the_window_under_a_dialog() {
        let button = |pressed| egui::Event::PointerButton {
            pos: egui::Pos2::ZERO,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let typed = || vec![button(false), button(true), egui::Event::Text("a".into())];
        let mut events = typed();
        hold_back(&mut events);
        assert_eq!(events, typed(), "nothing is held back with no dialog open");

        show(|| None, |_, _| {});
        hold_back(&mut events);
        assert_eq!(events, [button(false)]);
    }

    #[test]
    fn a_second_dialog_is_not_shown_over_the_first() {
        let (first, answer) = mpsc::channel();
        let (second, refused) = mpsc::channel::<PathBuf>();
        show(
            || Some(PathBuf::from("first.stl")),
            move |_, path| first.send(path).expect("the test still waits"),
        );
        show(
            || Some(PathBuf::from("second.stl")),
            move |_, path| second.send(path).expect("the test still waits"),
        );
        assert_eq!(first_answer(&answer), Some(PathBuf::from("first.stl")));
        assert_eq!(first_answer(&refused), None);
    }

    /// Takes answers as the frames of a window do, until one comes or none can any more.
    fn first_answer(answer: &mpsc::Receiver<PathBuf>) -> Option<PathBuf> {
        let mut parts = Parts::of(Doc::default(), Tool::Supports);
        loop {
            #[cfg(target_os = "macos")]
            run_waiting();
            take(&mut parts.window(), &egui::Context::default());
            match answer.recv_timeout(Duration::from_millis(10)) {
                Ok(path) => return Some(path),
                Err(mpsc::RecvTimeoutError::Disconnected) => return None,
                Err(mpsc::RecvTimeoutError::Timeout) => {}
            }
        }
    }
}
