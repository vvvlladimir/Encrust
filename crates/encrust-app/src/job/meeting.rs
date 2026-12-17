use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use core_geometry::{Bvh, Mesh, Transform};
use core_plate::{Body, BodyKind, Known, Meeting, crossings_until};

use crate::job::{Worker, pooled_aside};

/// One body the run is handed, held so the thread outlives the frame that asked.
pub struct MeetingBody {
    /// Which model of the run it is, or stands under.
    pub owner: usize,
    pub kind: BodyKind,
    pub mesh: Arc<Mesh>,
    pub bvh: Option<Arc<Bvh>>,
    pub transform: Transform,
}

/// The models that meet, by their `owner`, and where, found on a thread of their own
/// (ADR 0392), with what the next search may take as known (ADR 0502).
pub type MeetingJob = Worker<(Vec<Meeting>, Known)>;

/// Starts the search on the threads set aside, asking only the pairs `known` does not hold,
/// given up once the job is dropped. A thread that fails finds nothing: the warning is only
/// a warning.
pub fn spawn_meeting(bodies: Arc<[MeetingBody]>, known: Arc<Known>) -> MeetingJob {
    Worker::spawn(
        move |stop, _| pooled_aside(|| met(&bodies, &known, stop), |_| nothing()),
        nothing,
    )
}

fn nothing() -> (Vec<Meeting>, Known) {
    (Vec::new(), Known::default())
}

/// Names `body`'s mesh standing where it stands. The window keeps the meshes of the last
/// search, so no other mesh is given the address one of them is known by.
fn key_of(body: &MeetingBody) -> u64 {
    let mut hasher = DefaultHasher::new();
    Arc::as_ptr(&body.mesh).hash(&mut hasher);
    let placed = body.transform.to_matrix().to_cols_array();
    placed.map(f32::to_bits).hash(&mut hasher);
    hasher.finish()
}

fn met(bodies: &[MeetingBody], known: &Known, stop: &AtomicBool) -> (Vec<Meeting>, Known) {
    let bodies: Vec<Body<'_>> = bodies
        .iter()
        .map(|body| Body {
            owner: body.owner,
            kind: body.kind,
            mesh: &body.mesh,
            bvh: body.bvh.as_deref(),
            transform: body.transform,
            key: Some(key_of(body)),
        })
        .collect();
    crossings_until(&bodies, known, &|| stop.load(Relaxed)).unwrap_or_else(|_| nothing())
}
