use core_geometry::{Bvh, Mesh, Transform, Vec3, ball};
use core_plate::{Body, BodyKind, Known, crossings, crossings_until};
use criterion::{Criterion, criterion_group, criterion_main};

fn model<'a>(owner: usize, mesh: &'a Mesh, bvh: &'a Bvh, at_mm: Vec3) -> Body<'a> {
    Body {
        owner,
        kind: BodyKind::Model,
        mesh,
        bvh: Some(bvh),
        transform: Transform {
            translation: at_mm,
            ..Transform::default()
        },
        key: None,
    }
}

/// Two balls of a quarter of a million faces each, the second moved `apart_mm` along X:
/// in place it is a duplicate whose every face crosses its twin, a seam all over.
fn two_balls(c: &mut Criterion) {
    let mesh = ball(Vec3::ZERO, 30.0, 250, 500);
    let bvh = Bvh::build(&mesh);
    let mut group = c.benchmark_group("crossings");
    group.sample_size(10);
    for (name, apart_mm) in [
        ("duplicate-in-place", 0.0),
        ("duplicate-nudged-0.05mm", 0.05),
        ("half-overlapping", 30.0),
    ] {
        let bodies = [
            model(0, &mesh, &bvh, Vec3::ZERO),
            model(1, &mesh, &bvh, Vec3::X * apart_mm),
        ];
        group.bench_function(name, |b| {
            b.iter(|| {
                let met = crossings(&bodies);
                assert_eq!(met.len(), 1, "the two balls meet");
                met
            });
        });
    }
    group.finish();
}

/// 29 balls of 62 000 faces 4 mm apart in a grid, every one overlapping its neighbours: 406
/// pairs meeting, as a plate of duplicates stood on each other is (issue #314).
fn many_overlapping(c: &mut Criterion) {
    let mesh = ball(Vec3::ZERO, 15.0, 125, 250);
    let bvh = Bvh::build(&mesh);
    let bodies: Vec<Body<'_>> = (0..29_u8)
        .map(|index| {
            let at_mm = Vec3::new(f32::from(index % 6), f32::from(index / 6), 0.0) * 4.0;
            model(usize::from(index), &mesh, &bvh, at_mm)
        })
        .collect();
    let mut group = c.benchmark_group("crossings");
    group.sample_size(10);
    group.bench_function("29-overlapping", |b| {
        b.iter(|| {
            let met = crossings(&bodies);
            assert_eq!(met.len(), 406, "every pair of the 29 balls meets");
            met
        });
    });
    // The same plate searched again once one ball has moved: only its 28 pairs are new.
    let before: Vec<Body<'_>> = (bodies.iter().zip(0_u64..))
        .map(|(body, key)| Body {
            key: Some(key),
            ..*body
        })
        .collect();
    let (_, known) = crossings_until(&before, &Known::default(), &|| false).unwrap_or_default();
    let mut after = before.clone();
    after[14].transform.translation.z += 0.5;
    after[14].key = Some(u64::MAX);
    group.bench_function("29-overlapping-one-moved", |b| {
        b.iter(|| {
            let (met, _) = crossings_until(&after, &known, &|| false).unwrap_or_default();
            assert_eq!(met.len(), 406, "every pair of the 29 balls still meets");
            met
        });
    });
    group.finish();
}

criterion_group!(benches, two_balls, many_overlapping);
criterion_main!(benches);
