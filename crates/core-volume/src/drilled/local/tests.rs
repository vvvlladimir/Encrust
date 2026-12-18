use core_csg::CsgError;
use core_geometry::{Bvh, ball, cuboid, diagnose, point_key, roughened, signed_volume};

use super::*;
use crate::drain::inward;
use crate::drilled::{Drilled, Unmatched, cavity_last, cut_by, once_over};
use crate::{Boolean, HoleSize, Progress, VolumeError, combine_exact, drill, hole_at};

/// A ball 20 mm in radius of 18 k faces, no two alike.
fn rough_ball() -> Mesh {
    roughened(ball(Vec3::ZERO, 20.0, 96, 96), 0.05, 7)
}

/// [`rough_ball`] with a cavity 16 mm in radius wound inward after it, and the cavity's faces.
fn hollow_ball() -> (Mesh, Range<usize>) {
    let mut shell = rough_ball();
    let own = shell.faces.len();
    shell.append(&inward(&roughened(
        ball(Vec3::ZERO, 16.0, 96, 96),
        0.05,
        11,
    )));
    let cavity = own..shell.faces.len();
    (shell, cavity)
}

/// [`rough_ball`] with a smooth one as big pushed into it from 25 mm along X.
fn crossing_balls() -> Mesh {
    let mut crossing = rough_ball();
    crossing.append(&ball(Vec3::X * 25.0, 20.0, 96, 96));
    crossing
}

/// The bodies, once over, of a hole of `size` drilled into `mesh` on each side of `toward`.
fn holes(mesh: &Mesh, toward: &[Vec3], size: HoleSize) -> Mesh {
    let bvh = Bvh::build(mesh);
    let holes: Vec<_> = toward
        .iter()
        .map(|at| hole_at(mesh, &bvh, *at * 25.0, size).expect("the ball has a surface"))
        .collect();
    once_over(&drill(&holes, &[]).expect("the holes drill")).expect("drill laid them")
}

/// `mesh` less `cuts` with all of it through the engine, as a local cut has to come to.
fn whole(mesh: &Mesh, cuts: &Mesh) -> Mesh {
    let cutter = solid_of(cuts).expect("the bodies are solids");
    cut_by(mesh, &cutter).expect("the model is a solid")
}

fn assert_closed(mesh: &Mesh) {
    assert_eq!(rim_hash(mesh.faces.par_iter()), 0, "every edge walked back");
    let report = diagnose(mesh);
    assert!(
        report.boundary_edges + report.non_manifold_edges + report.unbalanced_edges == 0,
        "the faces join back closed: {report:?}"
    );
}

fn assert_same_volume(mesh: &Mesh, other: &Mesh) {
    let (got, expected) = (signed_volume(mesh), signed_volume(other));
    assert!(
        (got - expected).abs() < 5e-2,
        "the whole model cut leaves {expected} mm3, near the cut alone {got}"
    );
}

fn faces_at(mesh: &Mesh, faces: &[[u32; 3]]) -> Vec<[[u32; 3]; 3]> {
    (faces.iter())
        .map(|face| face.map(|corner| point_key(mesh.vertices[corner as usize])))
        .collect()
}

#[test]
fn holes_all_round_a_solid_ball_leave_what_the_whole_cut_does() {
    let solid = rough_ball();
    for toward in core_geometry::sphere_directions(12) {
        let cuts = holes(&solid, &[toward], HoleSize::round(5.0, 6.0, 1.0));
        let (left, cavity) =
            cut_near(&solid, None, &cuts, Cancel::never()).expect("a hole is local");
        assert_eq!(cavity, None);
        assert_closed(&left);
        assert_same_volume(&left, &whole(&solid, &cuts));
    }
}

#[test]
fn a_hole_into_a_cavity_leaves_the_cavity_the_whole_cut_does() {
    let (shell, cavity) = hollow_ball();
    for toward in core_geometry::sphere_directions(12) {
        let cuts = holes(&shell, &[toward], HoleSize::round(5.0, 6.0, 1.0));
        let (left, found) =
            cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("a hole is local");
        assert_closed(&left);
        let whole = whole(&shell, &cuts);
        assert_same_volume(&left, &whole);

        let source = (cavity.clone(), Unmatched::Own);
        let (whole, searched) = cavity_last(whole, &shell, source);
        let area = |mesh: &Mesh, faces: Range<usize>| {
            Mesh::new(mesh.vertices.clone(), mesh.faces[faces].to_vec()).surface_area()
        };
        let (got, expected) = (
            area(&left, found.expect("the cavity is carried over")),
            area(&whole, searched),
        );
        assert!(
            (got - expected).abs() < 1e-1,
            "the cavity keeps {expected} mm2 of its wall, got {got}"
        );
    }
}

#[test]
fn faces_away_from_a_hole_come_back_bit_for_bit() {
    let (shell, cavity) = hollow_ball();
    let cuts = holes(&shell, &[Vec3::Z], HoleSize::round(5.0, 6.0, 1.0));
    let (left, _) =
        cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("a hole is local");
    let below = |mesh: &Mesh| -> Vec<[[u32; 3]; 3]> {
        let faces: Vec<[u32; 3]> = (mesh.faces.iter())
            .filter(|face| face.iter().all(|at| mesh.vertices[*at as usize].z < 5.0))
            .copied()
            .collect();
        faces_at(mesh, &faces)
    };
    assert_eq!(below(&left), below(&shell));
}

#[test]
fn holes_together_and_apart_are_cut_at_their_own_sites() {
    let (shell, cavity) = hollow_ball();
    let toward = [
        Vec3::Z,
        Vec3::new(0.2, 0.0, 1.0).normalize(),
        Vec3::NEG_X,
        Vec3::NEG_Y,
    ];
    let cuts = holes(&shell, &toward, HoleSize::round(5.0, 6.0, 1.0));
    assert_eq!(
        sites(&shell, &cuts).map(|sites| sites.len()),
        Some(3),
        "two of the four overlap"
    );
    let (left, _) =
        cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("the holes are local");
    assert_closed(&left);
    assert_same_volume(&left, &whole(&shell, &cuts));
}

#[test]
fn a_bore_right_through_a_hollow_ball_opens_both_its_walls() {
    let (shell, cavity) = hollow_ball();
    let cuts = cuboid(Vec3::new(-2.0, -2.0, -25.0), Vec3::new(2.0, 2.0, 25.0));
    let (left, _) =
        cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("a bore is local");
    assert_closed(&left);
    assert_same_volume(&left, &whole(&shell, &cuts));
}

#[test]
fn a_body_no_face_comes_near_is_still_taken_out_of_the_solid_round_it() {
    let solid = rough_ball();
    let cuts = cuboid(Vec3::splat(-2.0), Vec3::splat(2.0));
    let (left, _) =
        cut_near(&solid, None, &cuts, Cancel::never()).expect("a box in the middle is local");
    assert_closed(&left);
    let taken = signed_volume(&solid) - signed_volume(&left);
    assert!((taken - 64.0).abs() < 5e-2, "a 4 mm cube, got {taken} mm3");
}

#[test]
fn a_body_in_the_cavity_or_beside_the_model_changes_nothing() {
    let (shell, cavity) = hollow_ball();
    for at in [Vec3::ZERO, Vec3::splat(40.0)] {
        let cuts = cuboid(at - Vec3::splat(2.0), at + Vec3::splat(2.0));
        let left =
            cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("nothing is near");
        assert_eq!(left, (shell.clone(), Some(cavity.clone())));
    }
}

#[test]
fn infill_a_hole_runs_into_stays_after_the_cavity() {
    let (mut shell, cavity) = hollow_ball();
    let infill = ball(Vec3::ZERO, 12.0, 64, 64);
    shell.append(&infill);
    let cuts = cuboid(Vec3::new(-2.0, -2.0, 11.0), Vec3::new(2.0, 2.0, 25.0));
    let (left, found) =
        cut_near(&shell, Some(&cavity), &cuts, Cancel::never()).expect("a bore is local");
    assert_closed(&left);
    assert_same_volume(&left, &whole(&shell, &cuts));
    let after = found.expect("the cavity is carried over").end;
    let lowest = infill.faces.len() * 9 / 10;
    assert!(
        (lowest..infill.faces.len()).contains(&(left.faces.len() - after)),
        "the infill but for what the bore took of it, got {}",
        left.faces.len() - after
    );
}

#[test]
fn a_hole_where_two_shells_cross_leaves_the_same_material() {
    let crossing = crossing_balls();
    let cuts = cuboid(Vec3::new(10.5, -2.0, -25.0), Vec3::new(14.5, 2.0, 25.0));
    let (left, _) = cut_near(&crossing, None, &cuts, Cancel::never()).expect("a bore is local");
    assert_eq!(rim_hash(left.faces.par_iter()), 0);
    let shells = split(&crossing);
    let united = combine_exact(&shells, Boolean::Union).expect("two balls unite");
    let expected = whole(&united, &cuts);
    let winding = core_geometry::Winding::build(&left);
    let cut = core_geometry::Winding::build(&expected);
    for at in core_geometry::sphere_directions(200) {
        let point = Vec3::new(12.5, 0.0, 0.0) + at * Vec3::new(6.0, 6.0, 16.0);
        assert_eq!(
            winding.at(&left, point) > 0.5,
            cut.at(&expected, point) > 0.5,
            "material at {point}"
        );
    }
}

#[test]
fn a_cut_over_most_of_the_model_is_not_local() {
    let solid = rough_ball();
    let cuts = cuboid(Vec3::splat(-15.0), Vec3::splat(25.0));
    assert_eq!(
        cut_near(&solid, None, &cuts, Cancel::never()),
        Err(Whole::NotLocal)
    );
}

#[test]
fn a_torn_model_is_not_cut_near_its_hole() {
    let mut torn = rough_ball();
    let cuts = holes(&torn, &[Vec3::Z], HoleSize::round(5.0, 6.0, 1.0));
    torn.faces.pop();
    assert_eq!(
        cut_near(&torn, None, &cuts, Cancel::never()),
        Err(Whole::Torn)
    );
}

#[test]
fn a_rim_whose_points_are_two_shells_at_once_does_not_join_back() {
    let solid = rough_ball();
    let cuts = holes(&solid, &[Vec3::Z], HoleSize::round(5.0, 6.0, 1.0));
    let mut twice = solid.clone();
    twice.append(&solid);
    assert_eq!(
        cut_near(&twice, None, &cuts, Cancel::never()),
        Err(Whole::Seam)
    );
}

#[test]
fn a_model_with_a_corner_nowhere_is_not_cut_near_its_hole() {
    let mut broken = rough_ball();
    let cuts = holes(&broken, &[Vec3::Z], HoleSize::round(5.0, 6.0, 1.0));
    let south = broken.vertices.len() - 1;
    broken.vertices[south] = Vec3::NAN;
    assert_eq!(
        cut_near(&broken, None, &cuts, Cancel::never()),
        Err(Whole::Seam)
    );
}

#[test]
fn a_body_that_is_no_solid_is_the_engines_to_refuse() {
    let solid = rough_ball();
    let mut open = cuboid(Vec3::new(-2.0, -2.0, 15.0), Vec3::new(2.0, 2.0, 25.0));
    open.faces.pop();
    assert!(matches!(
        cut_near(&solid, None, &open, Cancel::never()),
        Err(Whole::Engine(CsgError::NotSolid(_)))
    ));
}

#[test]
fn the_window_and_the_command_line_drill_near_the_hole_alike() {
    let (shell, cavity) = hollow_ball();
    let bvh = Bvh::build(&shell);
    let hole = hole_at(&shell, &bvh, Vec3::Z * 25.0, HoleSize::round(5.0, 6.0, 1.0));
    let cuts = drill(&[hole.expect("a surface")], &[]).expect("the hole drills");
    let read = crate::ModelRead::of_shell(&shell, &cavity);
    let window = Drilled::of_read(&read, &shell, Some(cavity.clone()), &cuts, Cancel::never());
    let printed = Drilled::of_printed(&shell, Some(cavity), true, &cuts);
    assert_eq!(window, printed);
    assert_eq!(read.progress().read(), None, "the model was never read");
}

/// The boxes a plug's crop asks for, 14 mm a side round where each of `toward` meets the ball.
fn boxes(toward: &[Vec3]) -> Vec<Aabb> {
    (toward.iter())
        .map(|at| Aabb::new(*at * 20.0 - Vec3::splat(7.0), *at * 20.0 + Vec3::splat(7.0)))
        .collect()
}

#[test]
fn a_crop_near_holes_holds_what_a_crop_of_the_whole_does() {
    let solid = rough_ball();
    let toward = [Vec3::Z, Vec3::new(0.4, 0.0, 0.9).normalize(), Vec3::NEG_X];
    for count in 1..=toward.len() {
        let boxes = boxes(&toward[..count]);
        let held = held_in(&solid, &boxes, Cancel::never())
            .expect("the boxes are local")
            .mesh();
        assert_closed(&held);
        let mut all = Mesh::default();
        for region in &boxes {
            all.append(&cuboid(region.mins, region.maxs));
        }
        let all = solid_of(&all).expect("boxes are solids");
        let read = Solid::new(&solid).expect("a ball is a solid");
        let whole = read.intersection(&all).expect("the boxes crop it");
        assert_same_volume(&held, &whole.mesh());
    }
}

#[test]
fn a_crop_where_two_shells_cross_counts_what_they_share_once() {
    let crossing = crossing_balls();
    let region = Aabb::new(Vec3::new(8.0, -5.0, 10.0), Vec3::new(17.0, 5.0, 20.0));
    let held = held_in(&crossing, &[region], Cancel::never()).expect("the box is local");
    let united = combine_exact(&split(&crossing), Boolean::Union).expect("two balls unite");
    let united = Solid::new(&united).expect("their union is a solid");
    let region = Solid::new(&cuboid(region.mins, region.maxs)).expect("a box is a solid");
    let whole = united.intersection(&region).expect("the box crops it");
    assert_same_volume(&held.mesh(), &whole.mesh());
}

#[test]
fn a_small_part_pushed_into_the_model_beside_a_hole_is_cropped_with_it() {
    let mut parted = rough_ball();
    parted.append(&cuboid(
        Vec3::new(-1.0, -1.0, 18.0),
        Vec3::new(1.0, 1.0, 22.0),
    ));
    let held = held_in(&parted, &boxes(&[Vec3::Z]), Cancel::never()).expect("the box is local");
    let alone =
        held_in(&rough_ball(), &boxes(&[Vec3::Z]), Cancel::never()).expect("the box is local");
    let stands = signed_volume(&held.mesh()) - signed_volume(&alone.mesh());
    // A 2 by 2 mm peg standing 2 mm out of the ball, whose surface falls away 0.03 mm under
    // it and is rough by 0.05: 8 mm3, give or take 0.08 mm of its 4 mm2.
    assert!((stands - 8.0).abs() < 0.35, "8 mm3 of peg, got {stands}");
}

#[test]
fn a_cavity_past_the_shells_faces_is_drilled_without_panicking() {
    let (shell, cavity) = hollow_ball();
    let bvh = Bvh::build(&shell);
    let hole = hole_at(&shell, &bvh, Vec3::Z * 25.0, HoleSize::round(5.0, 6.0, 1.0));
    let cuts = drill(&[hole.expect("a surface")], &[]).expect("the hole drills");
    let read = crate::ModelRead::of_shell(&shell, &cavity);
    let past = cavity.start..cavity.end + 1;
    let reversed = Range {
        start: cavity.start,
        end: cavity.start - 1,
    };
    for wrong in [past, reversed] {
        let drilled = Drilled::of_read(&read, &shell, Some(wrong), &cuts, Cancel::never());
        assert!(drilled.is_ok(), "the hole is still cut: {drilled:?}");
    }
}

#[test]
fn a_cut_near_its_holes_counts_them_and_stops_when_given_up() {
    let solid = rough_ball();
    let cuts = holes(&solid, &[Vec3::Z, Vec3::X], HoleSize::round(5.0, 6.0, 1.0));
    let progress = Progress::default();
    let watched = Cancel::never().reporting(&progress);
    cut_near(&solid, None, &cuts, watched).expect("the holes are local");
    assert_eq!(progress.read(), Some((Step::Finishing, 0, 0)));

    let given_up = || true;
    let stopped = Cancel::when(&given_up).reporting(&progress);
    assert_eq!(
        cut_near(&solid, None, &cuts, stopped),
        Err(Whole::Cancelled)
    );
    assert_eq!(progress.read(), Some((Step::Combining, 0, 2)));
}

#[test]
fn a_drill_given_up_while_it_cuts_answers_nothing() {
    let solid = std::sync::Arc::new(rough_ball());
    let bvh = Bvh::build(&solid);
    let hole = hole_at(&solid, &bvh, Vec3::Z * 25.0, HoleSize::round(5.0, 6.0, 1.0));
    let cuts = drill(&[hole.expect("a surface")], &[]).expect("the hole drills");
    let read = crate::ModelRead::new(std::sync::Arc::clone(&solid));
    let progress = Progress::default();
    let cutting = || progress.read().is_some();
    let cancel = Cancel::when(&cutting).reporting(&progress);
    let drilled = Drilled::of_read(&read, &solid, None, &cuts, cancel);
    assert!(matches!(drilled, Err(VolumeError::Cancelled)));
    assert_eq!(read.progress().read(), None, "nor is the whole read for it");
}

#[test]
fn more_holes_apart_than_are_worth_cutting_one_by_one_are_not_local() {
    let solid = rough_ball();
    let mut cuts = Mesh::default();
    for at in 0..=MOST_SITES {
        let corner = Vec3::new(30.0 + 3.0 * at as Scalar, 0.0, 0.0);
        cuts.append(&cuboid(corner, corner + Vec3::ONE));
    }
    let cut = cut_near(&solid, None, &cuts, Cancel::never());
    assert_eq!(cut, Err(Whole::NotLocal));
}

#[test]
fn a_crop_over_most_of_the_largest_shell_is_left_to_a_read_of_all() {
    let mut parted = rough_ball();
    parted.append(&cuboid(Vec3::splat(40.0), Vec3::splat(42.0)));
    let region = Aabb::new(Vec3::splat(-25.0), Vec3::splat(25.0));
    let held = held_in(&parted, &[region], Cancel::never());
    assert_eq!(held.err(), Some(Whole::NotLocal));
}
