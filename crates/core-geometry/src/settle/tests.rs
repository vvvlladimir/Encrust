use super::*;
use crate::fixtures::cube_with_a_finer_top;
use crate::{Vec3, cuboid, signed_volume};

#[test]
fn a_seam_is_closed_without_moving_or_adding_a_vertex() {
    let mut mesh = cube_with_a_finer_top(3, 0.0);
    let vertices = mesh.vertices.clone();

    let settled = settle(&mut mesh, false);

    assert_eq!(settled.stitched.edges_split, 4, "one rim edge on each side");
    assert_eq!(mesh.vertices, vertices);
    assert!(diagnose(&mesh).is_sound(), "got {:?}", diagnose(&mesh));
    let volume = signed_volume(&mesh);
    assert!((volume - 1.0).abs() < 1e-6, "expected 1 mm^3, got {volume}");
}

#[test]
fn a_seamed_body_inside_out_is_turned_once_its_seams_are_closed() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    mesh.faces.iter_mut().for_each(|face| face.swap(1, 2));

    let settled = settle(&mut mesh, false);

    assert_eq!(settled.orientation.inverted_shells, 1);
    let volume = signed_volume(&mesh);
    assert!((volume - 1.0).abs() < 1e-6, "expected 1 mm^3, got {volume}");
}

#[test]
fn a_cavity_in_a_seamed_body_stays_a_cavity() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    let cavity = cuboid(Vec3::splat(0.25), Vec3::splat(0.75));
    let first = mesh.vertices.len() as u32;
    mesh.vertices.extend(cavity.vertices);
    let inward = cavity.faces.iter().map(|&[a, b, c]| [a, c, b]);
    mesh.faces
        .extend(inward.map(|face| face.map(|corner| first + corner)));

    let settled = settle(&mut mesh, false);

    assert!(settled.orientation.unchanged(), "{:?}", settled.orientation);
    let volume = signed_volume(&mesh);
    assert!(
        (volume - 0.875).abs() < 1e-6,
        "expected 1 - 0.5^3 = 0.875 mm^3, got {volume}"
    );
}

#[test]
fn a_turned_face_is_counted_once_as_the_file_had_it() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    let faces = mesh.faces.len();
    mesh.faces[1..].iter_mut().for_each(|face| face.swap(1, 2));

    let settled = settle(&mut mesh, false);

    assert_eq!(settled.orientation.flipped_faces, faces - 1);
    assert_eq!(settled.orientation.inverted_shells, 1);
}

#[test]
fn a_face_wound_wrong_beside_a_seam_does_not_keep_it_open() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    let last = mesh.faces.len() - 1;
    mesh.faces[last].swap(1, 2);

    settle(&mut mesh, false);

    assert!(diagnose(&mesh).is_sound(), "got {:?}", diagnose(&mesh));
}

#[test]
fn a_stitch_that_leaves_more_wrong_is_undone() {
    let points = [0.0, 10.0, 5.0, -5.0, 20.0].map(|x| Vec3::new(x, 0.0, 0.0));
    let mut mesh = Mesh::new(points.to_vec(), vec![[0, 1, 5], [2, 3, 4]]);
    mesh.vertices.push(Vec3::new(0.0, 10.0, 0.0));
    let faces = mesh.faces.clone();
    assert_eq!(
        stitch_seams(&mut mesh.clone(), DEFAULT_SEAM_TOLERANCE).edges_split,
        1,
        "the flat face cannot be split back, so its corner only opens the other's edge"
    );

    let settled = settle(&mut mesh, false);

    assert_eq!(settled.stitched, Stitched::default());
    assert_eq!(mesh.faces, faces);
}

#[test]
fn a_hole_is_left_open() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    mesh.faces.pop();

    settle(&mut mesh, false);

    assert_eq!(diagnose(&mesh).holes, 1, "a hole is closed only when asked");
}

#[test]
fn a_mapped_mesh_keeps_its_seams_and_says_which_faces_turned() {
    let mut mesh = cube_with_a_finer_top(2, 0.0);
    let faces = mesh.faces.len();
    let last = faces - 1;
    mesh.faces[last].swap(1, 2);

    let settled = settle(&mut mesh, true);

    assert_eq!(settled.stitched, Stitched::default());
    assert_eq!(mesh.faces.len(), faces);
    assert_eq!(settled.turned, [last as u32]);
}

#[test]
fn a_two_sided_face_far_above_goes_with_its_height() {
    let mut mesh = cuboid(Vec3::ZERO, Vec3::ONE);
    let first = mesh.vertices.len() as u32;
    (mesh.vertices).extend([Vec3::X, Vec3::Y, Vec3::ZERO].map(|at| at + Vec3::Z * 50.0));
    let face = [first, first + 1, first + 2];
    mesh.faces.extend([face, [face[0], face[2], face[1]]]);

    assert_eq!(settle(&mut mesh, false).doubled.len(), 2);

    let top = mesh.aabb().expect("the cube is left").maxs.z;
    assert!((top - 1.0).abs() < 1e-6, "1 mm tall, not {top}");
}
