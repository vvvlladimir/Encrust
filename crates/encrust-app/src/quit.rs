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
    let held = crate::project::hold_open(window);
    if held {
        // egui's own Focus does nothing for a window still hidden or minimised.
        app.unhide(None);
        #[expect(deprecated, reason = "activate, which replaces it, is of macOS 14")]
        app.activateIgnoringOtherApps(true);
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    }
    app.replyToApplicationShouldTerminate(!held);
}

#[cfg(test)]
mod tests {
    use objc2::msg_send;
    use objc2_foundation::NSObject;

    use super::*;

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
}
