//! The surface a cut runs along, over the plane its halves pull apart square to; see
//! `docs/design/joints.md`, "A curved seam".

use std::sync::Arc;

use core_geometry::{Bvh, Cut, Mesh, Plane, Ray, Scalar, Vec3, faces_on};

use crate::error::JointError;

/// Under this cosine to the way the halves pull apart, a face of a seam stands square to it.
const SQUARE_COS: Scalar = 1e-3;

/// The most of a seam that may face the other way and still come apart: slivers at its rim,
/// where the line it was cut along doubles back on itself, not a fold.
const TURNED_SHARE: Scalar = 0.02;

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

    /// A cut along `surface` whose halves pull apart along `toward`, into the upper half.
    /// [`JointError::NotRelief`] where some of it faces along `toward` and some against it,
    /// or none of it either way: the halves would not come straight apart along one line.
    pub fn curved(toward: Vec3, surface: &Mesh) -> Result<Self, JointError> {
        let normal = toward.try_normalize().ok_or(JointError::NotRelief)?;
        let (mut along, mut against) = (0.0, 0.0);
        for triangle in surface.triangles() {
            let turned = triangle.normal_unnormalized();
            let cos = turned.normalize_or_zero().dot(normal);
            if cos > SQUARE_COS {
                along += turned.length();
            } else if cos < -SQUARE_COS {
                against += turned.length();
            }
        }
        let one_way = along.min(against) <= TURNED_SHARE * along.max(against);
        let point = surface.aabb().map(|bounds| bounds.center());
        match point {
            Some(point) if one_way && along.max(against) > 0.0 => Ok(Self {
                plane: Plane { point, normal },
                surface: Some(Arc::new(Bvh::build(surface))),
            }),
            _ => Err(JointError::NotRelief),
        }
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
        let down = surface.raycast(&Ray::new(at, -normal)).map(|hit| -hit.t);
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

    /// `below` and `above`, cut apart along the seam, as the halves of a cut: the faces of
    /// `below` lying on the seam last, as its cap.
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
