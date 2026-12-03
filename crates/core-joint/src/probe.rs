use std::fmt;
use std::sync::{Arc, OnceLock};

use core_geometry::{Bvh, Mesh, Ray, Scalar, Vec3};

use crate::seam::Seam;

/// Points round a ring that are sounded, at least, and how far apart they are at most, mm: no
/// wider than a wall, so a side that comes in between two of them is not missed.
const RIM_RAYS: usize = 8;
const APART_MM: Scalar = 0.8;

/// The meshes a cut's joint sounds, each made ready on its first ask, so a cut asked one
/// joint after another sounds the same ones.
#[derive(Default)]
pub(crate) struct Probes {
    printed: OnceLock<Arc<Probe>>,
    solid: OnceLock<Arc<Probe>>,
}

impl Probes {
    /// What prints.
    pub fn printed(&self, printed: &Mesh) -> Arc<Probe> {
        Arc::clone(self.printed.get_or_init(|| Arc::new(Probe::new(printed))))
    }

    /// The model's material: its outside where what prints is a shell of it.
    pub fn material(&self, printed: &Mesh, solid: Option<&Mesh>) -> Arc<Probe> {
        match solid {
            Some(solid) => Arc::clone(self.solid.get_or_init(|| Arc::new(Probe::new(solid)))),
            None => self.printed(printed),
        }
    }
}

impl fmt::Debug for Probes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Probes")
            .field("printed", &self.printed.get().is_some())
            .field("solid", &self.solid.get().is_some())
            .finish()
    }
}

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

    /// How far past `at` the surface is along `direction`, from `at` and a ring at `radius_mm`
    /// whose rays lean in by `lean` a millimetre as a socket's side: the least, or the most.
    pub fn sound(
        &self,
        at: Vec3,
        (seam, direction): (&Seam, Vec3),
        (radius_mm, lean): (Scalar, Scalar),
        most: bool,
    ) -> Scalar {
        let side = direction.any_orthonormal_vector();
        let up = direction.cross(side);
        let round_mm = std::f32::consts::TAU * radius_mm;
        let rays = RIM_RAYS.max((round_mm / APART_MM).ceil() as usize);
        let rim = (0..rays).map(|step| {
            let angle = std::f32::consts::TAU * step as Scalar / rays as Scalar;
            let out = side * angle.cos() + up * angle.sin();
            let leant = (direction - out * lean).normalize();
            (seam.onto(at + out * radius_mm), leant)
        });
        let depths = std::iter::once((at, direction))
            .chain(rim)
            .map(|(from, along)| {
                (from - at).dot(direction) + self.depth(from, along) * along.dot(direction)
            });
        if most {
            depths.fold(0.0, Scalar::max)
        } else {
            depths.fold(Scalar::MAX, Scalar::min)
        }
    }
}
