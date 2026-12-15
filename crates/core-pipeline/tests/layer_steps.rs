//! A step between layers dimmed where the surface faces the film, from the resin's edge
//! settings to the mask (ADR 0494).
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::path::Path;

use core_geometry::{Mesh, Quat, Transform, Vec3, transform_mesh};
use core_pipeline::{PanelOverrides, raster_settings};
use core_raster::{Rasterizer, STEP_SAMPLES, ScanlineRasterizer};
use core_slicer::{ONE_SAMPLE, SliceSettings, WINDOW_LAYERS, Windows};
use printer_profiles::{EdgeSmoothing, MaterialProfile, PrinterProfile};

const LAYER_MM: f32 = 0.05;
const PITCH_MM: f32 = 0.05;
/// The slope of the slab, rise over run: a step `LAYER_MM` high runs 0.5 mm, ten pixels.
const SLOPE: f32 = 0.1;
const WIDTH_PX: u32 = 300;

/// A 15 x 5 mm panel at 0.05 mm a pixel.
fn printer() -> PrinterProfile {
    let toml = r#"
name = "Steps"
manufacturer = "Test"

[display]
width_px = 300
height_px = 100
width_mm = 15.0
height_mm = 5.0

[build_volume]
x = 15.0
y = 5.0
z = 10.0
"#;
    PrinterProfile::from_toml_str(toml, Path::new("inline.toml"))
        .expect("the inline profile is valid")
}

/// A slab 2 mm thick rising along X at `SLOPE`, its underside 1 mm over the plate at X = 0:
/// that underside faces the film, its top the plate.
fn rising_slab() -> Mesh {
    let slab = core_geometry::cuboid(Vec3::new(0.0, 0.5, 0.0), Vec3::new(12.0, 4.5, 2.0));
    let turn = Quat::from_rotation_y(-SLOPE.atan());
    transform_mesh(
        &slab,
        Transform::from_scale_rotation_translation(Vec3::ONE, turn, Vec3::new(0.5, 0.0, 1.0)),
    )
}

fn resin(penetration_depth_mm: f32) -> MaterialProfile {
    MaterialProfile {
        penetration_depth_mm: Some(penetration_depth_mm),
        ..MaterialProfile::default()
    }
}

/// The middle row of the layer standing on `bottom_mm`, cut and drawn as `edges` ask.
fn row_at(bottom_mm: f32, edges: EdgeSmoothing, resin: &MaterialProfile) -> Vec<u8> {
    let panel = raster_settings(&printer(), PanelOverrides::of(edges, resin));
    let samples = if panel.smooths_layer_steps() {
        STEP_SAMPLES
    } else {
        ONE_SAMPLE
    };
    let slab = rising_slab();
    let settings = SliceSettings {
        layer_height: LAYER_MM,
        samples,
    };
    let windows = Windows::new(&slab, settings, WINDOW_LAYERS).expect("the slab slices");
    let layer = ((bottom_mm - 1.0) / LAYER_MM).round() as usize;
    let sliced = windows
        .cut(&slab, layer..layer + 1)
        .expect("the slab slices");
    let mask = ScanlineRasterizer
        .rasterize(&sliced.layers[0], &panel)
        .expect("the panel is sound")
        .runs
        .to_mask();
    let row = (2.5 / PITCH_MM) as usize * WIDTH_PX as usize;
    mask.pixels()[row..row + WIDTH_PX as usize].to_vec()
}

fn smoothed(on: bool) -> EdgeSmoothing {
    EdgeSmoothing {
        smooth_layer_steps: on,
        ..EdgeSmoothing::default()
    }
}

/// The edge greys of `row` past its first 2 mm, clear of the slab's leaning end.
fn greys(row: &[u8]) -> Vec<u8> {
    let past_end = (2.0 / PITCH_MM) as usize;
    row[past_end..]
        .iter()
        .copied()
        .filter(|&p| p != 0 && p != 255)
        .collect()
}

/// The share of full exposure curing `filled` of a layer on the film side, light of every
/// layer after it included: `(q^(1 - f) - q) / (1 - q)`, `q = exp(-h / Dp)`.
fn dose(filled: f32, penetration_depth_mm: f32) -> f32 {
    let passed = (-LAYER_MM / penetration_depth_mm).exp();
    (passed.powf(1.0 - filled) - passed) / (1.0 - passed)
}

#[test]
fn an_underside_fades_over_the_run_of_one_step() {
    let linear = resin(1.0e4);
    let stepped = greys(&row_at(1.3, smoothed(false), &linear));
    let faded = greys(&row_at(1.3, smoothed(true), &linear));
    assert!(
        stepped.len() <= 1,
        "one plane leaves one edge pixel at most: {stepped:?}"
    );
    // A 0.05 mm step at a slope of 0.1 runs 0.5 mm, ten pixels; five planes fill it in fifths.
    assert!(
        (8..=10).contains(&faded.len()),
        "the step fades over about ten pixels: {faded:?}"
    );
    assert!(
        faded.windows(2).all(|pair| pair[0] >= pair[1]),
        "the underside rises along X, so the grey falls: {faded:?}"
    );
}

#[test]
fn an_underside_takes_the_greys_the_working_curve_asks() {
    let depth_mm = 0.1;
    let faded = greys(&row_at(1.3, smoothed(true), &resin(depth_mm)));
    let rungs: Vec<u8> = (1..5)
        .map(|fifth| (255.0 * dose(fifth as f32 / 5.0, depth_mm)).round() as u8)
        .collect();
    assert!(
        faded
            .iter()
            .all(|grey| rungs.iter().any(|rung| rung.abs_diff(*grey) <= 1)),
        "every grey is a fifth of the layer on the working curve, {rungs:?}: {faded:?}"
    );
}

#[test]
fn a_top_facing_the_plate_keeps_its_steps() {
    // The top rises from 3 mm; its layers face the plate, where a dim pixel cannot cure
    // against the layer under it.
    let linear = resin(1.0e4);
    let faded = greys(&row_at(3.5, smoothed(true), &linear));
    assert!(
        faded.len() <= 1,
        "a top keeps the middle plane, one edge pixel at most: {faded:?}"
    );
}
