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
use core_slicer::{ONE_SAMPLE, SliceSettings, Solid, WINDOW_LAYERS, Windows};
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

/// The middle row of the slab's layer standing on `bottom_mm`, cut and drawn as `edges` ask.
fn row_at(bottom_mm: f32, edges: EdgeSmoothing, resin: &MaterialProfile) -> Vec<u8> {
    row_of(&Solid::from(rising_slab()), bottom_mm, edges, resin, 2.5)
}

/// The row `y_mm` up the panel of `solid`'s layer standing on `bottom_mm`.
fn row_of(
    solid: &Solid,
    bottom_mm: f32,
    edges: EdgeSmoothing,
    resin: &MaterialProfile,
    y_mm: f32,
) -> Vec<u8> {
    let panel = raster_settings(&printer(), PanelOverrides::of(edges, resin));
    let samples = if panel.smooths_layer_steps() {
        STEP_SAMPLES
    } else {
        ONE_SAMPLE
    };
    let settings = SliceSettings {
        layer_height: LAYER_MM,
        samples,
    };
    let whole = solid.distinct();
    let floor_mm = whole.aabb().expect("the solid has bounds").mins.z;
    let windows = Windows::new(&whole, settings, WINDOW_LAYERS).expect("the solid slices");
    let layer = ((bottom_mm - floor_mm) / LAYER_MM).round() as usize;
    let sliced = windows
        .cut(solid, layer..layer + 1)
        .expect("the solid slices");
    let mask = ScanlineRasterizer
        .rasterize(&sliced.layers[0], &panel)
        .expect("the panel is sound")
        .runs
        .to_mask();
    let row = (y_mm / PITCH_MM) as usize * WIDTH_PX as usize;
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
fn the_steps_fade_with_the_edges_left_sharp() {
    let sharp = EdgeSmoothing {
        anti_alias: false,
        ..smoothed(true)
    };
    let faded = greys(&row_at(1.3, sharp, &resin(1.0e4)));
    assert!(
        (8..=10).contains(&faded.len()),
        "the underside still fades over about ten pixels: {faded:?}"
    );
    let top = greys(&row_at(3.5, sharp, &resin(1.0e4)));
    assert!(top.is_empty(), "a top's edge is binary: {top:?}");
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

#[test]
fn an_underside_round_a_support_is_drawn_as_one_plane_draws_it() {
    // The underside crosses 1.3 to 1.35 mm between X = 3.5 and 4 mm, pixels 70 to 80; a
    // pillar biting 0.2 mm into it stands at X = 3.7 to 3.8 mm and Y = 2.3 to 2.7 mm.
    let pillar = core_geometry::cuboid(Vec3::new(3.7, 2.3, 0.0), Vec3::new(3.8, 2.7, 1.52));
    let held = Solid {
        supports: pillar,
        ..Solid::from(rising_slab())
    };
    let near = row_of(&held, 1.3, smoothed(true), &resin(0.1), 2.5);
    let plain = row_of(&held, 1.3, smoothed(false), &resin(0.1), 2.5);
    assert_eq!(
        near[72..78],
        plain[72..78],
        "within 0.1 mm of the pillar the layer is drawn as one plane draws it"
    );
    let far = row_of(&held, 1.3, smoothed(true), &resin(0.1), 1.5);
    assert!(
        greys(&far).len() >= 8,
        "0.8 mm from it the underside still fades: {far:?}"
    );
}

#[test]
fn a_support_narrowing_upward_keeps_its_middle_plane() {
    // The upper half of a ball support narrows upward: it faces the plate, so the margin
    // that keeps an underside whole must not draw it from its widest plane.
    let tip = core_geometry::ball(Vec3::new(7.5, 2.5, 1.0), 1.0, 32, 64);
    let support = Solid {
        supports: tip,
        ..Solid::default()
    };
    let linear = resin(1.0e4);
    let stepped = row_of(&support, 1.6, smoothed(false), &linear, 2.5);
    let smooth = row_of(&support, 1.6, smoothed(true), &linear, 2.5);
    assert_eq!(
        smooth, stepped,
        "a surface facing the plate keeps the middle plane, support or not"
    );
}
