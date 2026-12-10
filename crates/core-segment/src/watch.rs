//! How far reading and painting a model has got, and giving it up.

use std::ops::ControlFlow;

use crate::error::SegmentError;

/// Told the share done, 0 to 1, from any thread; breaks to give the work up.
pub type Watch<'a> = &'a (dyn Fn(f32) -> ControlFlow<()> + Sync);

/// Watched by nobody and never given up.
pub const UNWATCHED: Watch<'static> = &|_| ControlFlow::Continue(());

/// Tells `watch` that `share` is done; [`SegmentError::GivenUp`] where it breaks.
pub(crate) fn reached(watch: Watch<'_>, share: f32) -> Result<(), SegmentError> {
    match watch(share) {
        ControlFlow::Continue(()) => Ok(()),
        ControlFlow::Break(()) => Err(SegmentError::GivenUp),
    }
}
