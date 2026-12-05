//! Reading a ball of 200 thousand and a million faces, painting it at the middle step, and
//! its loops there.
#![expect(clippy::expect_used, reason = "a ball always has faces")]

use core_geometry::{Vec3, ball};
use core_segment::{PartCount, UNWATCHED, cut_loops, segment};
use criterion::{Criterion, criterion_group, criterion_main};

fn painting(criterion: &mut Criterion) {
    let mut group = criterion.benchmark_group("segment");
    group.sample_size(10);
    for (name, rings, segments) in [("ball_200k", 317, 317), ("ball_1m", 708, 708)] {
        let body = ball(Vec3::ZERO, 20.0, rings, segments);
        group.bench_function(format!("segment_{name}"), |bench| {
            bench.iter(|| segment(&body, UNWATCHED).expect("a ball has faces"));
        });
        let read = segment(&body, UNWATCHED).expect("a ball has faces");
        group.bench_function(format!("parts_middle_{name}"), |bench| {
            bench.iter(|| read.parts(PartCount::Middle, UNWATCHED));
        });
        let parts = read
            .parts(PartCount::Middle, UNWATCHED)
            .expect("nothing gives it up");
        group.bench_function(format!("cut_loops_{name}"), |bench| {
            bench.iter(|| cut_loops(&body, &parts).expect("painted on the ball"));
        });
    }
    group.finish();
}

criterion_group!(benches, painting);
criterion_main!(benches);
