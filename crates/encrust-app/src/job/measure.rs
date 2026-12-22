use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::TryRecvError;

use anyhow::{Result, anyhow};
use core_analysis::Measured;
use core_pipeline::Tolerance;
use core_raster::RasterSettings;
use core_slicer::{Solid, Windows};

use crate::i18n::tr;
use crate::job::free_bytes;
use crate::job::pipeline::{measure_stack, thread_pool};
use crate::job::reports::{Reports, reports};

/// How a measuring pass ended.
#[derive(Debug, Clone, PartialEq)]
pub enum MeasureOutcome {
    Measured(Box<Measured>),
    /// The whole error chain flattened into one line, as the window has no terminal.
    Failed(String),
}

/// The stack Preview shows, rasterised and measured on its own thread without a file.
/// Dropping the handle stops it at the next window.
pub struct MeasureJob {
    result: Reports<MeasureOutcome>,
    cancel: Arc<AtomicBool>,
}

impl MeasureJob {
    /// Starts folding `windows` of `solid` into `fold` on `threads` threads of its own.
    pub fn spawn(
        solid: Arc<Solid>,
        windows: Windows,
        settings: RasterSettings,
        (tolerance, fold): (Tolerance, Measured),
        threads: usize,
    ) -> Self {
        let (sender, result) = reports();
        let cancel = Arc::new(AtomicBool::new(false));
        let worker_cancel = Arc::clone(&cancel);

        crate::job::spawn(move || {
            let measured = thread_pool(threads).and_then(|pool| {
                pool.install(|| {
                    let held = room_for(&solid, &windows, &settings, free_bytes())?;
                    measure_stack(
                        &solid,
                        &windows,
                        &settings,
                        &tolerance,
                        fold,
                        held,
                        &worker_cancel,
                    )
                })
            });
            let outcome = match measured {
                Ok(Some(measured)) => MeasureOutcome::Measured(Box::new(measured)),
                Ok(None) => return,
                Err(error) => MeasureOutcome::Failed(
                    error
                        .chain()
                        .map(ToString::to_string)
                        .collect::<Vec<_>>()
                        .join(": "),
                ),
            };
            let _ = sender.send(outcome);
        });

        Self { result, cancel }
    }

    /// The outcome on the frame the pass ends, and `None` while it is still running.
    pub fn poll(&mut self) -> Option<MeasureOutcome> {
        match self.result.try_recv() {
            Ok(outcome) => Some(outcome),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => {
                Some(MeasureOutcome::Failed(tr!("job-thread-stopped-measuring")))
            }
        }
    }
}

/// The most layers of the stack `free_bytes` holds at once, all where nothing limits it.
fn room_for(
    solid: &Solid,
    windows: &Windows,
    settings: &RasterSettings,
    free_bytes: Option<u64>,
) -> Result<usize> {
    let Some(free_bytes) = free_bytes else {
        return Ok(usize::MAX);
    };
    core_engine::layers_within(solid, windows, settings, free_bytes).map_err(|short| {
        let needs = short.needs_bytes.div_ceil(1 << 20);
        let free = short.free_bytes >> 20;
        anyhow!(tr!("job-measure-short", needs = needs, free = free))
    })
}

impl Drop for MeasureJob {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_geometry::{Mesh, Vec3};
    use core_raster::{Grey, PixelPitch, Shading};
    use core_slicer::{ONE_SAMPLE, SliceSettings, WINDOW_LAYERS};

    /// A 2 mm cube standing on the plate.
    fn cube() -> Mesh {
        core_geometry::cuboid(Vec3::new(1.0, 1.0, 0.0), Vec3::new(3.0, 3.0, 2.0))
    }

    fn panel() -> RasterSettings {
        RasterSettings {
            width_px: 200,
            height_px: 200,
            pitch: PixelPitch { x: 0.02, y: 0.02 },
            mirror_x: false,
            mirror_y: false,
            shading: Shading::Coverage,
            grey: Grey::default(),
            blur_px: 0,
        }
    }

    #[test]
    fn a_cube_measures_as_its_own_volume() {
        let mesh = cube();
        let settings = SliceSettings {
            layer_height: 0.1,
            samples: ONE_SAMPLE,
        };
        let windows = Windows::new(&mesh, settings, WINDOW_LAYERS).expect("a cube slices");
        let mut job = MeasureJob::spawn(
            Arc::new(mesh.into()),
            windows,
            panel(),
            (Tolerance::default(), Measured::new(0)),
            2,
        );
        let outcome = loop {
            if let Some(outcome) = job.poll() {
                break outcome;
            }
            std::thread::yield_now();
        };
        let MeasureOutcome::Measured(measured) = outcome else {
            panic!("a cube on the panel measures: {outcome:?}");
        };
        // 2 x 2 x 2 mm, on pixel edges, so the masks cure it exactly.
        assert!(
            (measured.volume_mm3() - 8.0).abs() < 0.01,
            "{}",
            measured.volume_mm3()
        );
        assert_eq!(measured.layer_count(), 20);
    }

    #[test]
    fn a_stack_the_memory_left_would_not_hold_is_not_measured() {
        let mesh = cube();
        let settings = SliceSettings {
            layer_height: 0.1,
            samples: ONE_SAMPLE,
        };
        let windows = Windows::new(&mesh, settings, WINDOW_LAYERS).expect("a cube slices");
        let room = |free| room_for(&mesh.clone().into(), &windows, &panel(), free);
        assert_eq!(room(None).expect("nothing limits it"), usize::MAX);
        assert!(room(Some(1 << 30)).expect("a cube fits a gigabyte") > 1);
        assert!(room(Some(1_000)).is_err(), "nothing fits a kilobyte");
    }
}
