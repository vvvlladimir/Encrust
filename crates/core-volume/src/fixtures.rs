use std::sync::Arc;

use core_geometry::{Bvh, Mat3, Mesh, Scalar, Transform, Vec3, cuboid};

use crate::drain::inward;
use crate::{Boolean, HoleSize, HollowSettings, ModelHollow, Shell, combine_exact};

/// The side of [`cube_shell`]'s cube and its wall, mm.
pub(crate) const SHELL_SIDE_MM: Scalar = 20.0;
pub(crate) const SHELL_WALL_MM: Scalar = 2.0;

/// A 20 mm cube with a 2 mm wall about a 16 mm cubic cavity, as a run would keep it.
pub(crate) fn cube_shell(shape: Mat3) -> Shell {
    let (side, wall) = (SHELL_SIDE_MM, SHELL_WALL_MM);
    let faces = cuboid(Vec3::ZERO, Vec3::splat(side)).faces.len();
    let cavity = (Vec3::splat(wall), Vec3::splat(side - wall));
    Shell {
        mesh: Arc::new(sealed((Vec3::ZERO, Vec3::splat(side)), &[cavity])),
        cavity: faces..2 * faces,
        cavity_mm3: (side - 2.0 * wall).powi(3),
        voxel_mm: 0.1,
        coarsened: false,
        shape,
        settings: HollowSettings::for_wall(wall),
    }
}

/// The box from `outer.0` to `outer.1` with each box of `cavities` sealed in it, wound inward
/// as a hollowed model carries its cavity.
pub(crate) fn sealed(outer: (Vec3, Vec3), cavities: &[(Vec3, Vec3)]) -> Mesh {
    let mut mesh = cuboid(outer.0, outer.1);
    for (low, high) in cavities {
        mesh.append(&inward(&cuboid(*low, *high)));
    }
    mesh
}

/// `parts` as one mesh, each keeping its own vertices.
pub(crate) fn joined(parts: &[Mesh]) -> Mesh {
    let mut whole = Mesh::default();
    for part in parts {
        whole.append(part);
    }
    whole
}

/// Two 30 mm cubes 30 mm apart along X, joined through their middles by a 4 mm square bar,
/// nudged off the lattice.
pub(crate) fn dumbbell() -> Mesh {
    let nudge = Vec3::new(0.017, 0.023, 0.031);
    let cube = |x: Scalar| {
        cuboid(
            Vec3::new(x, 0.0, 0.0) + nudge,
            Vec3::new(x + 30.0, 30.0, 30.0) + nudge,
        )
    };
    let bar = cuboid(
        Vec3::new(29.0, 13.0, 13.0) + nudge,
        Vec3::new(61.0, 17.0, 17.0) + nudge,
    );
    combine_exact(&[cube(0.0), bar, cube(60.0)], Boolean::Union)
        .expect("three overlapping boxes unite")
}

/// Drills into `hollow` the hole a click at `point` on the face of `normal` makes, on the model
/// `(mesh, bvh, transform)`; says whether it was new.
pub(crate) fn drained(
    hollow: &mut ModelHollow,
    (mesh, bvh, transform): (&Mesh, &Bvh, Transform),
    (point, normal): (Vec3, Vec3),
    size: HoleSize,
) -> bool {
    let hole = ModelHollow::drain_at(mesh, bvh, point, normal, size, transform);
    hollow.add_hole(hole.expect("the point drains"))
}
