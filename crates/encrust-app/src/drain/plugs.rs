use std::sync::{Arc, Weak};

use core_document::{plugs_asked, plugs_holding, plugs_to_cut};
use core_engine::project::PlugsLaid;
use core_geometry::{Mesh, Scalar};
use core_plate::PlateArea;
use core_volume::{ModelRead, PlugSource, Plugs, Step};

use super::DrainTool;
use crate::drilling::{ModelReads, least_along};
use crate::i18n::tr;
use crate::job::{PlugsJob, PlugsRequest, spawn_plugs};
use crate::scene::{ObjectId, Scene, SceneObject};
use crate::status::Status;

use plate::replace;

/// The plugs being cut for one model, and what they are cut for.
#[derive(Debug)]
pub struct Laying {
    model: ObjectId,
    /// The mesh they are cut from, not held so a model replaced meanwhile is let go.
    mesh: Weak<Mesh>,
    wanted: PlugsLaid,
    /// For each hole wanted, the hole laid before whose plug still holds and is kept.
    kept: Vec<Option<usize>>,
    /// The model asks for other plugs now: the cut is asked to stop at its next step and thrown
    /// away when it ends, even after an undo, and the next cut starts then, not beside it.
    stale: bool,
    /// The number of the edit that asked for them, `History::next_edit` when they started.
    asked_by: u64,
    /// The model read the cut waits on while it reads, shared with the model's drill.
    read: Arc<ModelRead>,
    job: PlugsJob,
}

/// Plugs a model asks for that cannot be started yet, and the edit that first asked for them.
#[derive(Debug)]
pub struct Waiting {
    model: ObjectId,
    wanted: PlugsLaid,
    asked_by: u64,
}

/// A cut that has ended, waiting to be laid into the edit that asked for it.
#[derive(Debug)]
pub struct Ended {
    model: ObjectId,
    /// The mesh they were cut from, as in [`Laying`], so held ones go stale with it.
    mesh: Weak<Mesh>,
    wanted: PlugsLaid,
    /// As in [`Laying`]: the plugs laid before that stay, by the hole they now answer.
    kept: Vec<Option<usize>>,
    asked_by: u64,
    made: Result<Plugs, String>,
}

impl Ended {
    /// The number of the edit that asked for these plugs, for `History::land`.
    pub fn asked_by(&self) -> u64 {
        self.asked_by
    }
}

/// The piece of a model read round its last holes, kept for the next cut while the model is
/// the same mesh.
#[derive(Debug)]
pub struct ReadModel {
    model: ObjectId,
    mesh: Weak<Mesh>,
    source: PlugSource,
}

impl DrainTool {
    /// Starts cutting the plugs of every model whose holes, wall or gap moved since last laid,
    /// once `settled`; a model read back from a project keeps its plugs as they stand (ADR 0313).
    pub fn lay_plugs(
        &mut self,
        scene: &mut Scene,
        drift_mm: Scalar,
        settled: bool,
        asked_by: u64,
        reads: &mut ModelReads,
    ) {
        let due: Vec<(ObjectId, PlugsLaid, bool)> = scene
            .objects()
            .iter()
            .filter(|object| object.plug_of.is_none())
            .filter_map(|object| {
                let wanted = self.plugs_for(object, drift_mm, true);
                let kept = match &object.plugs_laid {
                    _ if object.plugs_read => true,
                    Some(laid) if *laid == wanted => return None,
                    Some(_) => false,
                    None => true,
                };
                Some((object.id, wanted, kept))
            })
            .collect();
        self.drop_what_no_model_asks(scene, &due);

        for (id, wanted, kept) in due {
            if kept || wanted.holes.is_empty() {
                if !kept {
                    take_away(scene, id);
                }
                if let Some(object) = scene.get_mut(id) {
                    object.plugs_laid = Some(wanted);
                    object.plugs_read = false;
                }
            } else if !self.held.iter().any(|held| held.model == id) {
                self.ask(scene, id, wanted, settled, asked_by, reads);
            }
        }
    }

    /// Stops a cut, and drops a cut held or waiting, for what its model no longer asks, as
    /// after an undo, or from a mesh since replaced: none of them is laid.
    fn drop_what_no_model_asks(&mut self, scene: &Scene, due: &[(ObjectId, PlugsLaid, bool)]) {
        let asked = |model: ObjectId, wanted: &PlugsLaid| {
            due.iter().any(|(id, due, _)| *id == model && due == wanted)
        };
        let stands = |model: ObjectId, mesh: &Weak<Mesh>, wanted: &PlugsLaid| {
            let same_mesh = scene
                .get(model)
                .is_some_and(|object| mesh.as_ptr() == Arc::as_ptr(&object.mesh));
            same_mesh && asked(model, wanted)
        };
        for laying in self.laying.iter_mut().filter(|laying| !laying.stale) {
            if !stands(laying.model, &laying.mesh, &laying.wanted) {
                laying.stale = true;
                laying.job.give_up();
            }
        }
        self.held
            .retain(|held| stands(held.model, &held.mesh, &held.wanted));
        self.waiting
            .retain(|waiting| asked(waiting.model, &waiting.wanted));
    }

    /// Starts cutting the plugs `wanted` for model `id` where nothing holds them back, else
    /// keeps them waiting, under the edit that first asked for them either way.
    fn ask(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        wanted: PlugsLaid,
        settled: bool,
        asked_by: u64,
        reads: &mut ModelReads,
    ) {
        let asked_by = self
            .waiting
            .iter()
            .find(|waiting| waiting.model == id)
            .map_or(asked_by, |waiting| waiting.asked_by);
        self.waiting.retain(|waiting| waiting.model != id);
        if settled && !self.laying.iter().any(|laying| laying.model == id) {
            self.start_plugs(scene, id, wanted, asked_by, reads);
        } else {
            self.waiting.push(Waiting {
                model: id,
                wanted,
                asked_by,
            });
        }
    }

    /// Starts cutting the plugs `wanted` for model `id`, handing the cut the model as last
    /// read where it is still the same mesh.
    fn start_plugs(
        &mut self,
        scene: &Scene,
        id: ObjectId,
        wanted: PlugsLaid,
        asked_by: u64,
        reads: &mut ModelReads,
    ) {
        let Some(object) = scene.get(id) else {
            return;
        };
        let source = self
            .read
            .take_if(|read| read.model == id && read.mesh.as_ptr() == Arc::as_ptr(&object.mesh))
            .map(|read| read.source);
        let read = reads.of(&object.mesh);
        let kept = plugs_holding(scene, id, object.plugs_laid.as_ref(), &wanted);
        let job = spawn_plugs(PlugsRequest {
            read: Arc::clone(&read),
            bvh: Arc::clone(&object.bvh),
            source,
            holes: wanted.holes.clone(),
            cut: plugs_to_cut(&wanted, &kept),
            wall_mm: wanted.wall_mm,
            gap_mm: wanted.gap_mm,
        });
        self.laying.push(Laying {
            model: id,
            mesh: Arc::downgrade(&object.mesh),
            wanted,
            kept,
            stale: false,
            asked_by,
            read,
            job,
        });
    }

    /// The cuts that have ended and still stand for what their model asks, keeping the model
    /// each read for the next cut. Cheap while none has ended, so it runs every frame.
    pub fn poll_plugs(&mut self) -> Vec<Ended> {
        let mut ended = Vec::new();
        let mut index = 0;
        while index < self.laying.len() {
            let Some((source, made)) = self.laying[index].job.poll() else {
                index += 1;
                continue;
            };
            let laying = self.laying.swap_remove(index);
            if let Some(source) = source.filter(|_| laying.mesh.strong_count() > 0) {
                self.read = Some(ReadModel {
                    model: laying.model,
                    mesh: laying.mesh.clone(),
                    source,
                });
            }
            if !laying.stale {
                ended.push(Ended {
                    model: laying.model,
                    mesh: laying.mesh,
                    wanted: laying.wanted,
                    kept: laying.kept,
                    asked_by: laying.asked_by,
                    made,
                });
            }
        }
        ended
    }

    /// Lays the plugs `ended` cut in place of the ones laid before, on the usable `area`, and
    /// says so where a plug is only sampled, missing or off the free plate.
    pub fn land_plugs(scene: &mut Scene, ended: &Ended, area: PlateArea, status: &mut Status) {
        let id = ended.model;
        match &ended.made {
            Ok(made) => {
                let asked = (&ended.wanted, &ended.kept[..]);
                let crowded = match replace(scene, id, asked, &made.meshes, area) {
                    Ok(crowded) => crowded,
                    Err(error) => {
                        let error = anyhow::Error::new(error).context(tr!("drain-plugs-failed"));
                        *status = Status::failed(&error);
                        0
                    }
                };
                let notes: Vec<String> = [
                    (
                        made.sampled,
                        tr!("drain-plugs-sampled", count = made.sampled),
                    ),
                    (made.closed, tr!("drain-plugs-closed", count = made.closed)),
                    (crowded, tr!("drain-plugs-aside", count = crowded)),
                ]
                .into_iter()
                .filter(|(count, _)| *count > 0)
                .map(|(_, note)| note)
                .collect();
                if let Some((first, rest)) = notes.split_first() {
                    *status = Status::Noted(first.clone(), rest.to_vec());
                }
            }
            Err(message) => {
                let error = anyhow::Error::msg(message.clone()).context(tr!("drain-plugs-failed"));
                *status = Status::failed(&error);
            }
        }
        if let Some(object) = scene.get_mut(id) {
            object.plugs_laid = Some(ended.wanted.clone());
        }
    }

    /// Whether plugs are being cut.
    pub fn laying_plugs(&self) -> bool {
        !self.laying.is_empty() || !self.held.is_empty()
    }

    /// How many plugs are being cut, one a hole not kept, and the step and share of the cut
    /// least far along; `None` while none is.
    pub fn plugs_progress(&self) -> Option<(usize, Step, f32)> {
        let (step, share) = least_along(
            self.laying
                .iter()
                .map(|laying| (laying.job.counted(), &*laying.read)),
        )?;
        let count = self
            .laying
            .iter()
            .map(|laying| laying.kept.iter().filter(|kept| kept.is_none()).count())
            .sum();
        Some((count, step, share))
    }

    /// Lets go of the piece of a model kept read for its plugs once they are no longer being
    /// worked on.
    pub fn forget_read_model(&mut self) {
        self.read = None;
    }

    /// Lays no plug for model `id`'s holes as they are cut now, keeping those laid already:
    /// what a recipe's drain step with `plugs = false` asks.
    pub fn leave_unplugged(&self, scene: &mut Scene, id: ObjectId, drift_mm: Scalar) {
        let wanted = (scene.get(id)).map(|object| self.plugs_for(object, drift_mm, false));
        if let Some((object, wanted)) = scene.get_mut(id).zip(wanted) {
            object.plugs_laid = Some(wanted);
        }
    }

    /// The plugs `object` asks for now: one a hole as it is cut, but none for a hole left
    /// unplugged, nor, unless `plugging`, for a hole its record was not cut for.
    fn plugs_for(&self, object: &SceneObject, drift_mm: Scalar, plugging: bool) -> PlugsLaid {
        let gap_mm = self.plug_gap_for(object) - drift_mm;
        plugs_asked(&object.hollow, object.transform.least_scale(), gap_mm)
            .unplugged_after(object.plugs_laid.as_ref(), plugging)
    }
}

/// Leaves the hole last drilled into `object` with no plug, unless `plugging`: the Drain tool's
/// switch, which holes drilled before keep as they were.
pub fn plug_last(object: &mut SceneObject, plugging: bool) {
    if plugging {
        return;
    }
    if let (Some(laid), Some(hole)) = (object.plugs_laid.as_mut(), object.hollow.drains().last()) {
        laid.unplugged.push(*hole);
    }
}

/// Takes away the plugs laid for model `id`, leaving the selection where it was.
fn take_away(scene: &mut Scene, id: ObjectId) {
    let selection = scene.selection().to_vec();
    scene.remove_plugs_of(id);
    scene.select_many(&selection);
}

mod plate;
mod ready;

pub use ready::land_ended;

#[cfg(test)]
mod tests;
