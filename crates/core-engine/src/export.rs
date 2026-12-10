//! The plate as a model file holds it: each model where it stands, its holes drilled, and the
//! supports under it, at the size it was modelled (ADR 0484).

use core_geometry::Mesh;
use rayon::prelude::*;

use crate::bake::{drilled_body, in_plate, raft_drilled};
use crate::plate::Model;

/// One model ready to be written out, in plate millimetres.
#[derive(Debug, Clone)]
pub struct ExportedModel {
    /// Its body as it prints: the shell of a hollow, drain holes and channels taken out.
    pub body: Mesh,
    /// Its support trees and raft; empty when they were left out.
    pub supports: Mesh,
    /// Its drain holes could not be cut exactly, so `body` is whole where they would be.
    pub holes_left_out: bool,
}

/// Every model of `models` as a file holds it, with its supports or without. No shrinkage is
/// applied: that belongs to one printer and resin, and the file is the model as designed.
pub fn export_models(models: &[Model], with_supports: bool) -> Vec<ExportedModel> {
    models
        .par_iter()
        .map(|model| exported(model, with_supports))
        .collect()
}

fn exported(model: &Model, with_supports: bool) -> ExportedModel {
    let drilled = drilled_body(model);
    let body = drilled.as_deref().unwrap_or(&model.mesh);
    let mut supports = Mesh::default();
    if with_supports {
        for tree in &model.supports {
            supports.append(tree);
        }
        if let Some(raft) = &model.raft {
            let cuts = (model.cuts.as_ref()).filter(|_| drilled.is_some());
            let cuts = cuts.map(|cuts| in_plate(cuts, model.transform));
            supports.append(&raft_drilled(raft, cuts.as_ref()));
        }
    }
    ExportedModel {
        body: in_plate(body, model.transform),
        supports,
        holes_left_out: model.cuts.is_some() && drilled.is_none(),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use core_geometry::{Scalar, Transform, Vec3, cuboid, signed_volume};
    use core_volume::{DrainHole, HoleKind, HoleShape, drill};

    use super::*;

    const TOLERANCE: Scalar = 1e-3;

    fn cube_at(translation: Vec3) -> Model {
        let transform = Transform {
            translation,
            ..Transform::default()
        };
        Model::placed(Arc::new(cuboid(Vec3::ZERO, Vec3::splat(10.0))), transform)
    }

    fn with_support(mut model: Model) -> Model {
        let post = cuboid(Vec3::new(4.0, 4.0, 0.0), Vec3::new(6.0, 6.0, 5.0));
        model.supports.push(Arc::new(post));
        model
    }

    #[test]
    fn a_model_is_written_where_it_stands() {
        let [model] = export_models(&[cube_at(Vec3::new(20.0, 30.0, 5.0))], true)
            .try_into()
            .expect("one model in, one out");
        let bounds = model.body.aabb().expect("a cube has a box");
        assert!(
            (bounds.mins - Vec3::new(20.0, 30.0, 5.0)).length() < TOLERANCE,
            "the cube starts at (20, 30, 5), got {}",
            bounds.mins
        );
        assert!(model.supports.is_empty());
        assert!(!model.holes_left_out);
    }

    #[test]
    fn supports_come_with_the_model_only_when_asked() {
        let models = [with_support(cube_at(Vec3::new(0.0, 0.0, 5.0)))];
        let with = &export_models(&models, true)[0];
        let without = &export_models(&models, false)[0];
        let post = signed_volume(&with.supports);
        assert!(
            (post - 20.0).abs() < TOLERANCE,
            "a 2 × 2 × 5 mm post holds 20 mm³, got {post}"
        );
        assert!(without.supports.is_empty());
    }

    /// The 10 mm cube at the origin with a square bore 2 mm a side straight down through its
    /// middle, reaching 2 mm under it.
    fn bored_cube() -> Model {
        let mut model = cube_at(Vec3::ZERO);
        let hole = DrainHole {
            at: Vec3::new(5.0, 5.0, 10.0),
            axis: Vec3::NEG_Z,
            diameter_mm: 2.0 * std::f32::consts::SQRT_2,
            depth_mm: 12.0,
            taper: 1.0,
            lift_mm: 0.0,
            shape: HoleShape::Polygon { sides: 4 },
            turn_deg: 45.0,
            kind: HoleKind::Drain,
        };
        let cuts = drill(&[hole], &[]).expect("the hole drills");
        model.cuts = Some(Arc::new(cuts));
        model
    }

    #[test]
    fn a_drain_hole_is_cut_out_of_the_body() {
        let [exported] = export_models(&[bored_cube()], true)
            .try_into()
            .expect("one model in, one out");
        let volume = signed_volume(&exported.body);
        assert!(
            (volume - 960.0).abs() < 0.1,
            "a 10 mm cube with a 2 × 2 mm hole through it holds 960 mm³, got {volume}"
        );
        assert!(!exported.holes_left_out);
    }

    #[test]
    fn the_bore_goes_on_through_the_raft() {
        let mut model = bored_cube();
        model.raft = Some(Arc::new(cuboid(
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(10.0, 10.0, 0.0),
        )));
        let [exported] = export_models(&[model], true)
            .try_into()
            .expect("one model in, one out");
        let volume = signed_volume(&exported.supports);
        assert!(
            (volume - 96.0).abs() < 0.1,
            "a 10 × 10 × 1 mm raft with a 2 × 2 mm hole through it holds 96 mm³, got {volume}"
        );
    }
}
