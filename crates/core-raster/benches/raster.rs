#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_raster::{
    Grey, LayerSteps, PixelPitch, RasterSettings, Rasterizer, ScanlineRasterizer, Shading,
};
use core_slicer::{Contour, Layer, Winding};
use criterion::{Criterion, criterion_group, criterion_main};
use glam::Vec2;

/// The panel of an Elegoo Mars 4 Ultra: 8520 x 4320 at a 0.018 mm pitch.
fn panel(shading: Shading) -> RasterSettings {
    RasterSettings {
        width_px: 8520,
        height_px: 4320,
        pitch: PixelPitch {
            x: 153.36 / 8520.0,
            y: 77.76 / 4320.0,
        },
        mirror_x: true,
        mirror_y: false,
        shading,
        grey: Grey::default(),
        blur_px: 0,
    }
}

/// A disc of `radius_mm` in the middle of the plate, at the point count slicing a detailed
/// mesh produces.
fn disc(radius_mm: f32) -> Vec<Contour> {
    let centre = Vec2::new(76.68, 38.88);
    let points = 2000;
    let step = std::f32::consts::TAU / points as f32;
    let ring = (0..points)
        .map(|i| {
            let angle = step * i as f32;
            centre + Vec2::new(radius_mm * angle.cos(), radius_mm * angle.sin())
        })
        .collect();
    vec![Contour::new(ring, Winding::Outer)]
}

/// A 30 mm disc, cut once.
fn layer() -> Layer {
    Layer::new(1.0, disc(30.0))
}

/// The underside of a shallow dome cut at five planes, each 0.1 mm wider than the one under
/// it: a step that runs 0.5 mm, 28 pixels, all round.
fn five_planes() -> Layer {
    let radius = |plane: f32| 29.8 + 0.1 * plane;
    Layer {
        z: 1.0,
        contours: disc(radius(2.0)),
        extra: [0.0, 1.0, 3.0, 4.0]
            .map(|plane| disc(radius(plane)))
            .to_vec(),
        thickness_mm: 0.05,
        supports: Vec::new(),
    }
}

fn rasterising(c: &mut Criterion) {
    let layer = layer();
    let mut group = c.benchmark_group("raster");
    group.sample_size(10);

    for (name, shading) in [("coverage", Shading::Coverage), ("binary", Shading::Binary)] {
        let settings = panel(shading);
        group.bench_function(name, |b| {
            b.iter(|| {
                ScanlineRasterizer
                    .rasterize(&layer, &settings)
                    .expect("the panel request is sound")
            });
        });
    }
    for radius in [1, 2] {
        let settings = RasterSettings {
            blur_px: radius,
            ..panel(Shading::Coverage)
        };
        group.bench_function(format!("coverage_blur_{radius}"), |b| {
            b.iter(|| {
                ScanlineRasterizer
                    .rasterize(&layer, &settings)
                    .expect("the panel request is sound")
            });
        });
    }
    let five = five_planes();
    for (name, layer_steps) in [
        ("five_planes_united", None),
        (
            "five_planes_stepped",
            Some(LayerSteps {
                penetration_depth_mm: 0.1,
            }),
        ),
    ] {
        let settings = RasterSettings {
            grey: Grey {
                layer_steps,
                ..Grey::default()
            },
            ..panel(Shading::Coverage)
        };
        group.bench_function(name, |b| {
            b.iter(|| {
                ScanlineRasterizer
                    .rasterize(&five, &settings)
                    .expect("the panel request is sound")
            });
        });
    }
    group.finish();
}

criterion_group!(benches, rasterising);
criterion_main!(benches);
