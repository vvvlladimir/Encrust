use crate::{DEFAULT_WELD_TOLERANCE, Mesh, Scalar, Vec2, Vec3, cuboid, extrude, weld};

/// The unit cube with its top cut into `n` by `n` squares whose corners the sides do not
/// share: every rim edge of the sides has `n - 1` vertices of the top standing on it.
pub(crate) fn cube_with_a_finer_top(n: u32, lift_mm: Scalar) -> Mesh {
    let mut mesh = cuboid(Vec3::ZERO, Vec3::ONE);
    let vertices = mesh.vertices.clone();
    mesh.faces
        .retain(|face| face.iter().any(|&corner| vertices[corner as usize].z < 0.5));
    let first = mesh.vertices.len() as u32;
    let at = |i: u32, j: u32| first + j * (n + 1) + i;
    for j in 0..=n {
        for i in 0..=n {
            let rim = i == 0 || j == 0 || i == n || j == n;
            let corner = (i == 0 || i == n) && (j == 0 || j == n);
            let outward = if rim && !corner { lift_mm } else { 0.0 };
            mesh.vertices.push(Vec3::new(
                i as Scalar / n as Scalar,
                j as Scalar / n as Scalar,
                1.0 + outward,
            ));
        }
    }
    for j in 0..n {
        for i in 0..n {
            mesh.faces.push([at(i, j), at(i + 1, j), at(i + 1, j + 1)]);
            mesh.faces.push([at(i, j), at(i + 1, j + 1), at(i, j + 1)]);
        }
    }
    weld(&mesh, DEFAULT_WELD_TOLERANCE).mesh
}

/// A 10 mm cube with an open triangle of 0.5 mm² floating beside it.
pub(crate) fn cube_and_a_speck() -> Mesh {
    let mut mesh = cuboid(Vec3::ZERO, Vec3::splat(10.0));
    let first = mesh.vertices.len() as u32;
    mesh.vertices.extend([
        Vec3::new(20.0, 0.0, 0.0),
        Vec3::new(21.0, 0.0, 0.0),
        Vec3::new(20.0, 1.0, 0.0),
    ]);
    mesh.faces.push([first, first + 1, first + 2]);
    mesh
}

/// How far a [`knee`]'s bend reaches round, mm of its middle line per radian.
const KNEE_BEND_MM: Scalar = 4.0;

/// The point of a [`knee`] `along_mm` down its middle line, `across_mm` along Y and `up_mm`
/// toward the inside of the bend.
pub(crate) fn on_knee(along_mm: Scalar, across_mm: Scalar, up_mm: Scalar) -> Vec3 {
    let turn = 150f32.to_radians();
    if along_mm <= 0.0 {
        return Vec3::new(along_mm, across_mm, up_mm);
    }
    let round_mm = along_mm.min(KNEE_BEND_MM * turn);
    let angle = round_mm / KNEE_BEND_MM;
    let from_axis = KNEE_BEND_MM - up_mm;
    let on = Vec3::new(
        angle.sin() * from_axis,
        across_mm,
        KNEE_BEND_MM - angle.cos() * from_axis,
    );
    on + Vec3::new(turn.cos(), 0.0, turn.sin()) * (along_mm - round_mm)
}

/// A square bar 6 mm across, 20 mm along X, bent 150° round a 4 mm radius toward +Z, then
/// 20 mm on: a knee, round which a loop overlaps itself seen along its normal.
pub(crate) fn knee() -> Mesh {
    let along: Vec<Scalar> = (0..=160)
        .map(|step| -20.0 + step as Scalar * 0.25)
        .collect();
    let across: Vec<Scalar> = (0..=12).map(|step| -3.0 + step as Scalar * 0.5).collect();
    let points: Vec<Vec2> = (along.iter())
        .flat_map(|x| across.iter().map(|y| Vec2::new(*x, *y)))
        .collect();
    let row = across.len() as u32;
    let cap: Vec<[u32; 3]> = (0..along.len() as u32 - 1)
        .flat_map(|i| (0..row - 1).map(move |j| (i * row + j, (i + 1) * row + j)))
        .flat_map(|(a, b)| [[a, b, b + 1], [a, b + 1, a + 1]])
        .collect();
    let count = points.len();
    let lift = |point: Vec2, up_mm: Scalar| on_knee(point.x, point.y, up_mm);
    extrude(&points, &cap, lift, &vec![-3.0; count], &vec![3.0; count])
}
