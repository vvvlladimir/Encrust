//! The runs behind the preview: cutting the window being shown, and measuring what the
//! stack cures, each on a thread of its own.

use std::sync::Arc;

use anyhow::{Result, bail};
use core_analysis::Measured;
use core_raster::RasterSettings;

use core_engine::{Cutting, bake};

use crate::i18n::tr;
use crate::job::{
    MeasureJob, MeasureOutcome, PreviewJob, PreviewOutcome, models_of, worker_threads,
};
use crate::scene::Scene;
use crate::status::Status;

use super::picture::as_seen;
use super::*;

impl Preview {
    /// Starts cutting everything visible on the plate. Fails when there is nothing there.
    pub fn build(&mut self, scene: &Scene, cutting: Cutting) -> Result<()> {
        self.start_build(scene, cutting, false)
    }

    /// The same for the quick check: no notice while it runs, nothing said if it fails.
    pub fn build_in_background(&mut self, scene: &Scene, cutting: Cutting) -> Result<()> {
        self.start_build(scene, cutting, true)
    }

    fn start_build(&mut self, scene: &Scene, cutting: Cutting, quiet: bool) -> Result<()> {
        let baked = bake(
            &models_of(scene, scene.active_plate()),
            &cutting.compensation,
        )
        .context(tr!("preview-nothing-visible"))?;
        self.job = Some(Build {
            job: PreviewJob::spawn(baked, cutting),
            fingerprint: stack_fingerprint(scene, cutting),
            quiet,
        });
        Ok(())
    }

    /// Shows a cut started in the background as the user's own, once they wait on it.
    pub fn show_build(&mut self) {
        if let Some(build) = self.job.as_mut() {
            build.quiet = false;
        }
    }

    /// Drains a running build and measurement. Returns whether one is still going, which
    /// is what tells the window to keep repainting.
    pub fn poll(&mut self, status: &mut Status) -> bool {
        let building = self.poll_build(status);
        self.poll_measure(status) || building
    }

    pub(super) fn poll_build(&mut self, status: &mut Status) -> bool {
        let Some(build) = self.job.as_mut() else {
            return false;
        };
        let Some(outcome) = build.job.poll() else {
            return true;
        };

        let (fingerprint, quiet) = (build.fingerprint, build.quiet);
        self.job = None;
        match outcome {
            PreviewOutcome::Built(solid, windows) => {
                self.layer = self.layer.min(windows.layer_count().saturating_sub(1));
                self.source = Some(Stack {
                    solid,
                    windows,
                    fingerprint,
                    cut: None,
                });
                if let Some(height_mm) = self.parked.take() {
                    self.show_height(height_mm);
                }
            }
            PreviewOutcome::Failed(message) if !quiet => *status = Status::Error(message),
            PreviewOutcome::Failed(_) => {}
        }
        false
    }

    /// Starts measuring the stack as `settings` would write it, unless that measurement is
    /// already held or under way.
    pub fn measure(&mut self, settings: &RasterSettings, fold: Fold) {
        self.fold = fold;
        let Some(key) = self.measure_key(settings, fold) else {
            return;
        };
        let known = |held: Option<MeasureKey>| held == Some(key);
        if known(self.failed)
            || known(self.measured.as_ref().map(|(key, _)| *key))
            || known(self.measuring.as_ref().map(|(key, _)| *key))
        {
            return;
        }
        // Only a plate being cut is measured this way. A file's masks are already
        // written, so what they cure is read off them instead; see `read_measured`.
        let Some(stack) = self.source.as_ref() else {
            return;
        };
        // Measured as the picture shows it, so a risk's position lands on the picture.
        let job = MeasureJob::spawn(
            Arc::clone(&stack.solid),
            stack.windows.clone(),
            as_seen(settings),
            (fold.tolerance, fold.start()),
            worker_threads(),
        );
        self.measuring = Some((key, job));
    }

    /// What the stack cures, once it has been measured for the panel as it now is.
    pub fn measured(&self, settings: &RasterSettings, fold: Fold) -> Option<&Measured> {
        let key = self.measure_key(settings, fold)?;
        let (measured_key, measured) = self.measured.as_ref()?;
        (*measured_key == key).then_some(measured)
    }

    pub fn is_measuring(&self) -> bool {
        self.measuring.is_some()
    }

    pub(super) fn measure_key(&self, settings: &RasterSettings, fold: Fold) -> Option<MeasureKey> {
        Some(MeasureKey {
            fingerprint: self.source.as_ref()?.fingerprint,
            settings: *settings,
            fold,
        })
    }

    pub(super) fn poll_measure(&mut self, status: &mut Status) -> bool {
        let Some((key, job)) = self.measuring.as_mut() else {
            return false;
        };
        let Some(outcome) = job.poll() else {
            return true;
        };
        let key = *key;
        self.measuring = None;
        match outcome {
            MeasureOutcome::Measured(measured) => self.measured = Some((key, *measured)),
            MeasureOutcome::Failed(message) => {
                self.failed = Some(key);
                *status = Status::Error(message);
            }
        }
        false
    }

    /// Stops waiting for the build. The thread it left behind finishes into a channel
    /// nobody reads; a slicing run has no point inside it to stop at.
    pub fn cancel(&mut self) {
        self.job = None;
    }

    pub fn is_building(&self) -> bool {
        self.job.is_some()
    }

    /// Whether a cut the user waits on is running, not one for the quick check.
    pub fn is_cutting_in_view(&self) -> bool {
        self.job.as_ref().is_some_and(|build| !build.quiet)
    }

    /// Cuts the window the layer being shown falls in, unless it is the one already cut.
    pub(super) fn cut_window(&mut self) -> Result<()> {
        let layer = self.layer;
        let stack = match self.source.as_mut() {
            Some(stack) => stack,
            None => bail!(tr!("preview-no-plate")),
        };
        let wanted = stack.windows.window_of(layer);
        if stack
            .cut
            .as_ref()
            .is_some_and(|(cached, _)| *cached == wanted)
        {
            return Ok(());
        }

        let sliced = stack
            .windows
            .cut(stack.solid.as_ref(), wanted.clone())
            .context(tr!("preview-cannot-cut"))?;
        stack.cut = Some((wanted, sliced));
        Ok(())
    }
}
