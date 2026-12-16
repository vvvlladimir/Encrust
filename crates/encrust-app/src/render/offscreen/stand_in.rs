//! A lighter level the card does not hold yet is drawn as the mesh it lightens, which it
//! does hold, rather than stalling the frame that first asks for it.

use super::marks::Marks;
use super::paint::{ball, differing, paint_after};
use crate::camera::OrbitCamera;
use crate::render::gpu::ModelDraw;
use crate::render::vertex::{ModelInstance, NOT_MARKED};
use crate::ui::theme;
use core_geometry::{Mesh, Transform, Vec3};
use std::sync::Arc;

fn whole(mesh: &Arc<Mesh>) -> ModelDraw {
    ModelDraw::whole(
        Arc::clone(mesh),
        ModelInstance::new(Transform::default(), theme::scene().object, NOT_MARKED),
    )
}

fn painted(
    before: &[&[ModelDraw]],
    models: &[ModelDraw],
    stand_ins: &[(Arc<Mesh>, Arc<Mesh>)],
) -> Option<Vec<u8>> {
    let camera = OrbitCamera {
        target: Vec3::ZERO,
        distance_mm: 40.0,
        ..OrbitCamera::default()
    };
    let marks = Marks {
        stand_ins,
        ..Marks::default()
    };
    paint_after(camera, None, before, models, &[], marks)
}

#[test]
fn a_level_not_yet_on_the_card_is_drawn_as_the_model_it_lightens() {
    let model = Arc::new(ball(10.0, 48, 96));
    let level = Arc::new(ball(10.0, 6, 12));
    let Some(as_itself) = painted(&[], &[whole(&model)], &[]) else {
        return;
    };
    let coarse = painted(&[], &[whole(&level)], &[]).expect("the adapter drew once");
    assert!(
        differing(&as_itself, &coarse) > 0,
        "the level is coarse enough to tell from the model"
    );
    let on_card = [whole(&model)];
    let pair = [(Arc::clone(&level), Arc::clone(&model))];
    let first = painted(&[&on_card], &[whole(&level)], &pair).expect("the adapter drew once");
    assert_eq!(differing(&as_itself, &first), 0);
}
