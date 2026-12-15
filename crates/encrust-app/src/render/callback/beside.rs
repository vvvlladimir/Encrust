//! The plates the overview draws beside the one in front: their outline and what stands on
//! them, in one muted colour, so the plate being edited still reads first (ADR 0497).

use std::sync::Arc;

use core_geometry::{Transform, Vec3};

use super::ViewportCallback;
use super::draws::Draws;
use crate::plate::overview::{Beside, Tag};
use crate::render::gpu::ModelDraw;
use crate::render::grid::beside_outline;
use crate::render::label::{self, Placing};
use crate::render::lod::Light;
use crate::render::vertex::{LabelVertex, ModelInstance, NOT_MARKED};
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

/// The number's line height as a share of the plate's shorter side, and the printer's.
const NUMBER_SHARE: f32 = 0.4;
const PRINTER_SHARE: f32 = 0.07;

impl ViewportCallback {
    /// The same frame with each plate's number and printer lying on it in the grid's grey.
    pub fn tagged(mut self, tags: &[Tag]) -> Self {
        for tag in tags {
            self.label.extend(tag_vertices(tag));
        }
        if !tags.is_empty() {
            self.atlas = label::atlas();
        }
        self
    }
}

/// `tag`'s number over the middle of its plate and its printer near the front edge, both
/// reading from the front.
fn tag_vertices(tag: &Tag) -> Vec<LabelVertex> {
    let build = &tag.build;
    let turn = build.front_turn();
    let (rightward, away) = (turn * Vec3::X, turn * Vec3::Y);
    let depth_mm = away.x.abs() * build.x_mm + away.y.abs() * build.y_mm;
    let side_mm = build.x_mm.min(build.y_mm);
    let middle = tag.offset + build.center();
    let colour = theme::scene().grid_major;
    let printer_mm = side_mm * PRINTER_SHARE;
    let number = Placing {
        middle: middle + away * printer_mm,
        rightward,
        away,
        height_mm: side_mm * NUMBER_SHARE,
    };
    let printer = Placing {
        middle: middle - away * (depth_mm / 2.0 - 1.5 * printer_mm),
        height_mm: printer_mm,
        ..number
    };
    let mut vertices = label::lying(&tag.number, &number, colour);
    vertices.extend(label::lying(&build.display_name(), &printer, colour));
    vertices
}

impl Draws {
    /// `object`, standing on a plate `offset` from the one in front, with its supports.
    fn beside(&mut self, object: &SceneObject, offset: Vec3, light: Option<&Light>) {
        let colour = theme::scene().beside;
        let shown = super::draws::shown(object, light);
        let placed = moved_by(object.transform, offset);
        self.models.push(ModelDraw::whole(
            Arc::clone(&shown),
            ModelInstance::new(placed, colour, NOT_MARKED).beside(),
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
                let instance = ModelInstance::new(shift, colour, NOT_MARKED).beside();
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
