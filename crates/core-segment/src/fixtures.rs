//! Bodies with known parts, made whole by an exact union so their joins are real folds.

use core_csg::Solid;
use core_geometry::{Mesh, SCULPTED_MM, Scalar, Vec2, Vec3, ball, revolve, roughened, turns};

/// A rod of `radius` from `from` to `to` in rings 1 mm apart, as a sculpt's faces run, not
/// one face its whole length.
pub fn rod(from: Vec3, to: Vec3, radius: Scalar, segments: usize) -> Mesh {
    let length = from.distance(to);
    let steps = length.ceil().max(1.0) as usize;
    let rings: Vec<(Scalar, Scalar)> = (0..=steps)
        .map(|step| (length * step as Scalar / steps as Scalar, radius))
        .collect();
    let circle: Vec<Vec2> = turns(segments).collect();
    revolve(from, to - from, &rings, &circle)
}

/// The middle of `face` of `mesh`, the mean of its corners.
pub fn middle(mesh: &Mesh, face: usize) -> Vec3 {
    let [a, b, c] = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
    (a + b + c) / 3.0
}

/// A round bar along X from the origin, 40 mm long and 10 mm across, a ring every millimetre.
pub fn bar() -> Mesh {
    rod(Vec3::ZERO, Vec3::X * 40.0, 5.0, 32)
}

/// `meshes` made one closed body by an exact union.
pub fn united(meshes: &[Mesh]) -> Mesh {
    let solids: Vec<Solid> = (meshes.iter())
        .map(|mesh| Solid::new(mesh).expect("a primitive is a closed solid"))
        .collect();
    Solid::union_all(&solids)
        .expect("closed solids unite")
        .mesh()
}

/// Two balls of radius 10 mm, centres at x = ±20 mm, on a rod of radius 3 mm along X, in
/// faces about half a millimetre across, roughened as a sculpt's are.
pub fn dumbbell() -> Mesh {
    dumbbell_roughened(10)
}

/// [`dumbbell`] roughened by `seed`.
pub fn dumbbell_roughened(seed: u32) -> Mesh {
    let along = |x: Scalar| Vec3::X * x;
    united(&[
        roughened(ball(along(-20.0), 10.0, 64, 96), SCULPTED_MM, seed),
        roughened(ball(along(20.0), 10.0, 64, 96), SCULPTED_MM, seed + 1),
        roughened(
            rod(along(-15.0), along(15.0), 3.0, 48),
            SCULPTED_MM,
            seed + 2,
        ),
    ])
}

/// A hub of radius 10 mm, 10 mm tall about the origin, with four arms of radius 2.5 mm
/// reaching 30 mm out along ±X and ±Y.
pub fn star() -> Mesh {
    let mut bodies = vec![rod(
        Vec3::new(0.0, 0.0, -5.0),
        Vec3::new(0.0, 0.0, 5.0),
        10.0,
        64,
    )];
    for out in [Vec3::X, Vec3::NEG_X, Vec3::Y, Vec3::NEG_Y] {
        bodies.push(rod(out * 5.0, out * 30.0, 2.5, 24));
    }
    united(&bodies)
}
