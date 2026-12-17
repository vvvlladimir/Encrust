//! The plates the overview draws beside the one in front: their outline and what stands on
//! them, in one muted colour, so the plate being edited still reads first (ADR 0498).

use std::sync::Arc;

use core_geometry::{Transform, Vec3};

use super::draws::Draws;
use super::{ViewportCallback, supports};
use crate::plate::overview::{Beside, Tag};
use crate::render::gpu::{ModelDraw, PlateBox};
use crate::render::grid::beside_outline;
use crate::render::label::{self, Placing};
use crate::render::lod::Light;
use crate::render::vertex::{LabelVertex, ModelInstance, NOT_MARKED};
use crate::scene::{Scene, SceneObject};
use crate::ui::theme;
use crate::workspace::SupportsView;

impl ViewportCallback {
    /// The same frame with `beside` drawn round the plate in front, what stands on each
    /// marked where it stands past that plate's own build volume.
    pub fn beside(mut self, scene: &Scene, beside: &[Beside], light: Option<&Light>) -> Self {
        let mut draws = Draws::default();
        for (index, plate) in beside.iter().enumerate() {
            self.lines
                .thin
                .extend(beside_outline(&plate.build, plate.offset));
            self.beside_volumes.push(build_volume(plate));
            for object in scene.printable(plate.plate) {
                draws.beside(object, (index, plate.offset), light, self.supports);
            }
        }
        self.models.extend(draws.models);
        self.solids.extend(draws.solids);
        let needles = supports::cut_between(draws.needles, self.bottom_cut_mm, self.section_mm);
        self.lines.thin.extend(needles);
        // The cut is capped over every plate, so a model beside it is filled where it is cut.
        for plate in beside {
            let bounds = plate.bounds();
            let area = (bounds.mins.truncate(), bounds.maxs.truncate());
            self.cap = super::cap_over(&self.cap, area);
            self.bottom_cap = super::cap_over(&self.bottom_cap, area);
        }
        self
    }
}

/// `plate`'s build volume less its inset, where it stands beside the plate in front.
fn build_volume(plate: &Beside) -> PlateBox {
    let [low, high] = super::volume_of(&plate.build).map(|corner| plate.offset + corner);
    PlateBox {
        low: low.extend(0.0).to_array(),
        high: high.extend(1.0).to_array(),
    }
}

/// The number's line height as a share of the plate's shorter side, and the printer's and
/// resin's.
const NUMBER_SHARE: f32 = 0.4;
const PRINTER_SHARE: f32 = 0.07;

/// Where the lowest line stands from the front edge, and each line above it, in lines.
const FRONT_LINE: f32 = 1.5;
const LINE_PITCH: f32 = 1.4;

impl ViewportCallback {
    /// The same frame with each plate's number, printer and resin lying on it in the grid's grey.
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

/// `tag`'s number over the middle of its plate, its printer near the front edge and its resin
/// under that, all reading from the front.
fn tag_vertices(tag: &Tag) -> Vec<LabelVertex> {
    let build = &tag.build;
    let turn = build.front_turn();
    let (rightward, away) = (turn * Vec3::X, turn * Vec3::Y);
    let depth_mm = away.x.abs() * build.x_mm + away.y.abs() * build.y_mm;
    let side_mm = build.x_mm.min(build.y_mm);
    let middle = tag.offset + build.center();
    let colour = theme::scene().grid_major;
    let line_mm = side_mm * PRINTER_SHARE;
    let number = Placing {
        middle: middle + away * line_mm,
        rightward,
        away,
        height_mm: side_mm * NUMBER_SHARE,
    };
    let line = |from_front: f32| Placing {
        middle: middle - away * (depth_mm / 2.0 - from_front * line_mm),
        height_mm: line_mm,
        ..number
    };
    let mut vertices = label::lying(&tag.number, &number, colour);
    let printer_at = FRONT_LINE + tag.resin.as_ref().map_or(0.0, |_| LINE_PITCH);
    vertices.extend(label::lying(
        &build.display_name(),
        &line(printer_at),
        colour,
    ));
    if let Some(resin) = &tag.resin {
        vertices.extend(label::lying(resin, &line(FRONT_LINE), colour));
    }
    vertices
}

impl Draws {
    /// `object`, standing on the plate beside `index` of the frame's, `offset` from the one
    /// in front, with its supports as `supports` draws them.
    fn beside(
        &mut self,
        object: &SceneObject,
        (index, offset): (usize, Vec3),
        light: Option<&Light>,
        view: SupportsView,
    ) {
        let colour = theme::scene().beside;
        let shown = super::draws::shown(object, light);
        let placed = moved_by(object.transform, offset);
        self.models.push(ModelDraw::whole(
            Arc::clone(&shown),
            ModelInstance::new(placed, colour, NOT_MARKED).beside(index),
        ));
        if object.summary.is_sound() {
            self.solid(shown, placed);
        }
        let shift = moved_by(object.supports.drawn_shift(object.transform), offset);
        for (_, shaded) in supports::meshes(object, view) {
            let instance = ModelInstance::new(shift, colour, NOT_MARKED).beside(index);
            self.models.push(ModelDraw::smooth(shaded, instance));
            self.solid(Arc::clone(&shaded.mesh), shift);
        }
        let needles = supports::needles(object, view, shift, |_| true, |_| colour);
        self.needles.extend(needles);
    }
}

/// `transform`, then `offset` along the plate.
fn moved_by(transform: Transform, offset: Vec3) -> Transform {
    Transform {
        translation: transform.translation + offset,
        ..transform
    }
}
