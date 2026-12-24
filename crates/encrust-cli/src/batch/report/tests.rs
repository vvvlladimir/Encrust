use super::*;

/// A model whose file was written, whose masks cure `resin_mm3`.
fn reported(name: &str, status: Status, resin_mm3: f32) -> ModelReport {
    ModelReport {
        part: PartReport::named(Path::new(name)),
        output: Some(name.to_owned()),
        status,
        error: None,
        seconds: 0.5,
        slicing: Some(Slicing {
            layers: 10,
            layer_height_mm: 0.05,
            trapped_pockets: 0,
            trapped_mm3: 0.0,
            trapped: Vec::new(),
            open_contours: 0,
            fit_drift_mm: 0.0,
            hole_drift_mm: 0.0,
            cautions: Vec::new(),
        }),
        cured: Some(Cured {
            resin_mm3,
            hardest_pull_layer: None,
            hardest_pull_disc_mm: None,
            widest_step_layer: None,
            widest_step_mm2: None,
            islands: 0,
            levers: 0,
            peels: 0,
            suction_cups: 0,
            thin: 0,
            islands_removed: 0,
            islands_removed_layers: 0,
            likely_fails_layer: None,
            risks: Vec::new(),
            clipped_layers: None,
        }),
    }
}

#[test]
fn the_batch_total_leaves_out_a_model_that_would_not_print() {
    let summary = Summary::of(
        Path::new("in"),
        Path::new("out"),
        vec![
            reported("small.stl", Status::Ok, 1_000.0),
            reported("too-big.stl", Status::Unclean, 600_000.0),
        ],
    );

    assert!(
        (summary.resin_mm3 - 1_000.0).abs() < 1.0e-3,
        "a model clipped by the panel does not spend its resin: {}",
        summary.resin_mm3
    );
    assert!(
        summary
            .line(Path::new("out/batch.json"))
            .contains("1.0 ml of resin over the 1 that would print"),
        "{}",
        summary.line(Path::new("out/batch.json"))
    );
}

#[test]
fn a_part_left_floating_over_a_removed_island_is_counted_as_one() {
    use core_analysis::cure;
    use core_raster::{Grey, LayerRuns, PixelPitch, RasterSettings, Shading};
    use core_slicer::LayerPlan;

    let pitch = PixelPitch { x: 1.0, y: 1.0 };
    let speck = || {
        let mut builder = LayerRuns::builder(100, 100);
        builder.pad_to(50 * 100 + 50);
        builder.push(4, 255);
        cure(&builder.finish(), pitch)
    };
    let mut base = LayerRuns::builder(100, 100);
    base.push(3, 255);
    let mut measured = Measured::new(0).removing_islands();
    let _ = measured.push(cure(&base.finish(), pitch), 0.05);
    let _ = measured.push(speck(), 0.05);
    let _ = measured.push(speck(), 0.05);

    let panel = RasterSettings {
        width_px: 100,
        height_px: 100,
        pitch,
        mirror_x: false,
        mirror_y: false,
        shading: Shading::default(),
        grey: Grey::default(),
        blur_px: 0,
    };
    let plan = LayerPlan::of_count(0.05, 3);
    let cured = Cured::of(
        &measured,
        Frame {
            panel: &panel,
            plan: &plan,
        },
    );
    assert_eq!(cured.islands_removed, 1, "the speck over nothing goes");
    assert_eq!(
        cured.islands, 1,
        "what stood on it floats and fails the print as the island would"
    );
}

#[test]
fn a_model_sliced_in_milliseconds_is_timed_in_them() {
    assert_eq!(took(0.017), "17 ms", "a column of 0.0 s says nothing");
    assert_eq!(took(1.0), "1.0 s");
    assert_eq!(took(123.45), "123.5 s");
}
