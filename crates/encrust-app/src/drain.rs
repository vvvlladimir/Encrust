use anyhow::{Result, bail};
use core_engine::CupVent;
use core_engine::project::DrainState;
use core_geometry::Scalar;
use core_supports::Trapped;
use core_volume::{HoleSize, ModelHollow};
use serde::{Deserialize, Serialize};

use crate::i18n::tr;
use crate::job::{DrainsJob, Pockets, TrapJob, TrapOutcome, TrapRequest, TrapTask, trap_tasks};
use crate::scene::{ObjectId, Scene, SceneObject};
use crate::status::Status;

mod auto;
mod plugs;
mod points;

pub use plugs::{land_ended, plug_last};
pub use points::drill_at_fractions;

/// What a click in the viewport puts down.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Placing {
    #[default]
    Hole,
    /// Each click adds a point to the channel being laid out on the model it lands on.
    Channel,
}

/// What the Drain tool is set to, and the drainage check it has going.
///
/// The sizes are baked into each hole as it is placed, the way a blocker takes the size it
/// was dropped at, so moving a slider changes the next hole and not the ones standing.
#[derive(Debug, Default)]
pub struct DrainTool {
    /// What the panel is set to, in the shape a project writes it down in (ADR 0191).
    pub state: DrainState,
    pub placing: Placing,
    pub job: Option<TrapJob>,
    /// The search for holes that drain the picked models, going.
    pub auto: Option<DrainsJob>,
    /// Whether a check has finished since the plate last changed under it. A check is
    /// asked for by hand and never follows a run; see ADR 0198.
    pub checked: bool,
    /// The plugs being cut on a worker, one cut a model at a time.
    laying: Vec<plugs::Laying>,
    /// Plugs asked for that wait for a cut under way, or a drag, to end.
    waiting: Vec<plugs::Waiting>,
    /// Plugs cut that wait for their model's holes to be taken out, to land with them.
    held: Vec<plugs::Ended>,
    read: Option<plugs::ReadModel>,
}

impl DrainTool {
    /// The hole the next click drills, into whichever model: the window's (ADR 0397).
    pub fn size(&self) -> HoleSize {
        size_of(&self.state)
    }

    /// Starts looking for resin that cannot get out of anything visible on the plate.
    pub fn start(&mut self, scene: &Scene, layer_height_mm: Scalar) -> Result<()> {
        let tasks = trap_tasks(scene);
        if tasks.is_empty() {
            bail!(tr!("drain-nothing-visible"));
        }

        self.checked = false;
        self.job = Some(TrapJob::spawn(TrapRequest {
            tasks,
            layer_height_mm,
        }));
        Ok(())
    }

    /// The same check of `ids` alone, whatever is picked, handed back: what Prepare reads
    /// `trapped` off.
    pub fn scan_on(scene: &Scene, ids: &[ObjectId], layer_height_mm: Scalar) -> Result<TrapJob> {
        let tasks: Vec<TrapTask> = scene.named(ids).map(TrapTask::of).collect();
        if tasks.is_empty() {
            bail!(tr!("drain-nothing-visible"));
        }
        Ok(TrapJob::spawn(TrapRequest {
            tasks,
            layer_height_mm,
        }))
    }

    /// Gives up on the check going, which leaves what the last one found.
    pub fn cancel(&mut self, status: &mut Status) {
        if self.job.take().is_some() {
            *status = Status::Info(tr!("drain-cancelled"));
        }
    }

    /// Says that the plate has moved under the last check: a cavity was cut, or a hole or
    /// a channel went in or came out, so what the panel shows is no longer current.
    pub fn stale(&mut self) {
        self.checked = false;
    }

    /// Drains a running check or drain search into the scene and the stage notice. Returns
    /// whether one is still going, which is what tells the window to keep repainting.
    pub fn poll(&mut self, scene: &mut Scene, status: &mut Status) -> bool {
        self.poll_check(scene, status) | self.poll_auto(scene, status)
    }

    fn poll_check(&mut self, scene: &mut Scene, status: &mut Status) -> bool {
        let Some(job) = self.job.as_mut() else {
            return false;
        };
        let Some(outcome) = job.poll() else {
            return true;
        };

        self.job = None;
        match outcome {
            TrapOutcome::Checked(models) => {
                let found = land_checked(scene, models);
                self.checked = true;
                *status = Status::Info(tr!("drain-found", count = found));
            }
            TrapOutcome::Failed(message) => *status = Status::Error(message),
        }
        false
    }

    /// Digs the channel every model has been laying out, and says how many were dug.
    pub fn finish_channels(&mut self, scene: &mut Scene) -> usize {
        self.stale();
        let mut dug = 0;
        for object in scene.targets_mut() {
            let size = self.size();
            let transform = object.transform;
            if !object.hollow.pending().is_empty() && object.hollow.finish_channel(size, transform)
            {
                dug += 1;
            }
        }
        dug
    }

    /// Drills a hole into pocket `index` of model `id` alone, at its lowest point, and
    /// takes its mark off. Answers whether a hole went in.
    pub fn drill_pocket(&mut self, scene: &mut Scene, id: ObjectId, index: usize) -> bool {
        let Some(object) = scene.get_mut(id) else {
            return false;
        };
        let Some(target) = object.traps.found().get(index).map(|trapped| trapped.at) else {
            return false;
        };
        self.stale();
        let size = self.size();
        let drilled =
            object
                .hollow
                .drill_into(&object.mesh, &object.bvh, target, size, object.transform);
        if drilled {
            plug_last(object, self.state.plugs);
        }
        object.traps.remove(index);
        drilled
    }

    /// Drills each of `vents` at `size` to its own depth, and says how many it put in.
    pub fn drill_vents(
        &mut self,
        scene: &mut Scene,
        vents: &[(ObjectId, CupVent)],
        size: HoleSize,
    ) -> usize {
        self.stale();
        let mut drilled = 0;
        for (id, vent) in vents {
            let Some(object) = scene.get_mut(*id) else {
                continue;
            };
            let size = HoleSize {
                depth_mm: vent.depth_mm,
                ..size
            };
            let (mesh, bvh, transform) = (&object.mesh, &object.bvh, object.transform);
            let (mouth, outward) = (vent.mouth_mm, vent.outward);
            let hole = ModelHollow::drain_at(mesh, bvh, mouth, outward, size, transform);
            if hole.is_some_and(|hole| object.drill_hole(hole)) {
                drilled += 1;
            }
        }
        drilled
    }

    /// Drills a hole into every pocket the last check found, and says how many it put in.
    ///
    /// The marks come off with them: whether the holes drained what they were put in is
    /// the next check's answer, not this one's.
    pub fn drill_found(&mut self, scene: &mut Scene) -> usize {
        self.stale();
        let mut drilled = 0;

        for object in scene.targets_mut() {
            let size = self.size();
            let targets: Vec<_> = object
                .traps
                .found()
                .iter()
                .map(|trapped| trapped.at)
                .collect();
            for target in targets {
                if object.hollow.drill_into(
                    &object.mesh,
                    &object.bvh,
                    target,
                    size,
                    object.transform,
                ) {
                    plug_last(object, self.state.plugs);
                    drilled += 1;
                }
            }
            object.traps.clear();
        }
        drilled
    }

    /// How much narrower than its hole a plug of `object` is drawn, millimetres a side: its
    /// own gap, or the plate's.
    pub(crate) fn plug_gap_for(&self, object: &SceneObject) -> Scalar {
        object.own.plug_gap_mm.unwrap_or(self.state.plug_gap_mm)
    }
}

fn size_of(state: &DrainState) -> HoleSize {
    HoleSize {
        diameter_mm: state.diameter_mm,
        depth_mm: state.depth_mm,
        taper: state.taper,
        shape: state.shape,
        turn_deg: state.turn_deg,
    }
}

/// Marks on each model checked the pockets the check found in it; answers how many in all.
pub fn land_checked(scene: &mut Scene, models: Vec<Pockets>) -> usize {
    let found = models.iter().map(|model| model.trapped.len()).sum();
    for model in models {
        if let Some(object) = scene.get_mut(model.id) {
            object.traps.set(model.trapped);
        }
    }
    found
}

/// The pockets of resin the last drainage check found in one model, in its own space.
/// Each carries the box it fills, and the viewport paints the cavity red inside those
/// boxes alone, so draining one pocket takes its own red away (ADR 0200). The check reads
/// the slice stack, which is why these sit beside the model's `ModelHollow` rather than in
/// it; see `docs/decisions/0129`.
#[derive(Debug, Clone, Default)]
pub struct Traps {
    found: Vec<Trapped>,
}

impl Traps {
    pub fn found(&self) -> &[Trapped] {
        &self.found
    }

    pub fn set(&mut self, found: Vec<Trapped>) {
        self.found = found;
    }

    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Takes the mark off pocket `index` alone.
    pub fn remove(&mut self, index: usize) {
        if index < self.found.len() {
            self.found.remove(index);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core_geometry::{Mesh, Orientation, Transform, Vec3, diagnose};
    use std::sync::Arc;

    use crate::scene::{ImportSummary, Imported};

    fn scene_with_a_tetrahedron() -> Scene {
        let mesh = Mesh::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(20.0, 0.0, 0.0),
                Vec3::new(0.0, 20.0, 0.0),
                Vec3::new(0.0, 0.0, 20.0),
            ],
            vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
        );
        let mut scene = Scene::default();
        scene.insert(Imported::new(
            "tetrahedron".to_owned(),
            Arc::new(mesh.clone()),
            Transform::default(),
            ImportSummary {
                vertices_merged: 0,
                faces_removed: 0,
                seams_stitched: 0,
                orientation: Orientation {
                    flipped_faces: 0,
                    inverted_shells: 0,
                    orientable: true,
                },
                diagnostics: diagnose(&mesh),
            },
        ));
        scene
    }

    #[test]
    fn a_check_runs_only_when_it_is_asked_for() {
        let mut scene = scene_with_a_tetrahedron();
        let mut tool = DrainTool::default();
        let mut status = Status::default();

        tool.stale();
        assert!(
            tool.job.is_none(),
            "a cut that moved says the last check is out of date and starts no new one"
        );

        tool.start(&scene, 0.05).expect("a closed mesh checks");
        while tool.poll(&mut scene, &mut status) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(tool.checked, "the check that was asked for answered");
    }

    #[test]
    fn a_cut_leaves_the_last_check_out_of_date() {
        let mut scene = scene_with_a_tetrahedron();
        let mut tool = DrainTool::default();
        let mut status = Status::default();

        tool.start(&scene, 0.05).expect("a closed mesh checks");
        while tool.poll(&mut scene, &mut status) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        assert!(tool.checked);

        tool.stale();
        assert!(
            !tool.checked,
            "the plate moved, so what the panel reports is no longer what it holds"
        );
    }

    #[test]
    fn drilling_one_pocket_leaves_the_others_marked() {
        let mut scene = scene_with_a_tetrahedron();
        let id = scene.objects()[0].id;
        let pocket = |x: f32, volume_mm3: f32| Trapped {
            at: Vec3::new(x, 2.0, 2.0),
            volume_mm3,
            bounds: core_geometry::Aabb::new(Vec3::ZERO, Vec3::splat(4.0)),
        };
        let found = vec![pocket(2.0, 10.0), pocket(3.0, 20.0)];
        scene.get_mut(id).expect("just inserted").traps.set(found);

        let mut tool = DrainTool::default();
        tool.drill_pocket(&mut scene, id, 0);
        let left = scene.get(id).expect("still there").traps.found().to_vec();
        assert_eq!(left.len(), 1, "the drilled pocket alone loses its mark");
        assert_eq!(left[0].volume_mm3, 20.0, "the second pocket stays");
        assert!(
            !tool.drill_pocket(&mut scene, id, 5),
            "no pocket five to drill"
        );
    }

    #[test]
    fn a_cup_vent_takes_away_the_support_it_drills_out_and_leaves_the_rest() {
        let mesh = core_geometry::cuboid(Vec3::ZERO, Vec3::splat(10.0));
        let lifted = Transform::from_translation(Vec3::new(0.0, 0.0, 5.0));
        let summary = ImportSummary::made(diagnose(&mesh));
        let mut scene = Scene::default();
        let id = scene.insert(Imported::new(
            "cube".to_owned(),
            Arc::new(mesh),
            lifted,
            summary,
        ));
        let object = scene.get_mut(id).expect("just inserted");
        object.supports.add(Vec3::new(5.0, 5.0, 5.0), lifted, 0);
        object.supports.add(Vec3::new(1.0, 1.0, 5.0), lifted, 0);
        let vent = CupVent {
            model: 0,
            mouth_mm: Vec3::new(5.0, 5.0, 5.0),
            outward: Vec3::NEG_Z,
            depth_mm: 2.0,
        };

        let drilled =
            DrainTool::default().drill_vents(&mut scene, &[(id, vent)], HoleSize::default());

        assert_eq!(drilled, 1, "the vent is drilled");
        let object = scene.get(id).expect("still there");
        assert_eq!(
            object.supports.points().len(),
            1,
            "the support under the vent goes, the other stays"
        );
    }

    #[test]
    fn an_empty_plate_has_nothing_to_check() {
        let scene = Scene::default();
        let mut tool = DrainTool::default();
        assert!(tool.start(&scene, 0.05).is_err());
    }
}
