use core_geometry::{Mesh, Quat, Scalar, Vec3};

/// Rings closer together than this are the same ring, and the band between them would be
/// a strip of zero-area faces. Well under the pitch of any printable panel.
pub const RING_EPSILON_MM: Scalar = 1e-4;

/// One circle of a tube: where along the tube it sits, and how wide it is there.
#[derive(Debug, Clone, Copy)]
pub struct Ring {
    /// Distance from the top of the tube along its axis, millimetres. Negative above it,
    /// which is where a sphere tip reaches.
    pub along_mm: Scalar,
    pub radius_mm: Scalar,
}

/// How many rings a rounded end is drawn with, the tube's own last ring among them. At a
/// bend the outside of the joint is these ends, so they are drawn round; see ADR 0341.
pub const DOME_RINGS: u32 = 6;

/// A straight run of a support: an axis, the circles along it and what closes its top.
pub struct Tube {
    pub top: Vec3,
    pub direction: Vec3,
    pub rings: Vec<Ring>,
    /// Sides the ring polygon is drawn with, which is what makes a foot a cube or a
    /// prism rather than a cylinder.
    pub sides: usize,
    /// What closes the top: the tip cone's apex for a tube that starts at a contact, the
    /// pole of its dome for one that starts at a joint.
    pub apex: Option<Vec3>,
    /// The pole of a rounded bottom, for a tube that ends at a joint.
    pub tail: Option<Vec3>,
    /// Height of the level its lower end is cut on, mm: the top of its foot or raft less the
    /// bite, or the plate (ADR 0491).
    pub floor_z: Option<Scalar>,
}

/// A tube with nothing in it, for a strut of no length.
pub fn empty_tube(top: Vec3) -> Tube {
    Tube {
        top,
        direction: -Vec3::Z,
        rings: Vec::new(),
        sides: 3,
        apex: None,
        tail: None,
        floor_z: None,
    }
}

/// How far past where its axis meets a level a tube running `direction` runs on for all of its
/// last ring of `radius_mm` to be under that level, mm.
pub fn under_level_mm(direction: Vec3, radius_mm: Scalar) -> Scalar {
    radius_mm * direction.truncate().length() / descent(direction)
}

/// How far along a tube from `top` running `direction` its axis meets the level `floor_z`, mm.
pub fn along_to_level_mm(top: Vec3, direction: Vec3, floor_z: Scalar) -> Scalar {
    (top.z - floor_z) / descent(direction)
}

/// How much height a tube running `direction` loses per mm along it, kept off zero.
pub fn descent(direction: Vec3) -> Scalar {
    (-direction.z).max(Scalar::EPSILON)
}

/// The rings of a dome a tube of `radius_mm` starts under, down to its full width at the
/// top of the tube. The pole, `radius_mm` back along the axis, is the tube's apex.
pub fn dome(rings: &mut Vec<Ring>, radius_mm: Scalar) {
    for step in 1..=DOME_RINGS {
        let angle = std::f32::consts::FRAC_PI_2 * step as Scalar / DOME_RINGS as Scalar;
        push(rings, -radius_mm * angle.cos(), radius_mm * angle.sin());
    }
}

/// The rings that round a tube of `radius_mm` off below `along_mm`, where its body ends.
/// The pole, `radius_mm` further along the axis, is the tube's tail.
pub fn round_off(rings: &mut Vec<Ring>, along_mm: Scalar, radius_mm: Scalar) {
    for step in 0..DOME_RINGS {
        let angle = std::f32::consts::FRAC_PI_2 * step as Scalar / DOME_RINGS as Scalar;
        push(
            rings,
            radius_mm.mul_add(angle.sin(), along_mm),
            radius_mm * angle.cos(),
        );
    }
}

/// Rings of a ball whose top sits `bite_mm` above the contact along the tube's axis; the poles
/// are left out: the sweep's cap is the top and the bottom is inside the segment under it.
pub fn ball(rings: &mut Vec<Ring>, bite_mm: Scalar, radius_mm: Scalar, steps: u32) {
    for step in 1..steps {
        let angle = std::f32::consts::PI * step as Scalar / steps as Scalar;
        push(
            rings,
            radius_mm.mul_add(1.0 - angle.cos(), -bite_mm),
            radius_mm * angle.sin(),
        );
    }
}

/// Adds a ring, never above the one before it and never twice in the same place.
pub fn push(rings: &mut Vec<Ring>, along_mm: Scalar, radius_mm: Scalar) {
    let along_mm = rings
        .last()
        .map_or(along_mm, |last: &Ring| along_mm.max(last.along_mm));
    let same = rings.last().is_some_and(|last: &Ring| {
        (last.along_mm - along_mm).abs() < RING_EPSILON_MM
            && (last.radius_mm - radius_mm).abs() < RING_EPSILON_MM
    });
    if !same {
        rings.push(Ring {
            along_mm,
            radius_mm,
        });
    }
}

/// The two unit vectors a tube's circles are drawn in: the plate's own axes turned the least
/// way from straight down, so tubes meeting at a shallow angle line their facets up.
pub fn frame(direction: Vec3) -> (Vec3, Vec3) {
    let turn = Quat::from_rotation_arc(-Vec3::Z, direction);
    (turn * Vec3::X, turn * Vec3::Y)
}

/// Turns one tube into a closed solid: a cap on top, a band between each pair of rings,
/// and a flat disc or a rounded end underneath. Every edge ends up in exactly two faces.
pub fn sweep(mesh: &mut Mesh, tube: &Tube) {
    let Some(&bottom) = tube.rings.last() else {
        return;
    };
    if tube.rings.len() < 2 && tube.apex.is_none() {
        return;
    }

    let facets = tube.sides;
    let (across, up) = frame(tube.direction);
    let first = mesh.vertices.len() as u32;

    mesh.vertices.push(
        tube.apex
            .unwrap_or(tube.top + tube.direction * tube.rings[0].along_mm),
    );
    let last = tube.rings.len() - 1;
    for ring in &tube.rings {
        let center = tube.top + tube.direction * ring.along_mm;
        for facet in 0..facets {
            let angle = std::f32::consts::TAU * facet as Scalar / facets as Scalar;
            let offset = (across * angle.cos() + up * angle.sin()) * ring.radius_mm;
            mesh.vertices.push(center + offset);
        }
    }
    let bottom_center = mesh.vertices.len() as u32;
    mesh.vertices.push(
        tube.tail
            .unwrap_or(tube.top + tube.direction * bottom.along_mm),
    );

    let cap = first;
    let ring_at = |index: usize, facet: usize| -> u32 {
        first + 1 + (index * facets + facet % facets) as u32
    };
    for facet in 0..facets {
        mesh.faces
            .push([cap, ring_at(0, facet), ring_at(0, facet + 1)]);
    }

    for upper in 0..tube.rings.len().saturating_sub(1) {
        let lower = upper + 1;
        for facet in 0..facets {
            mesh.faces.push([
                ring_at(upper, facet),
                ring_at(lower, facet),
                ring_at(upper, facet + 1),
            ]);
            mesh.faces.push([
                ring_at(upper, facet + 1),
                ring_at(lower, facet),
                ring_at(lower, facet + 1),
            ]);
        }
    }

    for facet in 0..facets {
        mesh.faces.push([
            bottom_center,
            ring_at(last, facet + 1),
            ring_at(last, facet),
        ]);
    }
    cut_level(&mut mesh.vertices[first as usize..], tube);
}

/// Lays `tube`'s end, drawn as `vertices`, in its `floor_z`: each vertex under it slides back
/// up the axis, staying on the wall, so the end is the wall's own section there.
fn cut_level(vertices: &mut [Vec3], tube: &Tube) {
    let Some(floor_z) = tube.floor_z else {
        return;
    };
    let down = descent(tube.direction);
    if down <= Scalar::EPSILON {
        return;
    }
    for vertex in vertices.iter_mut().filter(|vertex| vertex.z < floor_z) {
        *vertex -= tube.direction * ((floor_z - vertex.z) / down);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tube_leaning_a_little_any_way_keeps_its_facets_where_a_plumb_one_has_them() {
        for step in 0..8 {
            let azimuth = std::f32::consts::TAU * step as Scalar / 8.0;
            let direction = Vec3::new(0.2 * azimuth.cos(), 0.2 * azimuth.sin(), -1.0).normalize();
            let (across, up) = frame(direction);

            assert!(
                across.dot(Vec3::X) > 0.97 && up.dot(Vec3::Y) > 0.97,
                "leaning 11 degrees towards {azimuth} rad turns the polygon by as little, got {across} {up}"
            );
            assert!(
                (-direction).cross(across).distance(up) < 1e-5,
                "and it still runs the same way round its axis"
            );
        }
    }
}
