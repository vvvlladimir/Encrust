use std::sync::{Arc, Weak};

use core_document::spaced_plugs;
use core_engine::project::PieceRole;
use core_geometry::{FastMap, Mesh, Scalar, Vec2};
use core_plate::PlateArea;
use core_volume::{
    DrainHole, ModelRead, PlugSource, Plugs, Step, laid_beside, plug_wall_mm, plugs_kept,
};

use super::DrainTool;
use crate::arrange::footprints_on;
use crate::drilling::{ModelReads, least_along};
use crate::i18n::tr;
use crate::job::{PlugsJob, PlugsRequest, spawn_plugs};
use crate::landing::place;
use crate::scene::{ModelName, ObjectId, Scene, SceneObject};
use crate::status::Status;

/// What one model's plugs were last laid for, in its own space: they are laid again
/// whenever it changes (ADR 0313). The default is laid for nothing, a model's first word.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlugsLaid {
    holes: Vec<DrainHole>,
    wall_mm: Option<Scalar>,
    gap_mm: Scalar,
}

/// The plugs being cut for one model, and what they are cut for.
#[derive(Debug)]
pub struct Laying {
    model: ObjectId,
    /// The mesh they are cut from, not held so a model replaced meanwhile is let go.
    mesh: Weak<Mesh>,
    wanted: PlugsLaid,
    /// For each hole wanted, the hole laid before whose plug still holds and is kept.
    kept: Vec<Option<usize>>,
    /// The model asks for other plugs now: these are thrown away when they land, and the
    /// next cut starts then rather than beside this one, which cannot be stopped.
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
                let wanted = self.plugs_for(object, drift_mm);
                let kept = match &object.plugs_laid {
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
                }
            } else if !self.held.iter().any(|held| held.model == id) {
                self.ask(scene, id, wanted, settled, asked_by, reads);
            }
        }
    }

    /// Marks stale a cut, and drops a cut held or waiting, for what its model no longer asks, as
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
        for laying in &mut self.laying {
            laying.stale = !stands(laying.model, &laying.mesh, &laying.wanted);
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
        let kept = still_holding(scene, object, &wanted);
        let job = spawn_plugs(PlugsRequest {
            read: Arc::clone(&read),
            bvh: Arc::clone(&object.bvh),
            source,
            holes: wanted.holes.clone(),
            cut: kept.iter().map(Option::is_none).collect(),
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

    /// Lays the plugs `ended` cut in place of the ones laid before, on a plate `plate_mm`
    /// across, and says so where a plug is only sampled, missing or off the free plate.
    pub fn land_plugs(scene: &mut Scene, ended: &Ended, plate_mm: Vec2, status: &mut Status) {
        let id = ended.model;
        match &ended.made {
            Ok(made) => {
                let asked = (&ended.wanted.holes[..], &ended.kept[..]);
                let crowded = replace(scene, id, asked, &made.meshes, plate_mm);
                let notes: Vec<String> = [
                    (
                        made.sampled,
                        tr!("drain-plugs-sampled", count = made.sampled),
                    ),
                    (made.closed, tr!("drain-plugs-closed", count = made.closed)),
                    (crowded, tr!("drain-plugs-crowded", count = crowded)),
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

    /// How many plugs are being cut, one a hole not kept of every model whose cut is under way, and
    /// the step and share of the cut least far along; `None` while none is.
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
        let wanted = scene.get(id).map(|object| self.plugs_for(object, drift_mm));
        if let Some((object, wanted)) = scene.get_mut(id).zip(wanted) {
            object.plugs_laid = Some(wanted);
        }
    }

    /// The plugs `object` asks for now: one a hole as it is cut.
    fn plugs_for(&self, object: &SceneObject, drift_mm: Scalar) -> PlugsLaid {
        let least = object.transform.least_scale();
        PlugsLaid {
            holes: object.hollow.cut().0.to_vec(),
            wall_mm: object
                .hollow
                .asked()
                .and_then(|asked| plug_wall_mm(asked.mode, asked.thickness_mm / least)),
            gap_mm: (self.plug_gap_for(object) - drift_mm) / least,
        }
    }
}

/// Names plug `id` after hole `number`.
fn renumber(scene: &mut Scene, id: ObjectId, number: usize) {
    if let Some(plug) = scene.get_mut(id)
        && let Some(last) = plug.name.roles.last_mut()
    {
        *last = PieceRole::Plug(number);
    }
}

/// Takes away the plugs laid for model `id`, leaving the selection where it was.
fn take_away(scene: &mut Scene, id: ObjectId) {
    let selection = scene.selection().to_vec();
    scene.remove_plugs_of(id);
    scene.select_many(&selection);
}

/// For each hole `wanted` of `object`, the hole laid before whose plug still holds and still
/// stands on the plate, so is kept where it stands rather than cut again.
fn still_holding(scene: &Scene, object: &SceneObject, wanted: &PlugsLaid) -> Vec<Option<usize>> {
    let Some(laid) = (object.plugs_laid.as_ref())
        .filter(|laid| laid.wall_mm == wanted.wall_mm && laid.gap_mm == wanted.gap_mm)
    else {
        return vec![None; wanted.holes.len()];
    };
    let standing = plug_numbers(scene, object.id);
    plugs_kept(&laid.holes, &wanted.holes, wanted.wall_mm)
        .into_iter()
        .map(|kept| kept.filter(|before| standing.contains_key(&(before + 1))))
        .collect()
}

/// Each plug laid for model `id`, by its number.
fn plug_numbers(scene: &Scene, id: ObjectId) -> FastMap<usize, ObjectId> {
    (scene.objects().iter())
        .filter(|object| object.plug_of == Some(id))
        .filter_map(|object| match object.name.roles.last() {
            Some(PieceRole::Plug(number)) => Some((*number, object.id)),
            _ => None,
        })
        .collect()
}

/// Keeps the plugs of model `id` that `kept` names for its `holes`, numbered after the hole each
/// now answers, takes away the rest, and lays `made` for the others on a plate `plate_mm`
/// across, leaving the selection where it was. Answers how many found no room.
fn replace(
    scene: &mut Scene,
    id: ObjectId,
    (holes, kept): (&[DrainHole], &[Option<usize>]),
    made: &[Mesh],
    plate_mm: Vec2,
) -> usize {
    let standing = plug_numbers(scene, id);
    let renumbered: FastMap<ObjectId, usize> = (kept.iter().enumerate())
        .filter_map(|(hole, kept)| Some((*standing.get(&((*kept)? + 1))?, hole + 1)))
        .collect();
    let selection = scene.selection().to_vec();
    for plug in standing.into_values() {
        match renumbered.get(&plug) {
            Some(&number) => renumber(scene, plug, number),
            None => scene.remove(plug),
        }
    }
    let found = scene.get(id).and_then(|object| {
        let beside = object.world_bounds()?;
        Some((beside, object.transform, object.name.clone(), object.plate))
    });
    let mut crowded = 0;
    if let Some((beside, transform, name, plate)) = found {
        // `laid_beside` leaves out an empty plug, so each is numbered after its own hole.
        let numbers = (1..).zip(made).filter(|(_, plug)| !plug.is_empty());
        let laid = numbers
            .map(|(number, _)| number)
            .zip(laid_beside(made, holes, transform, beside));
        crowded = lay_out(scene, id, plate, &name, laid, plate_mm);
    }
    scene.select_many(&selection);
    crowded
}

/// Puts `plugs`, numbered and already in plate coordinates, on `plate`, each marked as a plug
/// of `model` and moved to the nearest spot clear of what stands there, inside the plate
/// where it fits. Answers how many fit nowhere and were left where they were laid.
fn lay_out(
    scene: &mut Scene,
    model: ObjectId,
    plate: u32,
    name: &ModelName,
    plugs: impl Iterator<Item = (usize, Mesh)>,
    plate_mm: Vec2,
) -> usize {
    let area = PlateArea::whole(plate_mm);
    let (spaced, crowded) = spaced_plugs(plugs, &footprints_on(scene, plate), area);
    for (number, plug) in spaced {
        let (id, _) = place(scene, plate, name.then(Some(PieceRole::Plug(number))), plug);
        if let Some(plug) = scene.get_mut(id) {
            plug.plug_of = Some(model);
        }
    }
    crowded
}

mod ready;

pub use ready::land_ended;

#[cfg(test)]
mod tests;
