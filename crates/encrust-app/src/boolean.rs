use anyhow::{Result, bail};
use core_document::ApplyError;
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
        (picked(scene).len() < 2).then(|| tr!("boolean-pick-two"))
    }

    /// Starts combining the picked models, in the order they were picked.
    pub fn start(&mut self, scene: &Scene) -> Result<()> {
        let models = picked(scene);
        if models.len() < 2 {
            bail!(tr!("boolean-pick-two"));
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
        let [first, ..] = taken else {
            return None;
        };
        let changed = taken.iter().zip(took).find(|(model, hollow)| {
            (scene.get(model.id)).is_some_and(|object| !object.hollow.stands_as(hollow))
        });
        if let Some((model, _)) = changed {
            return Some(Status::Error(tr!(
                "job-model-changed",
                name = model.name.title()
            )));
        }
        let own = made
            .numbers_of
            .and_then(|index| scene.get(taken.get(index)?.id))
            .and_then(|object| object.own.hollow.clone());
        if let Err(changed) = landing::take_off(scene, taken) {
            return Some(Status::Error(changed));
        }
        let mended = landing::mending(usize::from(made.piece.mended));
        let id = landing::place_piece(scene, first.plate, first.name.clone(), made.piece);
        if let Some(object) = scene.get_mut(id) {
            object.hollow = made.hollowed.hollow;
            object.own.hollow = own;
            // What it replaced may have stood on supports, which do not come with it.
            object.stand_on_plate();
        }
        self.reshelled |= made.hollowed.through.is_some();
        let (name, count) = (first.name.title(), taken.len());
        let said = match made.voxel_mm {
            None => tr!("boolean-done", name = name, count = count),
            Some(voxel_mm) => tr!(
                "boolean-done-sampled",
                name = name,
                count = count,
                lattice = format!("{voxel_mm:.2}")
            ),
        };
        Some(Status::noted(said, mended.into_iter().collect()))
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

#[cfg(test)]
mod tests;
