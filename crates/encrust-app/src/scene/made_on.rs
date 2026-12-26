//! The resin each model's supports were made on, marked as they change, so the check names a
//! model standing on a plate that prints another (ADR 0500).

use core_engine::project::{SupportsMadeOn, other_resin, supports_key};
use core_supports::ModelSupports;

use super::{ObjectId, Scene, SceneObject};

/// The catalogue id of the resin a model's supports were made on, `None` where it has none or
/// it is not known, and the revision of the supports it was taken for.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MadeOn {
    resin: Option<String>,
    revision: u64,
}

impl MadeOn {
    /// What a project marked on `supports` as they were saved, still theirs where they are.
    pub fn read(saved: Option<&SupportsMadeOn>, supports: &ModelSupports) -> Self {
        let key = supports_key(supports.points(), supports.frozen());
        Self {
            resin: SupportsMadeOn::resin_of(saved, key).map(str::to_owned),
            revision: supports.revision(),
        }
    }

    /// Whether the mark was taken for `supports` as they are now.
    pub(super) fn is_of(&self, supports: &ModelSupports) -> bool {
        self.revision == supports.revision()
    }

    /// Keeps the resin for `supports` carried to a mended surface, made no other way.
    pub(super) fn stays_with(&mut self, supports: &ModelSupports) {
        self.revision = supports.revision();
    }

    /// Unmarked supports, as a model just made has.
    pub fn none_for(supports: &ModelSupports) -> Self {
        Self {
            resin: None,
            revision: supports.revision(),
        }
    }

    /// The mark a project keeps for `supports`.
    pub fn saved(&self, supports: &ModelSupports) -> Option<SupportsMadeOn> {
        Some(SupportsMadeOn {
            resin: self.resin.clone()?,
            supports: supports_key(supports.points(), supports.frozen())?,
        })
    }
}

impl Scene {
    /// Marks the supports changed since they were last marked with the resin of the plate
    /// they stand on: what they are made on from now.
    pub fn mark_supports_made_on(&mut self) {
        let resins: Vec<Option<String>> = (self.plates.iter())
            .map(|plate| plate.entry.resin.clone())
            .collect();
        for object in &mut self.objects {
            let revision = object.supports.revision();
            if object.made_on.revision == revision {
                continue;
            }
            let has_supports = !object.supports.is_empty();
            let resin = resins.get(object.plate as usize).cloned().flatten();
            object.made_on = MadeOn {
                resin: resin.filter(|_| has_supports),
                revision,
            };
        }
    }

    /// The resin `id`'s supports were made on, where its plate prints another.
    pub fn supports_on_other_resin(&self, id: ObjectId) -> Option<&str> {
        let object: &SceneObject = self.get(id)?;
        let plate = self.plates.get(object.plate as usize)?;
        other_resin(
            object.made_on.resin.as_deref(),
            plate.entry.resin.as_deref(),
        )
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;

    use crate::scene::fixtures::scene_of_boxes;

    fn on(resin: &str) -> (Option<String>, Option<String>) {
        (Some("printer".to_owned()), Some(resin.to_owned()))
    }

    #[test]
    fn a_supported_model_moved_to_a_plate_on_another_resin_is_named_until_supported_again() {
        let mut scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(5.0))]);
        scene.set_plate_machine(0, on("grey"));
        scene.add_plate();
        scene.set_plate_machine(1, on("clear"));
        let id = scene.objects()[0].id;
        let object = scene.get_mut(id).expect("the box");
        let transform = object.transform;
        object.supports.add(Vec3::new(2.0, 2.0, 0.0), transform, 0);
        scene.mark_supports_made_on();
        assert_eq!(
            scene.supports_on_other_resin(id),
            None,
            "made where it stands"
        );

        scene.move_to_plate(id, 1);
        scene.mark_supports_made_on();
        assert_eq!(scene.supports_on_other_resin(id), Some("grey"));

        let object = scene.get_mut(id).expect("the box");
        object.supports.add(Vec3::new(3.0, 3.0, 0.0), transform, 0);
        scene.mark_supports_made_on();
        assert_eq!(
            scene.supports_on_other_resin(id),
            None,
            "supported again on clear"
        );
    }

    #[test]
    fn a_plate_put_on_another_resin_names_the_supports_made_before() {
        let mut scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(5.0))]);
        scene.set_plate_machine(0, on("grey"));
        let id = scene.objects()[0].id;
        let object = scene.get_mut(id).expect("the box");
        let transform = object.transform;
        object.supports.add(Vec3::new(2.0, 2.0, 0.0), transform, 0);
        scene.mark_supports_made_on();

        scene.set_plate_machine(0, on("clear"));
        assert_eq!(scene.supports_on_other_resin(id), Some("grey"));
    }

    #[test]
    fn a_model_without_supports_is_never_named() {
        let mut scene = scene_of_boxes(&[(Vec3::ZERO, Vec3::splat(5.0))]);
        scene.set_plate_machine(0, on("grey"));
        scene.mark_supports_made_on();
        scene.set_plate_machine(0, on("clear"));
        let id = scene.objects()[0].id;
        assert_eq!(scene.supports_on_other_resin(id), None);
    }
}
