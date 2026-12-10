//! Fixings on a curved seam. What has to hold is that every fixing stands the way the halves
//! pull apart, on the seam where it is, with its socket as deep as on a flat cut, that a key
//! follows the seam, and that a seam the halves cannot pull straight apart from is refused.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_csg::Solid;
use core_geometry::{
    Bvh, LineShape, Mesh, Ray, Scalar, Vec2, Vec3, cuboid, cylinder, knife_cutter, revolve,
    severed, through_cutter,
};
use std::sync::Arc;

use core_joint::{
    CutJoined, JointAsked, JointError, JointKind, Joints, Nearby, join_along, joinable_along,
};

/// A pin's size, mm, and the gap a side round it.
const PIN_MM: [Scalar; 2] = [3.0, 4.0];
const CLEARANCE_MM: Scalar = 0.1;

/// A cut's seam and the way its part comes off, what is left of the model and the part.
struct Cut {
    seam: Mesh,
    toward_part: Option<Vec3>,
    rest: Mesh,
    part: Mesh,
}

/// `model` cut along the line of `points`.
fn cut_by(model: &Mesh, points: &[Vec3], shape: LineShape) -> Cut {
    let bounds = model.aabb().expect("the model has bounds");
    let cutter = match shape {
        LineShape::Knife { toward } => knife_cutter(points, toward, &bounds),
        LineShape::Through { toward } => through_cutter(points, toward, &bounds),
        LineShape::Loop => {
            let cut = severed(model, &Bvh::build(model), points, &[]).expect("the loop cuts");
            return Cut {
                seam: cut.seam,
                toward_part: Some(cut.toward_part),
                rest: cut.rest,
                part: cut.part,
            };
        }
    }
    .expect("the line cuts");
    let solid = Solid::new(model).expect("the model is a solid");
    let blade = Solid::new(&cutter.mesh).expect("a cutter is a solid");
    Cut {
        rest: solid.difference(&blade).expect("the rest is cut").mesh(),
        part: solid.intersection(&blade).expect("the part is cut").mesh(),
        seam: cutter.seam,
        toward_part: cutter.toward_part,
    }
}

fn joined(model: &Mesh, cut: Cut, kind: JointKind) -> CutJoined {
    let asked = JointAsked {
        per_piece: Some(1),
        clearance_mm: Some(CLEARANCE_MM),
        peg_mm: Some(PIN_MM),
        ..JointAsked::default()
    };
    let joints = Joints::asked(Some(kind), &asked);
    join_along(
        model,
        (cut.rest, cut.part),
        (cut.toward_part, &cut.seam),
        Some(&joints),
    )
}

/// A 5 mm bar 40 mm tall, and 48 points round it 30 mm up, half a millimetre up and down.
fn bar_and_loop() -> (Mesh, Vec<Vec3>) {
    let bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let round = (0..48)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / 48.0;
            let z = 30.0 + 0.5 * (2.0 * turn).sin();
            Vec3::new(5.0 * turn.cos(), 5.0 * turn.sin(), z)
        })
        .collect();
    (bar, round)
}

#[test]
fn a_pin_on_a_waved_seam_stands_along_the_bar_on_the_seam() {
    let (bar, round) = bar_and_loop();
    let cut = cut_by(&bar, &round, LineShape::Loop);
    let peak = Bvh::build(&cut.seam)
        .raycast(&Ray::new(Vec3::new(0.0, 0.0, 60.0), Vec3::NEG_Z))
        .map(|hit| 60.0 - hit.t)
        .expect("the seam crosses the bar's axis");
    let done = joined(&bar, cut, JointKind::Pins);
    assert_eq!(done.unjoined, None, "a wave across a bar takes a pin");
    assert_eq!(done.joined.fit.placed, 1);

    let tip_z = (done.joined.below.vertices.iter())
        .map(|vertex| vertex.z)
        .fold(Scalar::MIN, Scalar::max);
    let expected = peak + PIN_MM[1];
    assert!(
        (tip_z - expected).abs() < 0.05,
        "the pin stands {} mm on the seam at {peak} mm, to {expected}, got {tip_z}",
        PIN_MM[1]
    );
    let tip: Vec<Vec3> = (done.joined.below.vertices.iter())
        .filter(|vertex| vertex.z > tip_z - 0.01)
        .copied()
        .collect();
    let centre = tip.iter().sum::<Vec3>() / tip.len() as Scalar;
    assert!(
        centre.truncate().length() < 0.25,
        "the pin's tip is over the bar's axis, as straight up from the middle, got {centre}"
    );
}

#[test]
fn a_line_cut_refuses_the_same_blocked_key_as_its_preview() {
    let (mut bar, round) = bar_and_loop();
    let mut cut = cut_by(&bar, &round, LineShape::Loop);
    let roof = cuboid(Vec3::new(-20.0, -20.0, 40.5), Vec3::new(20.0, 20.0, 44.0));
    bar.append(&roof);
    cut.rest.append(&roof);
    let joints = Joints::asked(Some(JointKind::Key), &JointAsked::default());
    let preview = joinable_along(
        Arc::new(bar.clone()),
        (cut.rest.clone(), cut.part.clone()),
        (cut.toward_part, &cut.seam),
    )
    .expect("the waved seam is a relief");
    assert!(matches!(
        preview.fit(&joints, &Nearby::default()),
        Err(JointError::Blocked)
    ));
    let built = join_along(
        &bar,
        (cut.rest, cut.part),
        (cut.toward_part, &cut.seam),
        Some(&joints),
    );
    assert_eq!(
        built.unjoined,
        Some(JointError::Blocked),
        "the roof is 0.5 mm above the bar, less than the key's height"
    );
}

#[test]
fn a_socket_in_a_waved_seam_is_as_deep_as_on_a_flat_cut() {
    let (bar, round) = bar_and_loop();
    let cut = cut_by(&bar, &round, LineShape::Loop);
    let peak = Bvh::build(&cut.seam)
        .raycast(&Ray::new(Vec3::new(0.0, 0.0, 60.0), Vec3::NEG_Z))
        .map(|hit| 60.0 - hit.t)
        .expect("the seam crosses the bar's axis");
    let done = joined(&bar, cut, JointKind::Pins);
    let floor = Bvh::build(&done.joined.above)
        .raycast(&Ray::new(Vec3::new(0.0, 0.0, peak - 2.0), Vec3::Z))
        .map(|hit| peak - 2.0 + hit.t)
        .expect("the ray up the axis meets the socket's floor");
    let expected = peak + PIN_MM[1] + CLEARANCE_MM;
    assert!(
        (floor - expected).abs() < 0.05,
        "the socket goes the pin's length and clearance past the seam, to {expected}, got {floor}"
    );
}

/// The block, and it cut by a knife along `points` seen from above.
fn knifed(points: &[(Scalar, Scalar)]) -> (Mesh, Cut) {
    let block = cuboid(Vec3::ZERO, Vec3::new(30.0, 10.0, 10.0));
    let line: Vec<Vec3> = (points.iter())
        .map(|(x, y)| Vec3::new(*x, *y, 10.0))
        .collect();
    let toward = Vec3::NEG_Z;
    let cut = cut_by(&block, &line, LineShape::Knife { toward });
    (block, cut)
}

#[test]
fn a_knife_that_runs_every_way_takes_no_joint() {
    // Seen from above, strokes every way along x and y: no way across has the line all ahead
    // of it, as square to it a stroke is free to slide.
    let (block, cut) = knifed(&[
        (-1.0, 5.0),
        (12.0, 5.0),
        (12.0, 2.0),
        (20.0, 2.0),
        (20.0, 8.0),
        (16.0, 8.0),
        (16.0, 11.0),
    ]);
    let done = joined(&block, cut, JointKind::Pins);
    assert_eq!(done.unjoined, Some(JointError::NotRelief));
    assert_eq!(done.joined.fit.placed, 0, "the halves are left plain");
}

#[test]
fn a_knife_that_doubles_back_along_its_chord_comes_apart_aslant() {
    // An S whose middle stroke runs back, yet climbs: the halves slide apart up and to the left.
    let (block, cut) = knifed(&[(-1.0, 2.0), (20.0, 2.0), (10.0, 8.0), (31.0, 8.0)]);
    let done = joined(&block, cut, JointKind::Pins);
    assert_eq!(done.unjoined, None);
}

#[test]
fn a_straight_knife_takes_pins_across_it() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let line = vec![Vec3::new(10.0, -1.0, 20.0), Vec3::new(10.0, 21.0, 20.0)];
    let cut = cut_by(
        &block,
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    );
    let done = joined(&block, cut, JointKind::Pins);
    assert_eq!(done.unjoined, None);
    assert_eq!(
        done.joined.fit.placed, 1,
        "one pin on the 20 mm square face"
    );
}

#[test]
fn a_cut_through_comes_apart_no_one_way() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let square = vec![
        Vec3::new(5.0, 5.0, 20.0),
        Vec3::new(15.0, 5.0, 20.0),
        Vec3::new(15.0, 15.0, 20.0),
        Vec3::new(5.0, 15.0, 20.0),
    ];
    let cut = cut_by(
        &block,
        &square,
        LineShape::Through {
            toward: Vec3::NEG_Z,
        },
    );
    let done = joined(&block, cut, JointKind::Dowels);
    assert_eq!(done.unjoined, Some(JointError::NotRelief));
}

/// How high `mesh` reaches over the middle of the key's band at `turn` round the bar, read
/// down on it from `from_z`.
fn top_at(mesh: &Bvh, turn: Scalar, from_z: Scalar) -> Scalar {
    // A 1.2 mm tongue inset by 0.8 mm of wall and its clearance, in from a 5 mm edge.
    let radius = 5.0 - 0.8 - CLEARANCE_MM - 0.6;
    let from = Vec3::new(radius * turn.cos(), radius * turn.sin(), from_z);
    mesh.raycast(&Ray::new(from, Vec3::NEG_Z))
        .map(|hit| from_z - hit.t)
        .expect("the ray meets the body under it")
}

#[test]
fn a_key_follows_a_waved_seam_and_its_groove_clears_it() {
    let (bar, round) = bar_and_loop();
    let cut = cut_by(&bar, &round, LineShape::Loop);
    let seam = Bvh::build(&cut.seam);
    let done = joined(&bar, cut, JointKind::Key);
    assert_eq!(done.unjoined, None, "a wave across a bar takes a key");
    assert_eq!((done.joined.fit.placed, done.joined.fit.bare), (1, 0));
    let key = Joints::default().key;
    let (below, above) = (
        Bvh::build(&done.joined.below),
        Bvh::build(&done.joined.above),
    );
    // Between the bar's facets' corners, so no ray runs along an edge.
    for step in 0..16 {
        let turn = std::f32::consts::TAU * (step as Scalar + 0.3) / 16.0;
        let on_seam = top_at(&seam, turn, 60.0);
        let tongue = top_at(&below, turn, 60.0) - on_seam;
        assert!(
            (tongue - key.height_mm).abs() < 0.05,
            "the tongue stands {} mm on the seam at {turn}, got {tongue}",
            key.height_mm
        );
        // From inside the upper half, the ray down meets the groove's floor from above.
        let groove = top_at(&above, turn, 39.0) - on_seam;
        let expected = key.height_mm + CLEARANCE_MM;
        assert!(
            (groove - expected).abs() < 0.15,
            "the groove is {expected} mm deep and what the seam climbs beside it, got {groove}"
        );
    }
}

#[test]
fn a_key_takes_no_groove_out_of_a_side_that_leans_in() {
    // 5 mm at the seam and 45° in: a groove 2.3 mm deep leaves its wall only from 1.9 mm.
    let circle: Vec<Vec2> = core_geometry::turns(64).collect();
    let rings = [(0.0, 8.0), (16.0, 8.0), (19.0, 8.0), (27.0, 0.5)];
    let cone = revolve(Vec3::ZERO, Vec3::Z, &rings, &circle);
    let round: Vec<Vec3> = core_geometry::turns(48)
        .map(|at| (at * 5.0).extend(22.2))
        .collect();
    let cut = cut_by(&cone, &round, LineShape::Loop);
    let whole = Bvh::build(&cut.part);
    let done = joined(&cone, cut, JointKind::Key);
    assert_eq!(done.unjoined, None);
    assert_eq!(done.joined.fit.placed, 1);
    let keyed = Bvh::build(&done.joined.above);
    for step in 0..64 {
        for out in 1..50 {
            let around = Vec2::from_angle(0.03 + std::f32::consts::TAU * step as Scalar / 64.0);
            let down = Ray::new((around * (0.1 * out as Scalar)).extend(60.0), Vec3::NEG_Z);
            let top = |mesh: &Bvh| mesh.raycast(&down).map(|hit| hit.t);
            let (Some(before), Some(after)) = (top(&whole), top(&keyed)) else {
                continue;
            };
            assert!(
                (before - after).abs() < 0.01,
                "the outside is whole {out} tenths out, {before} became {after}"
            );
        }
    }
}

#[test]
fn a_magnet_keeps_a_thinner_wall_where_the_whole_one_leaves_no_room() {
    let (round, loop_of) = (
        |radius| cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), radius, 64),
        |radius: Scalar| -> Vec<Vec3> {
            core_geometry::turns(48)
                .map(|at| (at * radius).extend(30.0))
                .collect()
        },
    );
    // A 5 mm magnet, its clearance and 0.8 mm of wall take 3.4 mm; with 0.4 mm, 3.0 mm.
    for (radius, expected) in [(3.2, 1), (2.8, 0)] {
        let bar = round(radius);
        let cut = cut_by(&bar, &loop_of(radius), LineShape::Loop);
        let done = joined(&bar, cut, JointKind::Magnets);
        assert_eq!(done.unjoined, None);
        assert_eq!(
            done.joined.fit.placed, expected,
            "on a bar {radius} mm round"
        );
    }
}

#[test]
fn a_seams_wave_takes_no_length_off_a_pin_under_a_level_roof() {
    let (mut bar, round) = bar_and_loop();
    // 4.92 mm over the seam's middle: the pin, its clearance and a floor take 4.9.
    for vertex in &mut bar.vertices {
        vertex.z = vertex.z.min(34.92);
    }
    let cut = cut_by(&bar, &round, LineShape::Loop);
    let seam = Bvh::build(&cut.seam);
    let done = joined(&bar, cut, JointKind::Pins);
    assert_eq!(done.joined.fit.placed, 1);
    let top = |mesh: &Bvh| {
        mesh.raycast(&Ray::new(Vec3::new(0.0, 0.0, 60.0), Vec3::NEG_Z))
            .map(|hit| 60.0 - hit.t)
            .expect("the bar's axis meets it")
    };
    let length = top(&Bvh::build(&done.joined.below)) - top(&seam);
    assert!(
        (length - PIN_MM[1]).abs() < 0.03,
        "the pin keeps its {} mm, got {length}",
        PIN_MM[1]
    );
}
