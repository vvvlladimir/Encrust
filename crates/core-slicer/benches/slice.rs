#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

#[path = "../tests/shared/bodies.rs"]
mod shared;

use core_geometry::Mesh;
use core_slicer::{PlaneSliceEngine, SliceEngine, SliceSettings};
use criterion::{Criterion, criterion_group, criterion_main};
use shared::bodies;

/// Roughly 80k triangles over 40 mm of height: a detailed miniature at print resolution.
fn sample() -> Mesh {
    bodies::uv_sphere(20.0, 200, 200)
}

/// The sample with no two faces sharing a vertex: every segment of a layer is a loose piece.
fn loose() -> Mesh {
    let welded = sample();
    let corners = welded.faces.iter().flatten();
    let vertices: Vec<_> = corners.map(|&at| welded.vertices[at as usize]).collect();
    let faces = (0..vertices.len() as u32 / 3).map(|face| [0, 1, 2].map(|at| 3 * face + at));
    Mesh::new(vertices, faces.collect())
}

fn slicing(c: &mut Criterion) {
    let mesh = sample();
    let mut group = c.benchmark_group("slice");
    group.sample_size(10);

    for layer_height in [0.1, 0.05] {
        group.bench_function(format!("sphere_{layer_height}mm"), |b| {
            b.iter(|| {
                PlaneSliceEngine
                    .slice(
                        &mesh,
                        &SliceSettings {
                            layer_height,
                            ..SliceSettings::default()
                        },
                    )
                    .expect("the sphere is sliceable")
            });
        });
    }
    let broken = loose();
    let settings = SliceSettings {
        layer_height: 0.1,
        ..SliceSettings::default()
    };
    group.bench_function("loose_sphere_0.1mm", |b| {
        b.iter(|| {
            PlaneSliceEngine
                .slice(&broken, &settings)
                .expect("the loose sphere is sliceable")
        });
    });
    group.finish();
}

criterion_group!(benches, slicing);
criterion_main!(benches);
