use anyhow::{Result, bail};
use core_document::{ApplyError, raft_lift_under};
use core_geometry::transform_mesh;
use core_volume::Boolean;

use crate::i18n::tr;
use crate::job::{BooleanJob, BooleanOutcome, BooleanRequest, Counted, Method};
use crate::landing;
use crate::scene::{ObjectId, Scene, SceneObject, Taken};
use crate::status::Status;

/// Union, difference and intersection of the models picked on the plate, replacing them
/// with the one they make. See `docs/design/csg.md`.
#[derive(Debug, Default)]
pub struct BooleanTool {
    pub op: Boolean,
    pub job: Option<BooleanJob>,
    /// A combination carried a cavity into a new model, which a drainage check has not seen.
    reshelled: bool,
}

impl BooleanTool {
    /// Why Combine is greyed out, or `None` when it is not.
    pub fn blocker(&self, scene: &Scene) -> Option<String> {
        (picked(scene).len() < 2).then(pick_two)
    }

    /// Starts combining the picked models, in the order they were picked.
    pub fn start(&mut self, scene: &Scene) -> Result<()> {
        let models = picked(scene);
        if models.len() < 2 {
            bail!(pick_two());
        }
        self.start_on(&models, self.op, Method::Sampled);
        Ok(())
    }

    /// Starts combining the models `ids` name, in that order, by `op` and `method`, whatever
    /// is picked.
    pub fn start_asked(
        &mut self,
        scene: &Scene,
        ids: &[ObjectId],
        (op, method): (Boolean, Method),
    ) -> Result<()> {
        let models: Vec<&SceneObject> = ids
            .iter()
            .map(|id| {
                scene
                    .get(*id)
                    .ok_or_else(|| ApplyError::NoObject(*id).into())
            })
            .collect::<Result<_>>()?;
        if models.len() < 2 {
            return Err(ApplyError::TooFew.into());
        }
        self.start_on(&models, op, method);
        Ok(())
    }

    fn start_on(&mut self, models: &[&SceneObject], op: Boolean, method: Method) {
        let stood = models.iter().map(|object| {
            let lowest_mm = object.world_bounds().map(|bounds| bounds.mins.z);
            (lowest_mm, object.supports.raft_lift_mm())
        });
        self.job = Some(BooleanJob::spawn(BooleanRequest {
            taken: models.iter().map(|object| Taken::of(object)).collect(),
            placed: models
                .iter()
                .map(|object| transform_mesh(&object.mesh, object.transform))
                .collect(),
            hollows: models
                .iter()
                .map(|object| (object.hollow.clone(), object.transform))
                .collect(),
            off_raft_mm: raft_lift_under(stood, op),
            op,
            method,
        }));
    }

    /// Lands a finished run in the scene. Returns whether one is still going, which is what
    /// tells the window to keep repainting.
    pub fn poll(&mut self, scene: &mut Scene, status: &mut Status) -> bool {
        if let Some(landed) = self.land(scene) {
            *status = landed;
        }
        self.job.is_some()
    }

    /// Puts a finished combination on the plate in place of the models it took, with the
    /// hollows they held carried into it, unless one has changed or been hollowed since.
    fn land(&mut self, scene: &mut Scene) -> Option<Status> {
        let outcome = self.job.as_mut()?.poll()?;
        let job = self.job.take()?;
        let made = match outcome {
            BooleanOutcome::Combined(made) => *made,
            BooleanOutcome::Failed(message) => return Some(Status::Error(message)),
        };
        let (taken, took) = job.taken();
        let (name, count) = (taken.first()?.name.title(), taken.len());
        let (voxel_mm, through) = (made.voxel_mm, made.hollowed.through);
        let notes = match landing::land_remade(scene, (taken, took), made, job.off_raft_mm()) {
            Ok(notes) => notes,
            Err(changed) => return Some(Status::Error(changed)),
        };
        self.reshelled |= through.is_some();
        let said = match voxel_mm {
            None => tr!("boolean-done", name = name, count = count),
            Some(voxel_mm) => tr!(
                "boolean-done-sampled",
                name = name,
                count = count,
                lattice = format!("{voxel_mm:.2}")
            ),
        };
        Some(Status::noted(said, notes))
    }

    /// Whether a combination has carried a cavity into a new model since this was last asked.
    pub fn take_reshelled(&mut self) -> bool {
        std::mem::take(&mut self.reshelled)
    }

    pub fn is_busy(&self) -> bool {
        self.job.is_some()
    }

    /// How far the combination going has got, while it has counted something.
    pub fn counted(&self) -> Option<Counted> {
        self.job.as_ref()?.counted()
    }

    /// Gives up on the run going, which leaves the picked models as they are.
    pub fn cancel(&mut self, status: &mut Status) {
        if self.job.take().is_some() {
            *status = Status::Info(tr!("boolean-cancelled"));
        }
    }
}

/// The names of the models a combination would take, in the order they were picked.
pub(crate) fn picked_names(scene: &Scene) -> Vec<String> {
    picked(scene)
        .into_iter()
        .map(|object| object.name.title())
        .collect()
}

/// The picked models a combination would take, in the order they were picked: only those
/// on the plate being edited and not hidden.
fn picked(scene: &Scene) -> Vec<&SceneObject> {
    scene
        .selection()
        .iter()
        .filter_map(|id| scene.targets().find(|object| object.id == *id))
        .collect()
}

/// Why there is nothing to combine yet.
fn pick_two() -> String {
    crate::ui::by_hand(tr!("boolean-pick-two-touch"), tr!("boolean-pick-two"))
}

#[cfg(test)]
mod tests;
