//! Work the run loop itself starts. From another thread `rfd` makes a dialog a block of the main
//! queue, which stands still under it, and a save panel expanded there cannot be resized.

use std::cell::Cell;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send, sel};
use objc2_foundation::NSObject;

define_class!(
    #[unsafe(super(NSObject))]
    #[name = "EncrustBetweenEvents"]
    #[ivars = Cell<Option<Box<dyn FnOnce()>>>]
    struct Runner;

    impl Runner {
        #[unsafe(method(runWork))]
        fn run_work(&self) {
            if let Some(work) = self.ivars().take() {
                work();
            }
        }
    }
);

/// Has the run loop of this thread run `work` once what it is handling is over.
pub fn run(work: impl FnOnce() + 'static) {
    let runner = Runner::alloc().set_ivars(Cell::new(Some(Box::new(work))));
    // SAFETY: `init` is NSObject's own; the run loop keeps the runner until it has sent it
    // `runWork`, which takes no argument.
    unsafe {
        let runner: Retained<Runner> = msg_send![super(runner), init];
        let () = msg_send![
            &runner,
            performSelector: sel!(runWork),
            withObject: None::<&AnyObject>,
            afterDelay: 0.0_f64
        ];
    }
}

/// Runs the work waiting on the run loop of this thread, which a test does not run by itself.
#[cfg(test)]
pub fn run_waiting() {
    use objc2::class;

    // SAFETY: both classes are Foundation's, and the mode is the default one's name.
    unsafe {
        let run_loop: Retained<AnyObject> = msg_send![class!(NSRunLoop), currentRunLoop];
        let until: Retained<AnyObject> =
            msg_send![class!(NSDate), dateWithTimeIntervalSinceNow: 0.01_f64];
        let _: bool = msg_send![
            &run_loop,
            runMode: objc2_foundation::ns_string!("kCFRunLoopDefaultMode"),
            beforeDate: &*until
        ];
    }
}
