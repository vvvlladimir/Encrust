use std::f64::consts::PI;

use core_geometry::{Transform, cuboid, transform_mesh};
use core_slicer::{PlaneSliceEngine, SliceEngine, SliceSettings};

use super::*;
use crate::fixtures::{light, sized};

const LAYER_MM: f32 = 0.05;

fn at(mesh: &Mesh, x: f32, y: f32, z: f32) -> Mesh {
    transform_mesh(mesh, Transform::from_translation(Vec3::new(x, y, z)))
}

fn sliced(mesh: &Mesh) -> Sliced {
    let settings = SliceSettings {
        layer_height: LAYER_MM,
        ..SliceSettings::default()
    };
    PlaneSliceEngine.slice(mesh, &settings).expect("a box cuts")
}

fn loads(mesh: &Mesh, tips: &[Tip]) -> Vec<Load> {
    carried(&sliced(mesh), mesh, LAYER_MM, tips, &mut || true)
        .expect("a box reads")
        .expect("nothing stops the read")
}

fn seat(x: f32, y: f32, z: f32, radius_mm: f64) -> Tip {
    Tip {
        at_mm: [x, y],
        z_mm: z,
        radius_mm,
        spring: None,
        stands_on: None,
    }
}

fn close(got: f64, want: f64, tolerance: f64, what: &str) {
    assert!(
        (got - want).abs() < tolerance * want,
        "{what} is {want} MPa, got {got}"
    );
}

#[test]
fn a_slab_on_one_centred_tip_is_loaded_by_its_whole_section() {
    let side = 6.0_f64;
    let slab = at(
        &cuboid(Vec3::ZERO, Vec3::new(6.0, 6.0, 1.0)),
        50.0,
        50.0,
        2.0,
    );
    let radius = 0.2;
    let got = loads(&slab, &[seat(53.0, 53.0, 2.0, radius)])[0];
    assert!(got.seated, "the tip stands under the slab");

    let area = side * side;
    let polar = area * 2.0 * side * side / 12.0;
    let force = core_analysis::pull_n(area, polar);
    let lever = (polar / area).sqrt() / 2.0;
    let want = force / (PI * radius * radius) + force * lever / (PI * radius.powi(3) / 4.0);
    close(
        got.stress_mpa,
        want,
        0.02,
        "a 6 mm square centred over one tip",
    );
}

#[test]
fn a_strip_on_a_row_of_tips_is_levered_across_by_its_width() {
    // The row is weak across, but the film's last grip across a 1 mm strip is only
    // w / sqrt(24) off its centre; along, L / sqrt(24).
    let (length, width) = (12.0_f64, 1.0_f64);
    let strip = at(
        &cuboid(Vec3::ZERO, Vec3::new(12.0, 1.0, 1.0)),
        50.0,
        50.0,
        2.0,
    );
    let radius = 0.2_f64;
    let got = loads(&strip, &[51.0, 61.0].map(|x| seat(x, 50.5, 2.0, radius)));

    let area = length * width;
    let force = core_analysis::pull_n(area, area * (length * length + width * width) / 12.0);
    let disc = PI * radius * radius;
    let along_mm4 = 2.0 * disc * (25.0 + radius * radius / 4.0);
    let across_mm4 = 2.0 * disc * radius * radius / 4.0;
    let (lever_along, lever_across) = (length / 24.0_f64.sqrt(), width / 24.0_f64.sqrt());
    let bend = (lever_along / along_mm4).max(lever_across / across_mm4);
    let want = force / (2.0 * disc) + force * (lever_along * 5.0 / along_mm4 + radius * bend);
    for load in got {
        assert!(load.seated, "both tips stand under the strip");
        close(load.stress_mpa, want, 0.03, "each end of the strip");
    }
}

#[test]
fn parts_share_only_once_they_have_joined() {
    // Two 2 mm posts on a tip each, under a bridge 4 mm up.
    let post = cuboid(Vec3::ZERO, Vec3::new(2.0, 2.0, 4.0));
    let mut joined = at(&post, 50.0, 50.0, 2.0);
    joined.append(&at(&post, 60.0, 50.0, 2.0));
    joined.append(&at(
        &cuboid(Vec3::ZERO, Vec3::new(12.0, 2.0, 1.0)),
        50.0,
        50.0,
        6.0,
    ));
    let got = loads(&joined, &[51.0, 61.0].map(|x| seat(x, 51.0, 2.0, 0.15)));
    for load in &got {
        assert!(load.seated, "each post stands on its tip");
        assert!(
            load.z_mm.is_some_and(|z| z > 5.9),
            "the bridge at 6 mm is what pulls hardest, got {:?}",
            load.z_mm
        );
    }
    close(
        got[0].stress_mpa,
        got[1].stress_mpa,
        1e-3,
        "the second post, as the first,",
    );
}

#[test]
fn a_tip_under_a_part_standing_on_the_plate_carries_nothing() {
    let block = at(
        &cuboid(Vec3::ZERO, Vec3::new(5.0, 5.0, 2.0)),
        50.0,
        50.0,
        0.0,
    );
    let got = loads(&block, &[seat(52.0, 52.0, 0.0, 0.2)])[0];
    assert!(got.seated, "the tip touches the block");
    assert_eq!(got.z_mm, None, "the plate holds what stands on it");
}

/// A 20 mm slab 5 mm over the plate, its stack, and a single need under its middle.
struct Slab {
    mesh: Mesh,
    bvh: Bvh,
    stack: Sliced,
}

impl Slab {
    fn new(side_mm: f32) -> Self {
        let mesh = at(
            &cuboid(Vec3::ZERO, Vec3::new(side_mm, side_mm, 1.0)),
            50.0,
            50.0,
            5.0,
        );
        let bvh = Bvh::build(&mesh);
        let stack = sliced(&mesh);
        Self { mesh, bvh, stack }
    }

    fn underside(&self) -> Underside<'_> {
        Underside {
            stack: &self.stack,
            layer_mm: LAYER_MM,
            surface: &self.mesh,
            bvh: &self.bvh,
            blocked: None,
            edge_mm: 0.0,
        }
    }

    fn middle(&self) -> Vec<Need> {
        let bounds = self.mesh.aabb().expect("a slab has bounds");
        let middle = (bounds.mins + bounds.maxs) / 2.0;
        vec![Need::new(
            Vec3::new(middle.x, middle.y, bounds.mins.z),
            Reason::POINT,
        )]
    }
}

#[test]
fn a_sized_tip_too_weak_for_its_slab_is_built_wider_then_given_a_neighbour() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    let done = strengthen(slab.underside(), &mut needs, &[], &sized(), &mut || true)
        .expect("the slab reads");
    assert_eq!(
        done,
        Strengthened {
            rounds: MOST_ROUNDS,
            thickened: AUTO_SIZES - 1,
            added: 1
        },
        "two sizes up, then a neighbour in the last round"
    );
    assert_eq!(usize::from(needs[0].heavier), AUTO_SIZES - 1);
}

#[test]
fn under_one_profile_a_weak_tip_gets_neighbours_on_the_same_underside() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    let done = strengthen(slab.underside(), &mut needs, &[], &light(), &mut || true)
        .expect("the slab reads");
    assert_eq!(done.thickened, 0, "one profile has no wider size");
    assert!(done.added > 0, "the lone tip under a 20 mm slab is weak");
    for need in &needs[1..] {
        assert!(
            (need.contact.z - 5.0).abs() < 1e-3,
            "a neighbour seats on the underside at 5 mm, got {}",
            need.contact
        );
    }
}

#[test]
fn a_tip_weak_round_after_round_is_never_given_the_same_neighbour_twice() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    strengthen(slab.underside(), &mut needs, &[], &light(), &mut || true).expect("the slab reads");
    for (index, need) in needs.iter().enumerate() {
        for other in &needs[index + 1..] {
            assert!(
                need.contact.distance(other.contact) > 1e-3,
                "two needs share the contact {}",
                need.contact
            );
        }
    }
}

#[test]
fn a_tip_with_margin_to_spare_is_left_alone() {
    let slab = Slab::new(1.0);
    let mut needs = slab.middle();
    let done = strengthen(slab.underside(), &mut needs, &[], &sized(), &mut || true)
        .expect("the slab reads");
    assert_eq!(
        done,
        Strengthened::default(),
        "a 1 mm square is light for any tip"
    );
    assert_eq!(needs, slab.middle());
}

#[test]
fn a_run_told_to_stop_strengthens_nothing() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    let done = strengthen(slab.underside(), &mut needs, &[], &sized(), &mut || false)
        .expect("nothing is read");
    assert_eq!(done, Strengthened::default());
}

#[test]
fn no_neighbour_seats_after_the_layer_the_tip_is_worst_at() {
    let slab = Slab::new(10.0);
    let tip = Vec3::new(55.0, 55.0, 5.0);
    let taken = Buckets::new(1.5);
    let found = neighbour(slab.underside(), tip, (4.9, 1.5), &taken);
    assert_eq!(
        found, None,
        "the underside at 5 mm is over the worst layer at 4.9 mm"
    );
    let found =
        neighbour(slab.underside(), tip, (6.0, 1.5), &taken).expect("the underside is all round");
    assert!(
        (found.truncate().distance(tip.truncate()) - 1.5).abs() < 1e-4,
        "expected a point 1.5 mm off the tip, got {found}"
    );
}

#[test]
fn sizes_thicken_up_to_the_widest_and_never_a_steadying_support() {
    let plan = sized();
    let need = |reason, heavier| Need {
        heavier,
        ..Need::new(Vec3::ZERO, reason)
    };
    let point = Reason::POINT;
    assert!(
        heavier(&plan, &need(point, 0)),
        "the lightest size has a wider one"
    );
    let widest = u8::try_from(AUTO_SIZES - 1).expect("a few sizes");
    assert!(
        !heavier(&plan, &need(point, widest)),
        "the widest gets a neighbour"
    );
    assert!(
        !heavier(&plan, &need(Reason::Steady, 0)),
        "a steadying support stays so"
    );
    assert!(
        !heavier(&light(), &need(point, 0)),
        "one profile has nothing wider"
    );
    let shown = Need {
        shown: true,
        ..need(point, 0)
    };
    assert!(
        !heavier(&plan, &shown),
        "a tip on the side meant to be seen gets a neighbour"
    );
}

#[test]
fn a_run_stopped_while_it_reads_the_stack_strengthens_nothing() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    let mut asked = 0;
    let mut first_only = || {
        asked += 1;
        asked == 1
    };
    let done = strengthen(slab.underside(), &mut needs, &[], &sized(), &mut first_only)
        .expect("a read stopped part way is no error");
    assert_eq!(
        done,
        Strengthened::default(),
        "the round never finished reading"
    );
    assert_eq!(needs, slab.middle());
}

#[test]
fn tips_held_beside_a_weak_one_share_its_slab_and_spare_it() {
    let slab = Slab::new(20.0);
    let mut needs = slab.middle();
    let middle = needs[0].contact;
    let held: Vec<Vec3> = (-2..=2)
        .flat_map(|x| (-2..=2).map(move |y| (x, y)))
        .filter(|at| *at != (0, 0))
        .map(|(x, y)| middle + Vec3::new(x as f32 * 4.0, y as f32 * 4.0, 0.0))
        .collect();
    let done = strengthen(slab.underside(), &mut needs, &held, &light(), &mut || true)
        .expect("the slab reads");
    assert_eq!(
        done,
        Strengthened::default(),
        "24 tips standing beside it carry the slab with it"
    );
}

#[test]
fn a_sphere_tip_is_strengthened_by_its_neck_and_not_by_its_ball() {
    // A 6 mm slab puts about 6 MPa on a tip 0.6 mm across and 46 MPa on one of 0.3 mm, of 13.
    let slab = Slab::new(6.0);
    let added = |neck_mm| {
        let mut profile = SupportProfile::shipped("light").expect("light ships");
        profile.tip.shape = printer_profiles::ContactShape::Sphere;
        profile.tip.contact_diameter_mm = 0.6;
        profile.tip.contact_depth_mm = 0.3;
        profile.tip.neck_diameter_mm = neck_mm;
        let plan = SupportPlan::of(profile);
        strengthen(
            slab.underside(),
            &mut slab.middle(),
            &[],
            &plan,
            &mut || true,
        )
        .expect("the slab reads")
        .added
    };
    assert!(added(None) > 0, "a neck of 0.3 mm is weak under the slab");
    assert_eq!(added(Some(0.6)), 0, "a neck as wide as the ball holds it");
}

#[test]
fn a_neighbour_stands_off_the_edge_while_another_seat_is_free() {
    // The first way round looked is +x, which here is 0.3 mm from the slab's edge.
    let slab = Slab::new(10.0);
    let tip = Vec3::new(58.2, 55.0, 5.0);
    let taken = Buckets::new(1.5);
    let found = |edge_mm| {
        let model = Underside {
            edge_mm,
            ..slab.underside()
        };
        neighbour(model, tip, (6.0, 1.5), &taken).expect("the slab goes on every way round")
    };
    assert!((found(0.0).x - 59.7).abs() < 1e-3, "nothing asks it away");
    assert!(
        60.0 - found(1.0).x >= 1.0,
        "a seat 1 mm in is free and {} was taken",
        found(1.0)
    );
}

#[test]
fn a_neighbour_seats_beside_an_edge_where_every_seat_is() {
    let slab = Slab::new(4.0);
    let model = Underside {
        edge_mm: 1.9,
        ..slab.underside()
    };
    let seat = neighbour(
        model,
        Vec3::new(52.0, 52.0, 5.0),
        (6.0, 1.5),
        &Buckets::new(1.5),
    );
    assert!(seat.is_some(), "a weak tip is held rather than kept clear");
}

#[test]
fn a_slope_going_on_is_no_edge() {
    let turned = Transform::from_scale_rotation_translation(
        Vec3::ONE,
        core_geometry::Quat::from_rotation_y(0.7),
        Vec3::ZERO,
    );
    let mesh = at(
        &transform_mesh(
            &cuboid(Vec3::new(-10.0, -10.0, 0.0), Vec3::new(10.0, 10.0, 2.0)),
            turned,
        ),
        50.0,
        50.0,
        20.0,
    );
    let (bvh, stack) = (Bvh::build(&mesh), sliced(&mesh));
    let model = Underside {
        stack: &stack,
        layer_mm: LAYER_MM,
        surface: &mesh,
        bvh: &bvh,
        blocked: None,
        edge_mm: 1.0,
    };
    assert!(!beside_edge(model, Vec3::new(50.0, 50.0, 20.0)));
    assert!(beside_edge(model, Vec3::new(50.0, 59.5, 20.0)));
}
