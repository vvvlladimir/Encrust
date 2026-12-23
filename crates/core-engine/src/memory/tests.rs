use core_geometry::{Vec2, cuboid};
use core_raster::{Grey, Shading};
use core_slicer::{ONE_SAMPLE, Repeated, SliceSettings};

use super::*;

/// A panel of 0.1 mm pixels.
fn panel() -> RasterSettings {
    RasterSettings {
        width_px: 200,
        height_px: 200,
        pitch: PixelPitch { x: 0.1, y: 0.1 },
        mirror_x: false,
        mirror_y: false,
        shading: Shading::Coverage,
        grey: Grey::default(),
        blur_px: 0,
    }
}

/// A box 4 mm square and 2 mm high.
fn block() -> Mesh {
    cuboid(Vec3::ZERO, Vec3::new(4.0, 4.0, 2.0))
}

/// What the layers of `solid` meet, cut in 20 layers of 0.1 mm, `window` at a time.
fn most(solid: &Solid, window: usize) -> Met {
    let settings = SliceSettings {
        layer_height: 0.1,
        samples: ONE_SAMPLE,
    };
    let windows = Windows::new(&solid.distinct(), settings, window).expect("a box slices");
    assert_eq!(windows.layer_count(), 20, "2 mm in layers of 0.1");
    let mut profile = Profile::over(&windows);
    profile.add(&solid.mesh, 1.0, 1.0, &panel());
    for repeated in &solid.repeated {
        let copies = repeated.offsets_mm.len() as f64 + 1.0;
        profile.add(&repeated.mesh, copies, copies, &panel());
    }
    profile.most(&windows)
}

#[test]
fn a_box_is_met_by_its_eight_side_faces_and_its_perimeter() {
    let met = most(&block().into(), 5);
    assert!((met.cut - 40.0).abs() < 1e-9, "8 faces x 5 planes: {met:?}");
    // 16 mm of perimeter at 0.1 mm a pixel.
    assert!((met.edge_px - 160.0).abs() < 0.01, "160 px: {met:?}");
}

#[test]
fn copies_are_drawn_each_and_cut_once() {
    let solid = Solid {
        repeated: vec![Repeated {
            mesh: block(),
            offsets_mm: vec![Vec2::new(5.0, 0.0), Vec2::new(10.0, 0.0)],
        }],
        ..Solid::default()
    };
    let met = most(&solid, 5);
    assert!((met.cut - 40.0).abs() < 1e-9, "one body cut: {met:?}");
    assert!((met.kept - 120.0).abs() < 1e-9, "three kept: {met:?}");
    assert!((met.edge_px - 480.0).abs() < 0.03, "three drawn: {met:?}");
}

const DEMAND: Demand = Demand {
    cutting: 100,
    contours: 50,
    layer: 30,
};

#[test]
fn as_many_layers_are_drawn_as_fit_and_no_more_than_wanted() {
    assert_eq!(DEMAND.layers_within(170, 1..=7), Ok(4), "50 + 4 x 30 = 170");
    assert_eq!(DEMAND.layers_within(169, 1..=7), Ok(3));
    assert_eq!(DEMAND.layers_within(1_000_000, 1..=7), Ok(7));
    for layers in 1..=7 {
        let peak = DEMAND.peak_bytes(layers);
        let fit = DEMAND
            .layers_within(peak, 1..=7)
            .expect("its own peak fits");
        assert!(fit >= layers, "{layers} layers fit in the {peak} they take");
    }
}

/// BUG: a measurement was let start where one layer fits, though it never holds fewer than two.
#[test]
fn a_least_of_two_layers_is_short_where_only_one_fits() {
    assert_eq!(DEMAND.layers_within(110, 2..=7), Ok(2), "50 + 2 x 30");
    assert_eq!(DEMAND.layers_within(100, 1..=7), Ok(1));
    let short = Shortage {
        needs_bytes: 110,
        free_bytes: 100,
    };
    assert_eq!(DEMAND.layers_within(100, 2..=7), Err(short));
}

#[test]
fn a_plate_whose_cutting_alone_does_not_fit_is_short_of_memory() {
    let short = Shortage {
        needs_bytes: 100,
        free_bytes: 99,
    };
    assert_eq!(DEMAND.layers_within(99, 1..=7), Err(short));
}
