//! Quitting from the Dock, the application menu or the system asks about unsaved work as closing
//! the window does. winit's delegate has no answer to AppKit's question, which then ends the app.

use std::cell::Cell;

use objc2::runtime::{AnyObject, ClassBuilder, Sel};
use objc2::{MainThreadMarker, sel};
use objc2_app_kit::{NSApplication, NSApplicationTerminateReply};

use crate::panels::Window;

thread_local! {
    static ASKED: Cell<bool> = const { Cell::new(false) };
}

/// Has AppKit ask the window before it quits. Called once on the main thread, when winit's
/// delegate stands and the window can be woken.
pub fn listen() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    if let Some(delegate) = NSApplication::sharedApplication(mtm).delegate() {
        ask_first((*delegate).as_ref());
    }
}

/// Gives `delegate` the answer it lacks, by a subclass: winit takes no delegate but its own.
fn ask_first(delegate: &AnyObject) {
    let Some(mut asking) = ClassBuilder::new(c"EncrustAsksBeforeQuitting", delegate.class()) else {
        return;
    };
    // SAFETY: the method has the signature AppKit declares for the selector, and the subclass
    // adds no variable to the class the object is of.
    unsafe {
        asking.add_method(
            sel!(applicationShouldTerminate:),
            should_terminate as extern "C-unwind" fn(_, _, _) -> _,
        );
        AnyObject::set_class(delegate, asking.register());
    }
}

/// Only a frame knows of unsaved work, so the answer waits for the next one.
extern "C-unwind" fn should_terminate(
    _delegate: &AnyObject,
    _selector: Sel,
    _app: &AnyObject,
) -> NSApplicationTerminateReply {
    let Some(ctx) = crate::system_open::context() else {
        return NSApplicationTerminateReply::TerminateNow;
    };
    ASKED.set(true);
    ctx.request_repaint();
    NSApplicationTerminateReply::TerminateLater
}

/// Answers a quit asked for since the last frame: work not saved calls it off and brings the
/// window forward with the question.
pub fn answer(ctx: &egui::Context, window: &mut Window) {
    if !ASKED.take() {
        return;
    }
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    let app = NSApplication::sharedApplication(mtm);
    let held = holds_a_quit(ctx, window);
    if held {
        // egui's own Focus does nothing for a window still hidden or minimised.
        app.unhide(None);
        #[expect(deprecated, reason = "activate, which replaces it, is of macOS 14")]
        app.activateIgnoringOtherApps(true);
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    }
    app.replyToApplicationShouldTerminate(!held);
}

/// Whether unsaved work calls a quit off. A hidden window takes in no write that ended, so one
/// is taken in here first; not under a file dialog, whose answer is for the plate as it stands.
fn holds_a_quit(ctx: &egui::Context, window: &mut Window) -> bool {
    if !crate::dialogs::is_open() {
        crate::project::writing::poll(ctx, window);
    }
    crate::project::hold_open(window)
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use core_geometry::Vec3;
    use objc2::msg_send;
    use objc2_foundation::NSObject;

    use super::*;
    use crate::panels::fixtures::Parts;
    use crate::scene::fixtures::scene_of_boxes;
    use crate::state::Doc;
    use crate::workspace::Tool;

    #[test]
    fn a_delegate_without_an_answer_has_the_quit_wait_for_a_frame() {
        let delegate = NSObject::new();
        let delegate: &AnyObject = &delegate;
        let quit = || -> NSApplicationTerminateReply {
            // SAFETY: the method was just added, and does not read the app it is given.
            unsafe { msg_send![delegate, applicationShouldTerminate: delegate] }
        };
        ask_first(delegate);
        assert_eq!(
            quit(),
            NSApplicationTerminateReply::TerminateNow,
            "nothing to lose before the window stands"
        );

        crate::system_open::wake(&egui::Context::default());
        assert_eq!(quit(), NSApplicationTerminateReply::TerminateLater);
        assert!(ASKED.take(), "the next frame answers");
    }

    /// BUG: a project saved just before its window was covered called off a log-out hours later.
    #[test]
    fn a_project_written_under_a_hidden_window_does_not_hold_a_quit() {
        let path =
            std::env::temp_dir().join(format!("encrust-quit-{}.encrust", std::process::id()));
        let _ = std::fs::remove_file(&path);
        let mut parts = Parts::of(Doc::default(), Tool::Supports);
        let mut window = parts.window();
        window.doc.scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::ONE)]);
        window.doc.project.path = Some(path.clone());
        crate::project::save_open(&mut window);
        // Nothing but the quit itself looks at the write, as under a hidden window.
        let let_go = (0..1000).any(|_| {
            std::thread::sleep(Duration::from_millis(10));
            !holds_a_quit(&egui::Context::default(), &mut window)
        });
        let _ = std::fs::remove_file(path);
        assert!(let_go, "a one-box project is on disk well within 10 s");
    }
}
