use core_joint::{JointError, Joints};

use crate::job::{Worker, pooled};

/// A joint's fit gauge being built: ten booleans, too many for a frame.
pub type GaugeJob = Worker<GaugeOutcome>;

/// The gauge as an STL's bytes, or why there is none.
#[derive(Debug)]
pub enum GaugeOutcome {
    Built(Vec<u8>),
    Refused(JointError),
    Failed(String),
}

/// Starts building the fit gauge of `joints`. Dropping the job gives it up.
pub fn spawn_gauge(joints: Joints) -> GaugeJob {
    Worker::spawn(
        move |_, _| {
            let build = || match core_samples::joint_gauge(&joints) {
                Ok(mesh) => GaugeOutcome::Built(core_samples::stl(&mesh)),
                Err(why) => GaugeOutcome::Refused(why),
            };
            pooled(build, GaugeOutcome::Failed)
        },
        || GaugeOutcome::Failed(crate::i18n::tr!("job-thread-stopped-gauge")),
    )
}
