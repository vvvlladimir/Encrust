//! A model out of the view is left out of the scene pass without a pixel changing, and one
//! reaching into it from beyond the edge is still drawn.

use super::marks::Marks;
use super::paint::{ball, differing, paint};
use crate::camera::OrbitCamera;
use crate::render::gpu::ModelDraw;
use crate::render::vertex::{ModelInstance, NOT_MARKED};
use crate::ui::theme;
use core_geometry::{Mesh, Transform, Vec3};
use std::sync::Arc;

fn camera() -> OrbitCamera {
    OrbitCamera {
        target: Vec3::ZERO,
        distance_mm: 100.0,
        ..OrbitCamera::default()
    }
}

fn at(mesh: &Arc<Mesh>, x_mm: f32) -> ModelDraw {
    ModelDraw::whole(
        Arc::clone(mesh),
        ModelInstance::new(
            Transform::from_translation(Vec3::new(x_mm, 0.0, 0.0)),
            theme::scene().object,
            NOT_MARKED,
        ),
    )
}

fn painted(models: &[ModelDraw]) -> Option<Vec<u8>> {
    paint(camera(), None, models, &[], Marks::default())
}

#[test]
fn a_model_out_of_the_view_changes_no_pixel() {
    let mesh = Arc::new(ball(10.0, 24, 48));
    let Some(alone) = painted(&[at(&mesh, 0.0)]) else {
        return;
    };
    let beside = painted(&[at(&mesh, 0.0), at(&mesh, 5_000.0)]).expect("the adapter drew once");
    assert_eq!(differing(&alone, &beside), 0);
}

#[test]
fn a_model_reaching_in_from_beyond_the_edge_is_drawn() {
    let empty = Arc::new(Mesh::default());
    let Some(nothing) = painted(&[at(&empty, 0.0)]) else {
        return;
    };
    // A ball of 400 mm whose middle stands well out of the view, its side across the edge.
    let mesh = Arc::new(ball(400.0, 48, 96));
    let edge = painted(&[at(&mesh, 450.0)]).expect("the adapter drew once");
    assert!(
        differing(&nothing, &edge) > 0,
        "the ball's side paints the frame"
    );
}
