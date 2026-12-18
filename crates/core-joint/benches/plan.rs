//! What planning a joint costs on a curved seam, where every spot tried is set down on the seam
//! and sounded both ways: one that fits, and one that fits nowhere at any size.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use std::sync::Arc;

use core_geometry::{Bvh, Mesh, Scalar, Vec3, cylinder, severed};
use core_joint::{Joinable, JointKind, Joints, Nearby, joinable_along};
use criterion::{Criterion, criterion_group, criterion_main};

/// A bar 40 mm tall of `radius_mm`, cut by a loop round it that waves half a millimetre, and
/// `over_mm` of it left above the cut.
fn waved(radius_mm: Scalar, over_mm: Scalar) -> Joinable {
    let bar: Mesh = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), radius_mm, 64);
    let round: Vec<Vec3> = (0..48)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 48.0;
            let z = 40.0 - over_mm + 0.5 * (2.0 * turn).sin();
            Vec3::new(radius_mm * turn.cos(), radius_mm * turn.sin(), z)
        })
        .collect();
    let cut = severed(&bar, &Bvh::build(&bar), &round, &[]).expect("the loop cuts the bar");
    joinable_along(
        Arc::new(bar),
        (cut.rest, cut.part),
        (Some(cut.toward_part), &cut.seam),
    )
    .expect("a wave across a bar takes a joint")
}

fn plan(c: &mut Criterion) {
    let mut group = c.benchmark_group("plan");
    group.sample_size(10);
    let cases = [
        ("dowels", JointKind::Dowels, waved(5.0, 10.0)),
        ("frusta", JointKind::Frustum, waved(5.0, 10.0)),
        ("dowels_nowhere", JointKind::Dowels, waved(5.0, 1.2)),
    ];
    for (name, kind, seam) in cases {
        let joints = Joints {
            kind: Some(kind),
            ..Joints::default()
        };
        group.bench_function(name, |b| {
            b.iter(|| {
                seam.fit(&joints, &Nearby::default())
                    .expect("the sizes hold")
            });
        });
    }
    group.finish();
}

criterion_group!(benches, plan);
criterion_main!(benches);
