//! The plates the overview draws beside the one in front, each marked by its own volume.

use super::*;
use crate::camera::OrbitCamera;
use crate::plate::overview::Beside;
use crate::render::vertex::{ModelInstance, NOT_MARKED};

#[test]
fn a_model_beside_is_marked_against_its_own_plates_volume() {
    let mut scene = a_closed_box();
    let id = scene.objects()[0].id;
    scene.add_plate();
    scene.move_to_plate(id, 1);
    scene.show_plate(0);
    let front = BuildPlate::default();
    let build = BuildPlate {
        x_mm: 100.0,
        y_mm: 60.0,
        z_mm: 80.0,
        ..BuildPlate::default()
    };
    let offset = Vec3::new(300.0, 0.0, 0.0);
    let beside = [Beside {
        plate: 1,
        offset,
        build: build.clone(),
    }];

    let frame = ViewportCallback::new(
        &scene,
        &front,
        &OrbitCamera::framing_plate(&front),
        ViewOptions::default(),
        Shading::default(),
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0)),
    )
    .beside(&scene, &beside, None);

    let (low, high) = build.usable_area();
    assert_eq!(
        frame.beside_volumes[0].low[..3],
        (offset + low.extend(0.0)).to_array(),
        "its volume stands where the plate is laid"
    );
    assert_eq!(
        frame.beside_volumes[0].high,
        (offset + high.extend(80.0)).extend(1.0).to_array(),
        "up to its printer's height, marked"
    );
    let placed = Transform {
        translation: scene.objects()[0].transform.translation + offset,
        ..scene.objects()[0].transform
    };
    let expected = ModelInstance::new(placed, theme::scene().beside, NOT_MARKED).beside(0);
    assert!(
        (frame.models.iter())
            .any(|draw| bytemuck::bytes_of(&draw.instance) == bytemuck::bytes_of(&expected)),
        "the model is held to the first volume beside"
    );
}

#[test]
fn a_cut_is_capped_over_the_plates_beside_too() {
    let scene = a_closed_box();
    let front = BuildPlate::default();
    let build = BuildPlate {
        x_mm: 100.0,
        y_mm: 60.0,
        ..BuildPlate::default()
    };
    let offset = Vec3::new(400.0, 300.0, 0.0);
    let beside = [Beside {
        plate: 1,
        offset,
        build,
    }];

    let frame = ViewportCallback::new(
        &scene,
        &front,
        &OrbitCamera::framing_plate(&front),
        ViewOptions::default(),
        Shading {
            section_mm: Some(5.0),
            ..Shading::default()
        },
        egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(100.0, 100.0)),
    )
    .beside(&scene, &beside, None);

    let reach = |axis: usize| {
        (frame.cap.iter())
            .map(|corner| corner.position[axis])
            .fold(f32::MIN, f32::max)
    };
    assert!(
        reach(0) >= 500.0,
        "the cap reaches x = 500 mm, got {}",
        reach(0)
    );
    assert!(
        reach(1) >= 360.0,
        "the cap reaches y = 360 mm, got {}",
        reach(1)
    );
    assert!(
        frame.bottom_cap.is_empty(),
        "no cut from below, no cap for it"
    );
}
