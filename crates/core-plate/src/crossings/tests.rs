use super::*;
use core_geometry::{Region, Vec3, cuboid, flip_faces};

/// Cubes from `low` to `high`, each with the owner and kind given.
fn bodies_of(cubes: &[(usize, BodyKind, Vec3, Vec3)]) -> Vec<Mesh> {
    cubes
        .iter()
        .map(|&(_, _, low, high)| cuboid(low, high))
        .collect()
}

fn met(cubes: &[(usize, BodyKind, Vec3, Vec3)]) -> Vec<[usize; 2]> {
    meetings(cubes)
        .iter()
        .map(|meeting| meeting.owners)
        .collect()
}

fn meetings(cubes: &[(usize, BodyKind, Vec3, Vec3)]) -> Vec<Meeting> {
    let meshes = bodies_of(cubes);
    let bodies: Vec<Body<'_>> = cubes
        .iter()
        .zip(&meshes)
        .map(|(&(owner, kind, _, _), mesh)| Body {
            owner,
            kind,
            mesh,
            bvh: None,
            transform: Transform::default(),
            key: None,
        })
        .collect();
    crossings(&bodies)
}

use BodyKind::{Model, Supports};

#[test]
fn two_cubes_overlapping_meet_and_two_apart_do_not() {
    let met = met(&[
        (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
        (1, Model, Vec3::splat(5.0), Vec3::splat(15.0)),
        (
            2,
            Model,
            Vec3::new(40.0, 0.0, 0.0),
            Vec3::new(50.0, 10.0, 10.0),
        ),
    ]);
    assert_eq!(met, vec![[0, 1]], "only the first two share x = 5..10 mm");
}

#[test]
fn mirroring_both_cubes_preserves_their_overlap() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let body = |owner, offset| Body {
        owner,
        kind: Model,
        mesh: &cube,
        bvh: None,
        transform: Transform {
            scale: Vec3::new(-1.0, 1.0, 1.0),
            translation: offset,
            ..Transform::default()
        },
        key: None,
    };
    let met = crossings(&[body(0, Vec3::ZERO), body(1, Vec3::splat(5.0))]);
    assert_eq!(met.len(), 1, "the mirrored cubes share a 5 mm cube");
    assert_eq!(met[0].owners, [0, 1]);
}

#[test]
fn shallow_overlap_meets_when_a_point_is_deep_enough_in_both_bodies() {
    let met = met(&[
        (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
        (
            1,
            Model,
            Vec3::new(9.988, 1.0, 2.0),
            Vec3::new(19.988, 11.0, 12.0),
        ),
    ]);
    assert_eq!(
        met,
        [[0, 1]],
        "the overlap has 0.006 mm on each side of its middle"
    );
}

#[test]
fn two_cubes_meet_in_one_place_within_both() {
    let met = meetings(&[
        (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
        (
            1,
            Model,
            Vec3::new(40.0, 0.0, 0.0),
            Vec3::new(50.0, 10.0, 10.0),
        ),
        (
            2,
            Model,
            Vec3::new(5.0, 2.0, 1.0),
            Vec3::new(15.0, 8.0, 9.0),
        ),
    ]);
    assert_eq!(met.len(), 1);
    assert_eq!(met[0].owners, [0, 2]);
    assert_eq!(met[0].places_mm.len(), 1, "one seam round the overlap");
    assert!(
        !met[0].seam_mm.is_empty(),
        "walls crossing at an angle cut a seam"
    );
    let place = met[0].places_mm[0];
    // The second's wall at x = 5 stands wholly inside the first, so the seam is where the
    // first's wall at x = 10 cuts through the second: a frame over y = 2..8, z = 1..9.
    let (low, high) = (Vec3::new(10.0, 2.0, 1.0), Vec3::new(10.0, 8.0, 9.0));
    assert!(
        (place.mins - low).abs().max_element() < 1e-4
            && (place.maxs - high).abs().max_element() < 1e-4,
        "expected {low}..{high}, got {}..{}",
        place.mins,
        place.maxs
    );
}

#[test]
fn a_raft_reaching_into_a_model_at_two_ends_meets_it_in_two_places() {
    let met = meetings(&[
        (
            0,
            Model,
            Vec3::new(10.0, 0.0, 5.0),
            Vec3::new(20.0, 10.0, 15.0),
        ),
        (
            1,
            Model,
            Vec3::new(0.0, 2.0, 0.0),
            Vec3::new(4.0, 8.0, 10.0),
        ),
        (
            1,
            Model,
            Vec3::new(26.0, 2.0, 0.0),
            Vec3::new(30.0, 8.0, 10.0),
        ),
        (
            0,
            Supports,
            Vec3::new(2.0, 0.0, 0.0),
            Vec3::new(28.0, 10.0, 3.0),
        ),
    ]);
    assert_eq!(met.len(), 1);
    assert_eq!(
        met[0].places_mm.len(),
        2,
        "the raft cuts each block, 22 mm apart"
    );
}

#[test]
fn a_cube_wholly_inside_another_meets_it_where_it_stands() {
    let met = meetings(&[
        (0, Model, Vec3::ZERO, Vec3::splat(20.0)),
        (1, Model, Vec3::splat(8.0), Vec3::splat(12.0)),
    ]);
    assert_eq!(met.len(), 1);
    let place = met[0].places_mm[0];
    assert_eq!(
        (place.mins, place.maxs),
        (Vec3::splat(8.0), Vec3::splat(12.0)),
        "no face crosses, so it meets where the small cube stands"
    );
}

#[test]
fn a_cube_in_the_corner_of_anothers_box_but_clear_of_it_does_not_meet() {
    let met = met(&[
        (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
        (
            1,
            Model,
            Vec3::new(10.5, 0.0, 0.0),
            Vec3::new(20.0, 10.0, 10.0),
        ),
    ]);
    assert!(met.is_empty(), "half a millimetre apart, got {met:?}");
}

#[test]
fn supports_reaching_into_another_model_meet_it() {
    let met = met(&[
        (
            0,
            Model,
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(10.0, 10.0, 15.0),
        ),
        (0, Supports, Vec3::ZERO, Vec3::new(14.0, 10.0, 5.0)),
        (
            1,
            Model,
            Vec3::new(12.0, 0.0, 0.0),
            Vec3::new(22.0, 10.0, 10.0),
        ),
    ]);
    assert_eq!(
        met,
        vec![[0, 1]],
        "the raft runs to x = 14 mm, into x = 12..22 mm"
    );
}

#[test]
fn bodies_lying_against_each_other_meet_only_once_they_share_room() {
    let beside = |x: f32, y: f32| {
        met(&[
            (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
            (
                1,
                Model,
                Vec3::new(x, y, 0.0),
                Vec3::new(x + 10.0, y + 10.0, 10.0),
            ),
        ])
    };
    assert!(
        beside(10.0, 0.0).is_empty(),
        "the same face, as a cut leaves"
    );
    assert!(
        beside(10.0, 3.0).is_empty(),
        "face to face, past each other"
    );
    assert!(beside(9.999, 0.0).is_empty(), "1 µm in is rounding");
    assert_eq!(beside(9.95, 0.0), vec![[0, 1]], "0.05 mm in");
    assert_eq!(
        beside(9.95, 3.0),
        vec![[0, 1]],
        "0.05 mm in, past each other"
    );
    assert_eq!(
        beside(0.0, 0.0),
        vec![[0, 1]],
        "one in the place of the other"
    );
}

#[test]
fn a_cube_against_the_inside_of_anothers_wall_meets_it() {
    let met = met(&[
        (0, Model, Vec3::ZERO, Vec3::splat(20.0)),
        (1, Model, Vec3::ZERO, Vec3::splat(5.0)),
    ]);
    assert_eq!(met, vec![[0, 1]], "in one corner of it, three faces flush");
}

#[test]
fn a_model_and_its_supports_cutting_one_seam_into_another_meet_it_in_one_place() {
    // The model cuts a frame at x = 10 mm down to z = 1, the support a loop at z = 1 over
    // x = 9..12 mm, crossing it.
    let met = meetings(&[
        (0, Model, Vec3::ZERO, Vec3::splat(10.0)),
        (
            0,
            Supports,
            Vec3::new(9.0, 3.0, 0.0),
            Vec3::new(12.0, 5.0, 3.0),
        ),
        (
            1,
            Model,
            Vec3::new(8.0, 2.0, 1.0),
            Vec3::new(18.0, 8.0, 9.0),
        ),
    ]);
    assert_eq!(met.len(), 1);
    assert_eq!(met[0].places_mm.len(), 1, "got {:?}", met[0].places_mm);
}

#[test]
fn supports_meeting_supports_and_a_models_own_supports_are_not_a_meeting() {
    let met = met(&[
        (
            0,
            Model,
            Vec3::new(0.0, 0.0, 5.0),
            Vec3::new(10.0, 10.0, 15.0),
        ),
        (
            0,
            Supports,
            Vec3::new(-2.0, -2.0, 0.0),
            Vec3::new(12.0, 12.0, 6.0),
        ),
        (
            1,
            Model,
            Vec3::new(14.0, 0.0, 5.0),
            Vec3::new(24.0, 10.0, 15.0),
        ),
        (
            1,
            Supports,
            Vec3::new(11.0, -2.0, 0.0),
            Vec3::new(26.0, 12.0, 5.0),
        ),
    ]);
    assert!(
        met.is_empty(),
        "the rafts overlap at x = 11..12 mm only, got {met:?}"
    );
}

#[test]
fn a_model_standing_in_anothers_cavity_does_not_meet_it() {
    let mut hollow = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let mut cavity = cuboid(Vec3::splat(5.0), Vec3::splat(15.0));
    let every_face: Region = (0..cavity.faces.len()).collect();
    flip_faces(&mut cavity, &every_face);
    hollow.append(&cavity);
    let inner = cuboid(Vec3::splat(8.0), Vec3::splat(12.0));
    let body = |owner, mesh| Body {
        owner,
        kind: Model,
        mesh,
        bvh: None,
        transform: Transform::default(),
        key: None,
    };
    let met = crossings(&[body(0, &hollow), body(1, &inner)]);
    assert!(
        met.is_empty(),
        "the cavity is outside the wall, got {met:?}"
    );
}

/// Two 10 mm cubes, the second moved `second_mm` from the first, each with its key.
fn keyed_cubes(cube: &Mesh, second_mm: Vec3, keys: [u64; 2]) -> [Body<'_>; 2] {
    let body = |owner: usize, translation| Body {
        owner,
        kind: Model,
        mesh: cube,
        bvh: None,
        transform: Transform {
            translation,
            ..Transform::default()
        },
        key: Some(keys[owner]),
    };
    [body(0, Vec3::ZERO), body(1, second_mm)]
}

#[test]
fn a_search_given_up_on_answers_cancelled() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let bodies = keyed_cubes(&cube, Vec3::splat(5.0), [1, 2]);
    assert!(matches!(
        crossings_until(&bodies, &Known::default(), &|| true),
        Err(PlateError::Cancelled)
    ));
    let (met, _) = crossings_until(&bodies, &Known::default(), &|| false)
        .expect("nobody gives this search up");
    assert_eq!(met.len(), 1, "the cubes share x = 5..10 mm");
}

#[test]
fn a_pair_whose_keys_are_known_is_answered_as_it_was_found() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let never = || false;
    let (first, known) = crossings_until(
        &keyed_cubes(&cube, Vec3::splat(5.0), [1, 2]),
        &Known::default(),
        &never,
    )
    .expect("nobody gives this search up");
    // Moved 1 mm under the same key: the caller says nothing changed, so nothing is asked.
    let (kept, _) = crossings_until(
        &keyed_cubes(&cube, Vec3::splat(6.0), [1, 2]),
        &known,
        &never,
    )
    .expect("nobody gives this search up");
    assert_eq!(kept, first, "the pair is answered from what was known");
}

#[test]
fn a_body_under_a_new_key_is_asked_again() {
    let cube = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let never = || false;
    let (_, known) = crossings_until(
        &keyed_cubes(&cube, Vec3::splat(5.0), [1, 2]),
        &Known::default(),
        &never,
    )
    .expect("nobody gives this search up");
    let moved = keyed_cubes(&cube, Vec3::splat(6.0), [1, 3]);
    let (asked, _) = crossings_until(&moved, &known, &never).expect("nobody gives this search up");
    assert_eq!(
        asked,
        crossings(&moved),
        "the moved cube is searched as if nothing were known"
    );
    assert_ne!(asked[0].seam_mm.len(), 0, "they still share x = 6..10 mm");
}

#[test]
fn bodies_kilometres_across_are_searched_in_as_few_buckets_and_still_found_to_meet() {
    let slab = cuboid(Vec3::ZERO, Vec3::new(1e7, 1e7, 10.0));
    let met = crossings(&keyed_cubes(&slab, Vec3::splat(5.0), [1, 2]));
    assert_eq!(met.len(), 1, "one slab stands 5 mm into the other");
}
