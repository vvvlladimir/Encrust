//! What merging tips into trunks costs, and what it saves; the saving is its own benchmark so a
//! change to the merge rule shows up as a number.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_geometry::{Bvh, Mesh, Scalar, Transform, Vec3, signed_volume};
use core_slicer::{PlaneSliceEngine, SliceEngine, SliceSettings};
use core_supports::{
    Clearances, Placed, Profiles, SupportPoint, SupportTree, columns, generate_supports, grow,
    mesh_trees,
};
use criterion::{Criterion, criterion_group, criterion_main};
use printer_profiles::SupportProfile;

/// The layer height the shipped resin profile prints at.
const LAYER_HEIGHT_MM: Scalar = 0.05;

/// A ball `lift` mm clear of the plate, as a resin part is laid out: its lower cap is filled with
/// the tip lattice branching thins out, and the lift is the room trunks merge in.
fn ball(radius: Scalar, lift: Scalar, segments: u32, rings: u32) -> Mesh {
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    for ring in 0..=rings {
        let phi = std::f32::consts::PI * ring as Scalar / rings as Scalar;
        for segment in 0..segments {
            let theta = std::f32::consts::TAU * segment as Scalar / segments as Scalar;
            vertices.push(Vec3::new(
                radius * phi.sin() * theta.cos(),
                radius * phi.sin() * theta.sin(),
                lift + radius - radius * phi.cos(),
            ));
        }
    }
    for ring in 0..rings {
        for segment in 0..segments {
            let next = (segment + 1) % segments;
            let low_left = ring * segments + segment;
            let low_right = ring * segments + next;
            let high_left = (ring + 1) * segments + segment;
            let high_right = (ring + 1) * segments + next;
            faces.push([low_left, high_right, high_left]);
            faces.push([low_left, low_right, high_right]);
        }
    }
    Mesh::new(vertices, faces)
}

/// The tips automatic placement puts under `model`, already dropped onto their landings.
fn tips_under(model: &Mesh, bvh: &Bvh, profile: &SupportProfile) -> Vec<core_supports::Column> {
    let sliced = PlaneSliceEngine
        .slice(
            model,
            &SliceSettings {
                layer_height: LAYER_HEIGHT_MM,
                ..SliceSettings::default()
            },
        )
        .expect("a closed ball slices");
    let points: Vec<SupportPoint> = generate_supports(
        &sliced,
        LAYER_HEIGHT_MM,
        profile,
        None,
        &[],
        &[],
        None,
        None,
        &mut |_| true,
    )
    .into_iter()
    .map(|need| SupportPoint::new(need.contact))
    .collect();
    columns(
        &points,
        &Placed::new(model, bvh, Transform::default()),
        Profiles::single(profile),
    )
}

/// How steady `trees` stand, as one line: joints lower than their longest branch, branches at a
/// joint, the longest lean, and how far a landing is off the middle of its tips (ADR 0430).
fn steadiness(trees: &[SupportTree]) -> String {
    let (mut joints, mut low, mut most_branches, mut longest_lean_mm) = (0, 0, 0, 0.0_f32);
    let mut offsets_mm = Vec::new();
    for tree in trees {
        let nodes = tree.nodes();
        let mut branches = vec![Vec::new(); nodes.len()];
        for (child, parent) in tree.struts() {
            branches[parent].push(child);
            let strut = nodes[child].position - nodes[parent].position;
            if strut.truncate().length() > 1e-3 {
                longest_lean_mm = longest_lean_mm.max(strut.length());
            }
        }
        let ground_z = tree.landing().base.z;
        for (joint, under) in branches.iter().enumerate().filter(|(_, b)| b.len() >= 2) {
            let at = nodes[joint].position;
            let longest_mm = under
                .iter()
                .map(|child| nodes[*child].position.distance(at))
                .fold(0.0, Scalar::max);
            joints += 1;
            low += usize::from(at.z - ground_z < longest_mm);
            most_branches = most_branches.max(under.len());
        }
        let tips: Vec<Vec3> = tree.contacts().collect();
        if tips.len() >= 2 && !tree.landing().on_support {
            let middle = tips.iter().copied().sum::<Vec3>() / tips.len() as Scalar;
            offsets_mm.push((middle - tree.landing().base).truncate().length());
        }
    }
    let mean_mm = offsets_mm.iter().sum::<Scalar>() / offsets_mm.len().max(1) as Scalar;
    let worst_mm = offsets_mm.iter().copied().fold(0.0, Scalar::max);
    format!(
        "{low} of {joints} joints lower than their longest branch, at most {most_branches} \
         branches, longest lean {longest_lean_mm:.1} mm, landing off its tips' middle by \
         {mean_mm:.1} mm on average and {worst_mm:.1} mm at worst"
    )
}

fn branching(c: &mut Criterion) {
    let profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    let mut straight = profile.clone();
    straight.branching.enabled = false;

    let model = ball(20.0, 10.0, 256, 128);
    let bvh = Bvh::build(&model);
    let tips = tips_under(&model, &bvh, &profile);

    c.bench_function("grow/40 mm ball, lifted", |b| {
        b.iter(|| {
            grow(
                &tips,
                &Placed::new(&model, &bvh, Transform::default()),
                Profiles::single(&profile),
            )
        });
    });

    // Standing on the plate, the outer pads stand beside it, so each looks round at a
    // part rather than at an empty plate.
    let seated = ball(20.0, 0.0, 256, 128);
    let seated_bvh = Bvh::build(&seated);
    let seated_tips = tips_under(&seated, &seated_bvh, &profile);
    c.bench_function("grow/40 mm ball, on the plate", |b| {
        b.iter(|| {
            grow(
                &seated_tips,
                &Placed::new(&seated, &seated_bvh, Transform::default()),
                Profiles::single(&profile),
            )
        });
    });
    let seated_placed = Placed::new(&seated, &seated_bvh, Transform::default());
    let seated_trees = grow(&seated_tips, &seated_placed, Profiles::single(&profile));
    println!(
        "branching/40 mm ball, on the plate: {} tips on {} trunks, {:.3} mm3",
        seated_tips.len(),
        seated_trees.len(),
        signed_volume(&mesh_trees(
            &seated_trees,
            &seated_placed,
            Profiles::single(&profile)
        )),
    );
    // As the window does it: the answers of the first growth kept for the second.
    let mut seated_added = seated_tips.clone();
    seated_added.push(*seated_tips.last().expect("a ball has an underside to hold"));
    seated_added.last_mut().expect("just pushed").point = seated_tips.len();
    c.bench_function("regrow/40 mm ball, on the plate, one tip added", |b| {
        b.iter_batched(
            || {
                let kept = Clearances::default();
                grow(
                    &seated_tips,
                    &seated_placed.remembering(&kept),
                    Profiles::single(&profile),
                );
                kept
            },
            |kept| {
                grow(
                    &seated_added,
                    &seated_placed.remembering(&kept),
                    Profiles::single(&profile),
                )
            },
            criterion::BatchSize::LargeInput,
        );
    });

    let merged = grow(
        &tips,
        &Placed::new(&model, &bvh, Transform::default()),
        Profiles::single(&profile),
    );
    let apart = grow(
        &tips,
        &Placed::new(&model, &bvh, Transform::default()),
        Profiles::single(&straight),
    );
    let merged_mm3 = signed_volume(&mesh_trees(
        &merged,
        &Placed::new(&model, &bvh, Transform::default()),
        Profiles::single(&profile),
    ));
    let apart_mm3 = signed_volume(&mesh_trees(
        &apart,
        &Placed::new(&model, &bvh, Transform::default()),
        Profiles::single(&straight),
    ));
    println!(
        "branching/40 mm ball, lifted: {} tips on {} trunks, {merged_mm3:.0} mm3 against \
         {apart_mm3:.0} mm3, {:.0}% saved",
        tips.len(),
        merged.len(),
        100.0 * (1.0 - merged_mm3 / apart_mm3),
    );
    println!("branching/40 mm ball, lifted: {}", steadiness(&merged));

    c.bench_function("mesh_trees/40 mm ball, lifted", |b| {
        b.iter(|| {
            mesh_trees(
                &merged,
                &Placed::new(&model, &bvh, Transform::default()),
                Profiles::single(&profile),
            )
        });
    });
}

/// Nine balls of 128 thousand faces each, staggered in height so the trunks under the high
/// ones pass the low ones: a crowded figurine's clearance work, at its density.
fn cluster() -> Mesh {
    let mut vertices = Vec::new();
    let mut faces = Vec::new();
    for index in 0..9_u32 {
        let (column, row) = ((index % 3) as Scalar, (index / 3) as Scalar);
        let lift = 6.0 + 7.0 * ((index * 5) % 9) as Scalar;
        let part = ball(12.0, lift, 360, 180);
        let offset = Vec3::new(column * 26.0, row * 26.0, 0.0);
        let base = vertices.len() as u32;
        vertices.extend(part.vertices.iter().map(|vertex| *vertex + offset));
        faces.extend(
            part.faces
                .iter()
                .map(|face| face.map(|corner| corner + base)),
        );
    }
    Mesh::new(vertices, faces)
}

/// What a click in the window grows against, and whether one tip added costs a whole forest
/// again, on [`cluster`].
fn dense(c: &mut Criterion) {
    let profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    let model = cluster();
    let bvh = Bvh::build(&model);
    let tips = tips_under(&model, &bvh, &profile);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let profiles = Profiles::single(&profile);
    let mut added = tips.clone();
    added.push(*tips.last().expect("a ball has an underside to hold"));
    added.last_mut().expect("just pushed").point = tips.len();

    println!("dense: {} faces, {} tips", model.faces.len(), tips.len());
    let mut group = c.benchmark_group("dense");
    group.sample_size(10);
    group.bench_function("grow/crowded balls", |b| {
        b.iter(|| grow(&tips, &placed, profiles));
    });
    // As the window does it: the answers of the first growth kept for the second.
    group.bench_function("regrow/crowded balls, one tip added", |b| {
        b.iter_batched(
            || {
                let kept = Clearances::default();
                grow(&tips, &placed.remembering(&kept), profiles);
                kept
            },
            |kept| grow(&added, &placed.remembering(&kept), profiles),
            criterion::BatchSize::LargeInput,
        );
    });
    let trees = grow(&tips, &placed, profiles);
    println!(
        "dense: {} trees, {:.0} mm3, {}",
        trees.len(),
        signed_volume(&mesh_trees(&trees, &placed, profiles)),
        steadiness(&trees)
    );
    group.bench_function("mesh_trees/crowded balls", |b| {
        b.iter(|| mesh_trees(&trees, &placed, profiles));
    });
    group.finish();
}

criterion_group!(benches, branching, dense);
criterion_main!(benches);
