use core_analysis::RiskKind;
use core_geometry::{Mesh, Vec2, Vec3, cuboid};
use core_pipeline::fold_group;
use core_raster::{Grey, PixelPitch, Shading};
use core_slicer::{ONE_SAMPLE, SliceSettings, WINDOW_LAYERS};
use printer_profiles::Compensation;

use super::*;
use crate::job::{MeasureJob, MeasureOutcome};
use crate::preview::tests::{preview_of, preview_with_stack, settings};

/// The box from `min` to `max` and, beside it, the one from `beside_min` to `beside_max`.
fn two_boxes([min, max]: [Vec3; 2], [beside_min, beside_max]: [Vec3; 2]) -> Mesh {
    let mut mesh = cuboid(min, max);
    mesh.append(&cuboid(beside_min, beside_max));
    mesh
}

/// BUG: Support every island took the island back to the plate through the machine's
/// mirrors rather than the picture's, so every island landed across the plate.
#[test]
fn an_island_measured_on_a_mirrored_panel_is_found_where_it_stands() {
    // The second off the panel's middle on both axes, so a flip on either shows.
    let mesh = two_boxes(
        [Vec3::ZERO, Vec3::new(1.0, 1.0, 2.0)],
        [Vec3::new(2.0, 2.6, 1.0), Vec3::new(3.0, 3.6, 2.0)],
    );
    let slicing = SliceSettings {
        layer_height: 0.1,
        samples: ONE_SAMPLE,
    };
    let windows = Windows::new(&mesh, slicing, WINDOW_LAYERS).expect("two boxes slice");
    let settings = RasterSettings {
        width_px: 200,
        height_px: 200,
        pitch: PixelPitch { x: 0.02, y: 0.02 },
        mirror_x: true,
        mirror_y: false,
        shading: Shading::Coverage,
        grey: Grey::default(),
        blur_px: 0,
    };
    let mut job = MeasureJob::spawn(
        Arc::new(mesh.into()),
        windows,
        as_seen(&settings),
        (Tolerance::default(), Measured::new(1)),
        2,
    );
    let measured = loop {
        match job.poll() {
            Some(MeasureOutcome::Measured(measured)) => break measured,
            Some(other) => panic!("two boxes measure: {other:?}"),
            None => std::thread::sleep(std::time::Duration::from_millis(1)),
        }
    };
    let island = measured
        .risks()
        .into_iter()
        .find(|risk| matches!(risk.kind, RiskKind::Island { .. }))
        .expect("the box standing on nothing is an island");
    let found = on_plate(&settings, island.at_mm);
    assert!(
        (found - Vec2::new(2.5, 3.1)).length() < 0.05,
        "the floating box is centred at (2.5, 3.1), found {found}"
    );
}

/// A resin that moves every kind of layer by its own amount, the first being the bottom.
fn moving_walls() -> Fold {
    Fold {
        tolerance: Tolerance {
            compensation: Compensation {
                tolerance_on: true,
                bottom_tolerance_on: true,
                outer_offset_mm: 0.5,
                bottom_outer_offset_mm: -0.5,
                parity_offset_mm: 0.3,
                ..Compensation::default()
            },
            bottom_layers: 1,
        },
        ..Fold::default()
    }
}

#[test]
fn the_picture_moves_the_walls_as_the_written_layer_does() {
    let mut preview = preview_with_stack(4);
    preview.fold = moving_walls();
    let seen = as_seen(&settings());
    let stack = preview.source.as_ref().expect("a stack was cut");
    let sliced = stack
        .windows
        .cut(stack.solid.as_ref(), 0..4)
        .expect("a box slices");
    let written = fold_group(
        &sliced.layers,
        &seen,
        stack.windows.plan(),
        &preview.fold.tolerance,
        &mut Measured::new(1),
    )
    .expect("a box rasterises");

    for (index, layer) in written.iter().enumerate() {
        preview.set_layer(index);
        let shown = preview.full(&settings()).expect("the stack has layers");
        assert!(
            shown.runs.runs() == layer.runs.runs(),
            "layer {index} is drawn as it is written"
        );
    }
}

#[test]
fn an_island_is_read_against_the_moved_walls_of_the_layer_below() {
    // The bottom block takes half a millimetre off each side, which leaves nothing of a post
    // 0.8 mm wide: the layer over it, grown by 0.8 mm a side, starts the post in mid-air.
    let mut preview = preview_of(two_boxes(
        [Vec3::ZERO, Vec3::new(4.0, 4.0, 2.0)],
        [Vec3::new(8.0, 2.0, 0.0), Vec3::new(8.8, 2.8, 2.0)],
    ));
    preview.fold = moving_walls();
    let mut island_pixels = |layer: usize| {
        preview.set_layer(layer);
        let shown = preview.full(&settings()).expect("the stack has layers");
        let islands = shown.islands.to_mask();
        islands.pixels().iter().filter(|&&grey| grey > 0).count()
    };
    assert_eq!(island_pixels(0), 0, "the plate holds the first layer");
    // A 2.4 mm square less four corners bevelled 0.8 mm is 4.48 mm^2: 112 pixels of 0.2 mm,
    // and up to 16 more the four bevels cut through.
    let found = island_pixels(1);
    assert!((112..=128).contains(&found), "got {found}");
    assert_eq!(island_pixels(2), 0, "it then stands on itself");
}

/// BUG: inside the bottom block, which the plate holds whole, a post the offsets take off one
/// layer and leave on the next was painted as an island that Check never names.
#[test]
fn the_picture_paints_no_island_inside_the_bottom_block() {
    let mut preview = preview_of(two_boxes(
        [Vec3::ZERO, Vec3::new(4.0, 4.0, 2.0)],
        [Vec3::new(8.0, 2.0, 0.0), Vec3::new(8.8, 2.8, 2.0)],
    ));
    preview.fold = moving_walls();
    // Off a post 0.8 mm wide the bottom block takes 0.5 mm a side, and 0.2 mm on even layers.
    for (bottom_layers, painted) in [(4, false), (1, true)] {
        preview.fold.held_layers = bottom_layers;
        preview.fold.tolerance.bottom_layers = bottom_layers as u32;
        preview.set_layer(1);
        let shown = preview.full(&settings()).expect("the stack has layers");
        let islands = shown.islands.to_mask();
        assert_eq!(
            islands.pixels().iter().any(|&grey| grey > 0),
            painted,
            "{bottom_layers} bottom layers"
        );
    }
}

#[test]
fn a_change_of_tolerance_draws_the_layer_again() {
    let ctx = egui::Context::default();
    let mut preview = preview_with_stack(4);
    let still = preview
        .texture(&ctx, &settings())
        .expect("the stack has layers");
    preview.fold = moving_walls();
    let moved = preview
        .texture(&ctx, &settings())
        .expect("the stack has layers");
    assert_ne!(still.id(), moved.id(), "the walls moved");

    preview.fold.tolerance.compensation.bottom_tolerance_on = false;
    let switched = preview
        .texture(&ctx, &settings())
        .expect("the stack has layers");
    assert_ne!(moved.id(), switched.id(), "the switch counts too");
}

#[test]
fn the_area_of_a_layer_follows_its_moved_walls() {
    let mut preview = preview_with_stack(4);
    let area = |preview: &Preview| preview.layer_area_mm2().expect("the window is cut");
    assert!((area(&preview) - 16.0).abs() < 1e-3, "a 4 mm square");

    preview.fold = moving_walls();
    let moved = area(&preview);
    assert!(
        (moved - 9.0).abs() < 1e-2,
        "half a millimetre off each side leaves 9 mm^2, got {moved}"
    );
}
