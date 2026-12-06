//! What a cut along a line shows before it is made. What has to hold is that the faces it
//! gives the part are those the cut would, a cap of a ball read against its closed-form area,
//! and that what the skirt round a loop catches is shown with the rest.

use core_csg::Solid;
use core_geometry::{
    CutLine, CutLineError, LineShape, Mesh, Scalar, Vec3, ball, cuboid, cylinder, ring_area,
};
use core_volume::{Cancel, LinePreview, VolumeError, cut_along, preview_along};

fn preview(mesh: &Mesh, points: Vec<Vec3>, shape: LineShape) -> Result<LinePreview, VolumeError> {
    preview_along(mesh, &CutLine { points, shape }, Cancel::never())
}

fn area(mesh: &Mesh, faces: impl IntoIterator<Item = usize>) -> Scalar {
    faces
        .into_iter()
        .map(|face| {
            let [a, b, c] = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
            (b - a).cross(c - a).length() / 2.0
        })
        .sum()
}

/// The share of `mesh`'s surface the preview gives the part.
fn part_share(mesh: &Mesh, shown: &LinePreview) -> Scalar {
    area(mesh, shown.part_faces.iter().copied()) / area(mesh, 0..mesh.faces.len())
}

/// `count` points level round the vertical through the origin at `radius` and height `z`.
fn round(radius: Scalar, z: Scalar, count: usize) -> Vec<Vec3> {
    (0..count)
        .map(|step| {
            let turn = std::f32::consts::TAU * step as Scalar / count as Scalar;
            Vec3::new(radius * turn.cos(), radius * turn.sin(), z)
        })
        .collect()
}

// A sphere's cap past a plane `d` from its centre holds (r - d) / 2r of its surface.
const CAP_SHARE: Scalar = (10.0 - 4.0) / 20.0;

#[test]
fn a_knife_shows_the_cap_past_it_as_the_part() {
    let sphere = ball(Vec3::ZERO, 10.0, 48, 96);
    let line = vec![Vec3::new(4.0, -12.0, 12.0), Vec3::new(4.0, 12.0, 12.0)];
    let shown = preview(
        &sphere,
        line,
        LineShape::Knife {
            toward: Vec3::NEG_Z,
        },
    )
    .expect("it shows");
    let share = part_share(&sphere, &shown);
    assert!(
        (share - CAP_SHARE).abs() < 0.02,
        "the cap past x = 4 is {CAP_SHARE} of the surface, got {share}"
    );
    assert!(shown.film.faces.is_empty(), "a knife spans no film");
}

#[test]
fn a_flat_loop_round_a_ball_shows_its_cap_and_the_film_across_it() {
    let sphere = ball(Vec3::ZERO, 10.0, 48, 96);
    let radius = (100.0_f32 - 16.0).sqrt();
    let shown = preview(&sphere, round(radius, 4.0, 32), LineShape::Loop).expect("it shows");
    let share = part_share(&sphere, &shown);
    assert!(
        (share - CAP_SHARE).abs() < 0.02,
        "the cap above z = 4 is {CAP_SHARE} of the surface, got {share}"
    );
    let flat = shown.line.iter().map(|point| point.truncate());
    let disc = ring_area(flat).abs() / 2.0;
    let film = area(&shown.film, 0..shown.film.faces.len());
    assert!(
        (film - disc).abs() < 0.02 * disc,
        "the flat film covers the loop's {disc} mm², got {film}"
    );
}

#[test]
fn a_loop_shows_the_seam_the_cut_makes_whatever_order_the_faces_are_in() {
    let mut shuffled = ball(Vec3::ZERO, 10.0, 32, 48);
    shuffled.faces.reverse();
    for face in &mut shuffled.faces {
        face.rotate_left(1);
    }
    let radius = (100.0_f32 - 9.0).sqrt();
    let line = CutLine {
        points: round(radius, 3.0, 24),
        shape: LineShape::Loop,
    };
    let shown = preview_along(&shuffled, &line, Cancel::never()).expect("it shows");
    let cut = cut_along(&shuffled, &line, Cancel::never()).expect("it cuts");
    assert_eq!(
        shown.film, cut.seam,
        "the preview breaks ties by index as the cut does"
    );
}

#[test]
fn what_the_skirt_catches_beside_the_loop_is_shown_with_the_rest() {
    // Two 6 mm posts 25 mm tall on a slab; the loop goes round the left one 5 mm from its top,
    // and the skirt round it passes through the right post too.
    let solid = |mesh: &Mesh| Solid::new(mesh).expect("a box is a solid");
    let slab = cuboid(Vec3::ZERO, Vec3::new(30.0, 10.0, 5.0));
    let left = cuboid(Vec3::new(2.0, 2.0, 4.0), Vec3::new(8.0, 8.0, 30.0));
    let right = cuboid(Vec3::new(22.0, 2.0, 4.0), Vec3::new(28.0, 8.0, 30.0));
    let model = solid(&slab)
        .union(&solid(&left))
        .and_then(|joined| joined.union(&solid(&right)))
        .expect("the posts join the slab")
        .mesh();
    let square = vec![
        Vec3::new(2.0, 2.0, 25.0),
        Vec3::new(8.0, 2.0, 25.0),
        Vec3::new(8.0, 8.0, 25.0),
        Vec3::new(2.0, 8.0, 25.0),
    ];
    let shown = preview(&model, square, LineShape::Loop).expect("it shows");
    assert!(
        !shown.part_faces.is_empty(),
        "the left post's top is the part"
    );
    for face in &shown.part_faces {
        let corners = model.faces[*face].map(|corner| model.vertices[corner as usize]);
        assert!(
            corners.iter().all(|corner| corner.x <= 8.0),
            "only the left post, x up to 8 mm, is the part; face {face} is at {corners:?}"
        );
    }
}

#[test]
fn a_line_with_too_few_points_shows_nothing() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let error = preview(
        &block,
        vec![Vec3::ONE],
        LineShape::Knife { toward: Vec3::Z },
    )
    .expect_err("one point");
    assert!(
        matches!(
            error,
            VolumeError::CutLine(CutLineError::TooFewPoints { .. })
        ),
        "{error:?}"
    );
}

#[test]
fn an_empty_mesh_shows_nothing() {
    let line = vec![Vec3::ZERO, Vec3::ONE];
    let error = preview(&Mesh::default(), line, LineShape::Knife { toward: Vec3::Z })
        .expect_err("nothing to show");
    assert!(matches!(error, VolumeError::EmptyMesh), "{error:?}");
}

#[test]
fn a_loop_across_a_hole_shows_nothing() {
    let mut bar = cylinder(Vec3::ZERO, Vec3::new(0.0, 0.0, 40.0), 5.0, 64);
    let wall = (bar.faces.iter())
        .position(|face| {
            let heights = face.map(|at| bar.vertices[at as usize].z);
            heights.contains(&0.0) && heights.contains(&40.0)
        })
        .expect("a bar has walls");
    bar.faces.remove(wall);
    let error = preview(&bar, round(5.0, 30.0, 16), LineShape::Loop).expect_err("open");
    assert!(matches!(error, VolumeError::CutOpen), "{error:?}");
}

#[test]
fn a_preview_given_up_on_is_cancelled() {
    let block = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let line = vec![Vec3::new(4.0, -1.0, 10.0), Vec3::new(4.0, 11.0, 10.0)];
    let asked = || true;
    let error = preview_along(
        &block,
        &CutLine {
            points: line,
            shape: LineShape::Knife {
                toward: Vec3::NEG_Z,
            },
        },
        Cancel::when(&asked),
    )
    .expect_err("given up");
    assert!(matches!(error, VolumeError::Cancelled), "{error:?}");
}
