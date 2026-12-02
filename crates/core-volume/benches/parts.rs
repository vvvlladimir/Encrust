#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_csg::Solid;
use core_geometry::{CutLine, LineShape, Mesh, Scalar, Vec3, ball, cylinder};
use core_volume::{Cancel, cut_along, part_off};
use criterion::{Criterion, criterion_group, criterion_main};

fn solid(mesh: &Mesh) -> Solid {
    Solid::new(mesh).expect("a ball or a bar is a solid")
}

fn benchmarks(c: &mut Criterion) {
    // Two 20 mm balls, about a quarter of a million faces, joined by a 4 mm bar.
    let left = ball(Vec3::ZERO, 20.0, 256, 256);
    let right = ball(Vec3::new(60.0, 0.0, 0.0), 20.0, 256, 256);
    let bar = cylinder(
        Vec3::new(15.0, 0.0, 0.0),
        Vec3::new(45.0, 0.0, 0.0),
        2.0,
        64,
    );
    let dumbbell = solid(&left)
        .union(&solid(&bar))
        .and_then(|joined| joined.union(&solid(&right)))
        .expect("the balls and the bar join")
        .mesh();
    // A 6 mm ball half a millimetre off a 20 mm one: no wave leaves it.
    let mut apart = ball(Vec3::ZERO, 20.0, 256, 256);
    apart.append(&ball(Vec3::new(26.5, 0.0, 0.0), 6.0, 64, 64));

    let mut group = c.benchmark_group("part_off");
    group.sample_size(10);
    group.bench_function("a ball off a dumbbell at its bar", |b| {
        b.iter(|| {
            part_off(&dumbbell, Vec3::new(-20.0, 0.0, 0.0), Cancel::never())
                .expect("the bar is a neck")
        });
    });
    group.bench_function("a ball no material joins, cut out", |b| {
        b.iter(|| {
            part_off(&apart, Vec3::new(32.5, 0.0, 0.0), Cancel::never())
                .expect("the small ball is apart")
        });
    });
    group.finish();

    // A loop round a 20 mm ball 10 mm above its middle.
    let around: Vec<Vec3> = (0..24)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 24.0;
            Vec3::new(
                300.0_f32.sqrt() * turn.cos(),
                300.0_f32.sqrt() * turn.sin(),
                10.0,
            )
        })
        .collect();
    let line = CutLine {
        points: around,
        shape: LineShape::Loop,
    };
    let mut group = c.benchmark_group("cut_along");
    group.sample_size(10);
    for (name, rings) in [
        ("a loop round a ball of 200k faces", 316),
        ("a loop round a ball of 1M faces", 708),
    ] {
        let globe = ball(Vec3::ZERO, 20.0, rings, rings);
        group.bench_function(name, |b| {
            b.iter(|| {
                cut_along(&globe, &line, Cancel::never()).expect("the loop goes round the ball")
            });
        });
    }
    // A loop 5.6 mm across 19.8 mm up a 20 mm ball, as a limb's loop on a body: what of a
    // cut grows with the body and not the loop (ADR 0479).
    let small = CutLine {
        points: (0..24)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as Scalar / 24.0;
                let across = (400.0_f32 - 19.8 * 19.8).sqrt();
                Vec3::new(across * turn.cos(), across * turn.sin(), 19.8)
            })
            .collect(),
        shape: LineShape::Loop,
    };
    let globe = ball(Vec3::ZERO, 20.0, 708, 708);
    group.bench_function("a small loop near the top of a ball of 1M faces", |b| {
        b.iter(|| cut_along(&globe, &small, Cancel::never()).expect("the loop goes round the top"));
    });
    group.finish();
}

criterion_group!(parts, benchmarks);
criterion_main!(parts);
