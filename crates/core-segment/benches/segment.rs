//! The merge tree of a ball at 200 thousand and a million faces, and its loops at the middle.
#![expect(clippy::expect_used, reason = "a ball always has faces")]

use core_geometry::{Vec3, ball};
use core_segment::{cut_loops, merge_tree};
use criterion::{Criterion, criterion_group, criterion_main};

fn segment(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("segment");
    group.sample_size(10);
    for (name, rings, segments) in [("ball_200k", 317, 317), ("ball_1m", 708, 708)] {
        let body = ball(Vec3::ZERO, 20.0, rings, segments);
        group.bench_function(format!("merge_tree_{name}"), |bench| {
            bench.iter(|| merge_tree(&body).expect("a ball has faces"));
        });
        let parts = merge_tree(&body).expect("a ball has faces").parts(0.5);
        group.bench_function(format!("cut_loops_{name}"), |bench| {
            bench.iter(|| cut_loops(&body, &parts));
        });
    }
    group.finish();
}

criterion_group!(benches, segment);
criterion_main!(benches);
