//! The surface a cut runs along, over the plane its halves pull apart square to; see
//! `docs/design/joints.md`, "A curved seam".

use std::sync::{Arc, OnceLock};

use core_geometry::{Bvh, Cut, Mesh, Plane, Ray, Scalar, Vec3, faces_on};

use crate::apart::Apart;
use crate::error::JointError;
use crate::nearby::MOST_REACH_MM;
use crate::settings::{JointKind, Joints};

mod pull;

/// How far out from a seam's own way, degrees, and how many round, other ways it comes apart
/// along are tried at, for the one the model leaves the parts most room on.
const RINGS_DEG: [Scalar; 3] = [8.0, 16.0, 24.0];
const AROUND: usize = 8;

/// Points round a fixing's rim the seam's rise under it is read at.
const RIM_POINTS: usize = 8;

/// The surface a cut runs along: a plane, or a surface one height over the plane its halves
/// pull apart square to, so every fixing stands the same way.
#[derive(Debug, Clone)]
pub struct Seam {
    /// The plane the halves pull apart square to, its normal into the upper half.
    pub plane: Plane,
    /// The surface itself, where it is not the plane.
    surface: Option<Arc<Bvh>>,
}

impl Seam {
    /// A flat cut along `plane`.
    pub fn flat(plane: Plane) -> Self {
        Self {
            plane,
            surface: None,
        }
    }

    /// A cut along `surface` whose part, the upper half, lies along `toward`, pulled apart the
    /// way it comes apart; [`JointError::NotRelief`] where no way on `toward`'s side does.
    pub fn curved(toward: Vec3, surface: &Mesh) -> Result<Self, JointError> {
        let toward = toward.try_normalize().ok_or(JointError::NotRelief)?;
        let normals: Vec<Vec3> = (surface.triangles())
            .map(|triangle| triangle.normal_unnormalized())
            .collect();
        let normal = pull::pull(&normals, toward).ok_or(JointError::NotRelief)?;
        let point = surface.aabb().map(|bounds| bounds.center());
        let point = point.ok_or(JointError::NotRelief)?;
        Ok(Self {
            plane: Plane { point, normal },
            surface: Some(Arc::new(Bvh::build(surface))),
        })
    }

    /// The same seam seen from the other half, which is then the one below it.
    pub(crate) fn turned(&self) -> Self {
        let Plane { point, normal } = self.plane;
        Self {
            plane: Plane {
                point,
                normal: -normal,
            },
            surface: self.surface.clone(),
        }
    }

    /// The seam as the half that carries what goes into the other sees it, `flipped` where
    /// that is the upper.
    pub(crate) fn seen(&self, flipped: bool) -> Self {
        if flipped { self.turned() } else { self.clone() }
    }

    /// The direction and free travel used by both preview and construction.
    pub(crate) fn for_joint(
        &self,
        cut: &Cut,
        joints: &Joints,
        assembled: &OnceLock<(Self, Scalar)>,
    ) -> (Self, Scalar) {
        let stands_out = !matches!(
            joints.kind,
            None | Some(JointKind::Dovetail | JointKind::Magnets)
        );
        let Some(surface) = self.surface.as_deref().filter(|_| stands_out) else {
            return (self.seen(joints.is_flipped()), Scalar::INFINITY);
        };
        let (seam, free_mm) = assembled.get_or_init(|| {
            let ways = self.ways(cut);
            let apart = Apart::of((&cut.below, &cut.above));
            let (at, free_mm) = apart.roomiest(surface, &ways, MOST_REACH_MM);
            (self.along(ways[at]), free_mm)
        });
        (seam.seen(joints.is_flipped()), *free_mm)
    }

    fn ways(&self, cut: &Cut) -> Vec<Vec3> {
        let own = self.plane.normal;
        let first = cut.below.faces.len().saturating_sub(cut.cap_faces);
        let normals: Vec<Vec3> = (first..cut.below.faces.len())
            .filter_map(|index| cut.below.triangle(index))
            .map(|triangle| triangle.normal_unnormalized())
            .collect();
        let (u, v) = self.plane.basis();
        let mut ways = vec![own];
        for ring in RINGS_DEG {
            let (sin, cos) = ring.to_radians().sin_cos();
            for step in 0..AROUND {
                let turn = std::f32::consts::TAU * step as Scalar / AROUND as Scalar;
                let way = (own * cos + (u * turn.cos() + v * turn.sin()) * sin).normalize();
                if pull::comes_apart(&normals, way) {
                    ways.push(way);
                }
            }
        }
        ways
    }

    /// The same seam with its halves pulled apart along `normal`.
    fn along(&self, normal: Vec3) -> Self {
        Self {
            plane: Plane {
                point: self.plane.point,
                normal,
            },
            surface: self.surface.clone(),
        }
    }

    /// Whether the seam follows a drawn surface rather than its plane.
    pub fn is_curved(&self) -> bool {
        self.surface.is_some()
    }

    /// How far the seam stands along the normal over `at`, a point of the plane, mm.
    pub(crate) fn height_at(&self, at: Vec3) -> Scalar {
        let Some(surface) = &self.surface else {
            return 0.0;
        };
        let normal = self.plane.normal;
        let up = surface.raycast(&Ray::new(at, normal)).map(|hit| hit.t);
        // No further than the hit above, past which the one below is not the nearer.
        let down = surface
            .raycast_within(&Ray::new(at, -normal), up.unwrap_or(Scalar::INFINITY))
            .map(|hit| -hit.t);
        match (up, down) {
            (Some(up), Some(down)) if -down < up => down,
            (Some(up), _) => up,
            (None, Some(down)) => down,
            // Past the seam's edge, or through a crack between two of its faces.
            (None, None) => surface
                .closest(at)
                .map_or(0.0, |closest| (closest.point - at).dot(normal)),
        }
    }

    /// `point` set down on the seam along the normal.
    pub(crate) fn onto(&self, point: Vec3) -> Vec3 {
        if self.surface.is_none() {
            return point;
        }
        let base = self.base(point);
        base + self.plane.normal * self.height_at(base)
    }

    /// `point` set down on the plane.
    fn base(&self, point: Vec3) -> Vec3 {
        let normal = self.plane.normal;
        point - normal * (point - self.plane.point).dot(normal)
    }

    /// How far the seam rises or falls round `at`, on it, within `radius_mm` of it, mm: what
    /// a socket's mouth and a pin's foot are carried past to meet it all round.
    pub(crate) fn rise_round(&self, at: Vec3, radius_mm: Scalar) -> Scalar {
        if self.surface.is_none() {
            return 0.0;
        }
        let (u, v) = self.plane.basis();
        let base = self.base(at);
        let middle = self.height_at(base);
        (0..RIM_POINTS)
            .map(|step| {
                let angle = std::f32::consts::TAU * step as Scalar / RIM_POINTS as Scalar;
                let rim = base + (u * angle.cos() + v * angle.sin()) * radius_mm;
                (self.height_at(rim) - middle).abs()
            })
            .fold(0.0, Scalar::max)
    }

    /// `below` and `above`, cut apart along a curved seam, as the halves of a cut: the faces
    /// of `below` lying on it last, as its cap. A flat seam leaves the cap empty.
    pub(crate) fn halves(&self, mut below: Mesh, above: Mesh) -> Cut {
        let on = match &self.surface {
            Some(surface) => faces_on(&below, surface.as_ref()),
            None => vec![None; below.faces.len()],
        };
        let (mut cap, mut rest): (Vec<_>, Vec<_>) = (Vec::new(), Vec::new());
        for (face, on) in below.faces.iter().zip(&on) {
            if on.is_some() {
                cap.push(*face);
            } else {
                rest.push(*face);
            }
        }
        let cap_faces = cap.len();
        rest.extend(cap);
        below.faces = rest;
        Cut {
            below,
            above,
            open_loops: 0,
            cap_faces,
        }
    }
}
