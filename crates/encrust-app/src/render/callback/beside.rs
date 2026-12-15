//! The plates the overview draws beside the one in front: their outline and what stands on
//! them, in one muted colour, so the plate being edited still reads first (ADR 0496).

use std::sync::Arc;

use core_geometry::{Transform, Vec3};

use super::ViewportCallback;
use super::draws::Draws;
use crate::plate::overview::Beside;
use crate::render::gpu::ModelDraw;
use crate::render::grid::beside_outline;
use crate::render::lod::Light;
use crate::render::vertex::{ModelInstance, NOT_MARKED};
use crate::scene::{Scene, SceneObject};
use crate::ui::theme;

impl ViewportCallback {
    /// The same frame with `beside` drawn round the plate in front.
    pub fn beside(mut self, scene: &Scene, beside: &[Beside], light: Option<&Light>) -> Self {
        let mut draws = Draws::default();
        for plate in beside {
            self.lines
                .thin
                .extend(beside_outline(&plate.build, plate.offset));
            for object in scene.printable(plate.plate) {
                draws.beside(object, plate.offset, light);
            }
        }
        self.models.extend(draws.models);
        self.solids.extend(draws.solids);
        self
    }
}

impl Draws {
    /// `object`, standing on a plate `offset` from the one in front, with its supports.
    fn beside(&mut self, object: &SceneObject, offset: Vec3, light: Option<&Light>) {
        let colour = theme::scene().beside;
        let shown = super::draws::shown(object, light);
        let placed = moved_by(object.transform, offset);
        self.models.push(ModelDraw::whole(
            Arc::clone(&shown),
            ModelInstance::new(placed, colour, NOT_MARKED),
        ));
        if object.summary.is_sound() {
            self.solids.push(ModelDraw::whole(
                shown,
                ModelInstance::new(placed, theme::scene().section_cap, NOT_MARKED),
            ));
        }
        let shift = moved_by(object.supports.drawn_shift(object.transform), offset);
        let raft = object.raft_shown();
        for shaded in object.supports.drawn().iter().chain(raft) {
            if !shaded.mesh.is_empty() {
                let instance = ModelInstance::new(shift, colour, NOT_MARKED);
                self.models.push(ModelDraw::smooth(shaded, instance));
            }
        }
    }
}

/// `transform`, then `offset` along the plate.
fn moved_by(transform: Transform, offset: Vec3) -> Transform {
    Transform {
        translation: transform.translation + offset,
        ..transform
    }
}
