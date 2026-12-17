//! Lighter levels cut into pieces on a worker: the frame that first asks for one draws
//! the mesh it lightens in its place, already on the card, instead of stalling on it.

use std::sync::Mutex;

use super::buffers::{Baked, Cutting, ToCut, bake, pieces_of, upload_baked};
use super::*;

/// The levels a worker is cutting, by the address of their mesh.
#[derive(Default)]
pub(super) struct Baking {
    pending: HashMap<usize, Pending>,
}

struct Pending {
    /// Held so the address the level is keyed by cannot go to another mesh meanwhile.
    _mesh: Arc<Mesh>,
    splits: Vec<usize>,
    /// Where the worker lays the pieces; the worker's own handle on it goes with it.
    done: Arc<Mutex<Option<Vec<Baked>>>>,
    asked_at: web_time::Instant,
}

impl Baking {
    /// The pieces of `mesh` broken at `splits` once a worker has cut them; until then
    /// `None`, the first call setting a worker at it.
    pub(super) fn ready(
        &mut self,
        mesh: &Arc<Mesh>,
        splits: &[usize],
        cutting: Cutting,
    ) -> Option<Vec<Baked>> {
        let key = Arc::as_ptr(mesh) as usize;
        let now = web_time::Instant::now();
        let started = self
            .pending
            .get_mut(&key)
            .filter(|pending| pending.splits == splits);
        let Some(pending) = started else {
            self.pending.insert(key, start(mesh, splits, cutting, now));
            return None;
        };
        pending.asked_at = now;
        let baked = pending.done.lock().ok().and_then(|mut done| done.take());
        // A worker that died leaves its entry until no frame asks: one try a time asked.
        if baked.is_some() {
            self.pending.remove(&key);
        }
        baked
    }

    /// Lets go of every level no frame has asked for within `keep`: the camera came to
    /// rest, or the model was taken away, before it was cut.
    pub(super) fn forget_unasked(&mut self, keep: std::time::Duration) {
        let now = web_time::Instant::now();
        self.pending
            .retain(|_, pending| now.duration_since(pending.asked_at) < keep);
    }
}

fn start(mesh: &Arc<Mesh>, splits: &[usize], cutting: Cutting, now: web_time::Instant) -> Pending {
    let done = Arc::new(Mutex::new(None));
    let (source, at, laid) = (Arc::clone(mesh), splits.to_vec(), Arc::clone(&done));
    crate::job::spawn(move || {
        let baked = bake(&source, &at, None, cutting);
        if let Ok(mut laid) = laid.lock() {
            *laid = Some(baked);
        }
    });
    Pending {
        _mesh: Arc::clone(mesh),
        splits: splits.to_vec(),
        done,
        asked_at: now,
    }
}

impl ViewportResources {
    /// Cuts every mesh `frame` draws that the card does not hold yet on every core, and puts
    /// them on it; a lighter level with a stand-in is left to a worker.
    pub(super) fn bake_new(
        &mut self,
        device: &wgpu::Device,
        frame: &FrameInput<'_>,
        splits: &Splits,
    ) {
        let mut wanted: HashMap<usize, (&Arc<Mesh>, Option<&SmoothNormals>)> = HashMap::new();
        let draws = frame.models.iter().chain(frame.markers).chain(frame.solids);
        for draw in draws.chain(cut_draws(frame)) {
            let key = Arc::as_ptr(&draw.mesh) as usize;
            let smooth = draw.normals.as_deref();
            if self.holds(key, &splits[&key], smooth.is_some()) || self.waits(draw, frame) {
                continue;
            }
            let entry = wanted.entry(key).or_insert((&draw.mesh, smooth));
            entry.1 = entry.1.or(smooth);
        }
        let wanted: Vec<_> = wanted.into_values().collect();
        let to_cut: Vec<ToCut<'_>> = (wanted.iter())
            .map(|(mesh, smooth)| {
                (
                    &***mesh,
                    &splits[&(Arc::as_ptr(mesh) as usize)][..],
                    *smooth,
                )
            })
            .collect();
        let pieces = pieces_of(device, &to_cut);
        for ((mesh, smooth), pieces) in wanted.into_iter().zip(pieces) {
            let at = &splits[&(Arc::as_ptr(mesh) as usize)];
            self.hold(mesh, at, smooth.is_some(), pieces);
        }
    }

    /// Whether `draw` is of a lighter level a worker cuts while its stand-in is drawn.
    fn waits(&self, draw: &ModelDraw, frame: &FrameInput<'_>) -> bool {
        frame.stand_ins.iter().any(|(level, whole)| {
            Arc::ptr_eq(level, &draw.mesh)
                && self.meshes.contains_key(&(Arc::as_ptr(whole) as usize))
        })
    }

    /// What a draw of a lighter level not yet on the card draws instead: the mesh it
    /// lightens, once that is. `None` draws the level itself, uploading it now if need be.
    pub(super) fn stand_in(
        &mut self,
        device: &wgpu::Device,
        draw: &ModelDraw,
        splits: &[usize],
        frame: &FrameInput<'_>,
    ) -> Option<Drawn> {
        let key = Arc::as_ptr(&draw.mesh) as usize;
        if self.meshes.contains_key(&key) {
            return None;
        }
        let (_, whole) = frame
            .stand_ins
            .iter()
            .find(|(level, _)| Arc::ptr_eq(level, &draw.mesh))?;
        let whole_key = Arc::as_ptr(whole) as usize;
        if !self.meshes.contains_key(&whole_key) {
            return None;
        }
        if let Some(baked) = self.baking.ready(&draw.mesh, splits, Cutting::of(device)) {
            self.hold(&draw.mesh, splits, false, upload_baked(device, baked));
            return None;
        }
        let held = self.meshes.get(&whole_key)?;
        Some(Drawn {
            key: whole_key,
            mirrored: draw.instance.is_mirrored(),
            faces: 0..whole.faces.len(),
            opaque: draw.instance.is_opaque(),
            seen: visible::seen(held.bounds.as_ref(), &draw.instance, frame),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_geometry::{Vec3, ball};

    #[test]
    fn a_level_is_cut_on_a_worker_and_handed_over_once() {
        let mesh = Arc::new(ball(Vec3::ZERO, 10.0, 40, 40));
        let mut baking = Baking::default();
        let ask = |baking: &mut Baking| baking.ready(&mesh, &[], Cutting::roomy());
        assert!(
            ask(&mut baking).is_none(),
            "the first frame only sets a worker at it"
        );
        let baked = (0..500)
            .find_map(|_| {
                std::thread::sleep(std::time::Duration::from_millis(10));
                ask(&mut baking)
            })
            .expect("a worker cuts 3 200 faces within five seconds");
        let faces: usize = baked.iter().map(|piece| piece.faces.len()).sum();
        assert_eq!(faces, mesh.faces.len(), "every face goes up once");
        assert!(baking.pending.is_empty(), "nothing is left waiting");
    }

    #[test]
    fn a_level_whose_worker_died_is_not_cut_again_while_asked() {
        let mesh = Arc::new(ball(Vec3::ZERO, 10.0, 8, 8));
        let key = Arc::as_ptr(&mesh) as usize;
        let dead = Arc::new(Mutex::new(None));
        let died = Arc::downgrade(&dead);
        let mut baking = Baking::default();
        baking.pending.insert(
            key,
            Pending {
                _mesh: Arc::clone(&mesh),
                splits: Vec::new(),
                done: dead,
                asked_at: web_time::Instant::now(),
            },
        );
        for _ in 0..3 {
            assert!(baking.ready(&mesh, &[], Cutting::roomy()).is_none());
        }
        let kept = baking
            .pending
            .get(&key)
            .expect("the dead entry stays while asked");
        assert!(
            std::sync::Weak::ptr_eq(&died, &Arc::downgrade(&kept.done)),
            "no second worker is started while frames keep asking"
        );
    }
}
