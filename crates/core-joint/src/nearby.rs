//! What other cuts of one model hold near a seam, so its joint is planned clear of theirs; see
//! `docs/design/joints.md`, "Beside other cuts".

use std::sync::Arc;

use core_geometry::{Aabb, BoundingVolume, Bvh, Mesh, Scalar, Vec3, segment_segment_squared};

use crate::Size;

/// Deepest a fixing reaches into one half from its seam, mm: the longest size a joint is set
/// to with its clearance and floor. A seam or a claim further off cannot be met.
pub const MOST_REACH_MM: Scalar = Size::LONGEST_MM + 2.0;

/// The room one fixing takes across its seam, its wall shared with a neighbour's: a cylinder
/// round its axis, its ends where its socket's floors are, mm.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Claim {
    pub axis: [Vec3; 2],
    pub radius_mm: Scalar,
}

impl Claim {
    /// Whether the two may take some of the same room: their axes come within their radii, and
    /// neither's length, nor the other's along it, lies clear (separating axes).
    pub fn meets(&self, other: &Self) -> bool {
        let apart = self.radius_mm + other.radius_mm;
        segment_segment_squared(self.axis, other.axis) < apart * apart
            && self.overlaps_along(other)
            && other.overlaps_along(self)
    }

    /// Whether `other`, seen along this one's axis, overlaps its length.
    fn overlaps_along(&self, other: &Self) -> bool {
        let [from, to] = self.axis;
        let Some(along) = (to - from).try_normalize() else {
            return true;
        };
        let length = (to - from).length();
        let [near, far] = other.axis.map(|end| (end - from).dot(along));
        // Its end discs reach out across this axis as far as they lean to it.
        let lean = (other.axis[1] - other.axis[0])
            .try_normalize()
            .map_or(1.0, |its| its.cross(along).length());
        let spread = other.radius_mm * lean;
        near.min(far) - spread < length && near.max(far) + spread > 0.0
    }

    fn aabb(&self) -> Aabb {
        let [from, to] = self.axis;
        let round = Vec3::splat(self.radius_mm);
        Aabb::new(from.min(to) - round, from.max(to) + round)
    }
}

/// Other cuts of the same model a seam's joint is planned beside: seams its fixings stop short
/// of, and the room fixings already planned take, each by its cut.
#[derive(Debug, Clone, Default)]
pub struct Nearby {
    pub(crate) walls: Option<Arc<Bvh>>,
    claims: Vec<(usize, Claim)>,
}

impl Nearby {
    /// Beside `walls` and `claims` of the other cuts, as far as they come within
    /// [`MOST_REACH_MM`] of `face`, the seam itself.
    pub fn new(face: &Mesh, walls: &[&Mesh], claims: &[(usize, Claim)]) -> Self {
        let Some(reach) = face.aabb().map(|bounds| bounds.loosened(MOST_REACH_MM)) else {
            return Self::default();
        };
        let mut joined = Mesh::default();
        for wall in walls
            .iter()
            .filter(|wall| wall.aabb().is_some_and(|it| it.intersects(&reach)))
        {
            joined.append(wall);
        }
        Self {
            walls: (!joined.faces.is_empty()).then(|| Arc::new(Bvh::build(&joined))),
            claims: (claims.iter().copied())
                .filter(|(_, claim)| claim.aabb().intersects(&reach))
                .collect(),
        }
    }

    /// The claims of other cuts within reach, each by its cut.
    pub fn claims(&self) -> &[(usize, Claim)] {
        &self.claims
    }

    /// The cut whose fixings take some of the room `claim` would.
    pub(crate) fn taken(&self, claim: &Claim) -> Option<usize> {
        (self.claims.iter())
            .find(|(_, other)| other.meets(claim))
            .map(|(cut, _)| *cut)
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::cuboid;

    use super::*;

    fn upright(x: Scalar) -> Claim {
        Claim {
            axis: [Vec3::new(x, 0.0, -3.0), Vec3::new(x, 0.0, 3.0)],
            radius_mm: 1.5,
        }
    }

    #[test]
    fn claims_meet_closer_than_their_radii_together() {
        assert!(
            upright(0.0).meets(&upright(2.9)),
            "2.9 mm apart, 3 mm of radius"
        );
        assert!(
            !upright(0.0).meets(&upright(3.1)),
            "3.1 mm apart, 3 mm of radius"
        );
    }

    #[test]
    fn claims_end_to_end_meet_only_where_their_ends_cross() {
        let lifted = |z: Scalar| Claim {
            axis: upright(0.0).axis.map(|end| end + Vec3::Z * z),
            ..upright(0.0)
        };
        assert!(!upright(0.0).meets(&lifted(6.1)), "0.1 mm between the ends");
        assert!(upright(0.0).meets(&lifted(5.9)), "0.1 mm into each other");
        let across = Claim {
            axis: [Vec3::new(-5.0, 0.0, 4.6), Vec3::new(5.0, 0.0, 4.6)],
            radius_mm: 1.5,
        };
        assert!(
            !upright(0.0).meets(&across),
            "a bar lying 0.1 mm over the end"
        );
        let lower = Claim {
            axis: across.axis.map(|end| end - Vec3::Z * 0.2),
            ..across
        };
        assert!(
            upright(0.0).meets(&lower),
            "a bar lying 0.1 mm into the end"
        );
    }

    #[test]
    fn what_lies_past_the_reach_of_a_seam_is_left_out() {
        let face = cuboid(Vec3::new(0.0, 0.0, 0.0), Vec3::new(10.0, 10.0, 0.1));
        let far = cuboid(Vec3::splat(100.0), Vec3::splat(110.0));
        let near = cuboid(Vec3::new(0.0, 0.0, 5.0), Vec3::new(10.0, 10.0, 5.1));
        let nearby = Nearby::new(&face, &[&far], &[(3, upright(100.0)), (4, upright(5.0))]);
        assert!(nearby.walls.is_none(), "a seam 90 mm off cannot be reached");
        assert_eq!(
            nearby.taken(&upright(100.0)),
            None,
            "nor a claim 100 mm off"
        );
        assert_eq!(nearby.taken(&upright(6.0)), Some(4));
        assert!(Nearby::new(&face, &[&near], &[]).walls.is_some());
    }
}
