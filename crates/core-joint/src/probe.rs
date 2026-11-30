use core_geometry::{Bvh, Mesh, Ray, Scalar, Vec3};

use crate::seam::Seam;

/// Points round a socket's rim that are sounded, besides its centre.
const RIM_RAYS: usize = 8;

/// A model's material along a ray from the cut, read off one of its meshes.
pub(crate) struct Probe {
    bvh: Bvh,
}

impl Probe {
    pub fn new(mesh: &Mesh) -> Self {
        Self {
            bvh: Bvh::build(mesh),
        }
    }

    /// Distance to the surface along `direction` from `at`.
    pub fn depth(&self, at: Vec3, direction: Vec3) -> Scalar {
        self.bvh
            .raycast(&Ray::new(at, direction))
            .map_or(0.0, |hit| hit.t)
    }

    /// How far past `at` the surface is along `direction`, the seam's normal or against it,
    /// from `at` and from the seam round it at `radius_mm`: the least of them, or the most.
    pub fn sound(
        &self,
        at: Vec3,
        (seam, direction): (&Seam, Vec3),
        radius_mm: Scalar,
        most: bool,
    ) -> Scalar {
        let side = direction.any_orthonormal_vector();
        let up = direction.cross(side);
        let rim = (0..RIM_RAYS).map(|step| {
            let angle = std::f32::consts::TAU * step as Scalar / RIM_RAYS as Scalar;
            seam.onto(at + (side * angle.cos() + up * angle.sin()) * radius_mm)
        });
        let depths = std::iter::once(at)
            .chain(rim)
            .map(|from| (from - at).dot(direction) + self.depth(from, direction));
        if most {
            depths.fold(0.0, Scalar::max)
        } else {
            depths.fold(Scalar::MAX, Scalar::min)
        }
    }
}
