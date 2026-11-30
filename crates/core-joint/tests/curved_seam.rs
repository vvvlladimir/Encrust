//! Fixings on a curved seam. What has to hold is that every fixing stands the way the halves
//! pull apart, on the seam where it is, with its socket as deep as on a flat cut, and that a
//! seam the halves cannot pull straight apart from, or a key, is refused.
#![expect(
    clippy::expect_used,
    reason = "a broken fixture must fail the run loudly"
)]

use core_csg::Solid;
use core_geometry::{
    Bvh, LineShape, Mesh, Ray, Scalar, Vec3, cuboid, cylinder, knife_cutter, severed,
    through_cutter,
};
use core_joint::{CutJoined, JointAsked, JointError, JointKind, Joints, join_along};

/// A pin's size, mm, and the gap a side round it.
const PIN_MM: [Scalar; 2] = [3.0, 4.0];
const CLEARANCE_MM: Scalar = 0.1;
/// Socket depth past the pin's end, as `pegs.rs` leaves for glue.
const GLUE_MM: Scalar = 0.2;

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
            let cut = severed(model, points).expect("the loop cuts");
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
    assert_eq!(done.joined.placed, 1);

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
    let expected = peak + PIN_MM[1] + CLEARANCE_MM + GLUE_MM;
    assert!(
        (floor - expected).abs() < 0.05,
        "the socket goes the pin's length, clearance and glue past the seam, to {expected}, got {floor}"
    );
}

#[test]
fn a_knife_that_doubles_back_along_its_chord_takes_no_joint() {
    let block = cuboid(Vec3::ZERO, Vec3::new(30.0, 10.0, 10.0));
    // Seen from above, an S across the block: the middle stroke runs back against the others.
    let line = vec![
        Vec3::new(-1.0, 2.0, 10.0),
        Vec3::new(20.0, 2.0, 10.0),
        Vec3::new(10.0, 8.0, 10.0),
        Vec3::new(31.0, 8.0, 10.0),
    ];
    let cut = cut_by(
        &block,
        &line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    );
    let done = joined(&block, cut, JointKind::Pins);
    assert_eq!(done.unjoined, Some(JointError::NotRelief));
    assert_eq!(done.joined.placed, 0, "the halves are left plain");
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
    assert_eq!(done.joined.placed, 1, "one pin on the 20 mm square face");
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

#[test]
fn a_key_is_refused_on_a_curved_seam() {
    let (bar, round) = bar_and_loop();
    let cut = cut_by(&bar, &round, LineShape::Loop);
    let done = joined(&bar, cut, JointKind::Key);
    assert_eq!(done.unjoined, Some(JointError::CurvedKey));
}
