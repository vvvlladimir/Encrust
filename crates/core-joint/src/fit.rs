//! What a cut face takes of the joint asked, told before it is built and after; see
//! `docs/design/joints.md`, "What fits".

use std::fmt;

use std::sync::{Arc, OnceLock};

use core_geometry::{Bvh, Cut, Mesh, Ray, Scalar, Vec3};
use serde::Serialize;

use crate::apart::Apart;
use crate::error::JointError;
use crate::join::{Planned, planned_on};
use crate::nearby::{Claim, MOST_REACH_MM, Nearby};
use crate::probe::Probes;
use crate::seam::Seam;
use crate::settings::{JointKind, Joints};
use crate::site::{Face, Site};
use crate::size::Size;

/// What a cut face takes of the joint asked.
#[derive(Debug, Clone, PartialEq, Default, Serialize)]
pub struct Fit {
    /// Fixings asked over every piece of the face, or pieces of it a key was asked round.
    pub asked: usize,
    /// Pins, dowels or magnets put in, or pieces of the face a key runs round.
    pub placed: usize,
    /// Separate pieces of the cut face too small or too thin through to take any.
    pub bare: usize,
    /// What is built otherwise than asked.
    pub changes: Vec<Change>,
    /// The largest sizes that fit, where the one asked does not.
    pub most: Vec<Most>,
    /// Whether the sizes of `most` fit only all together, rather than any one of them alone.
    pub together: bool,
    /// Where each fixing stands, or was asked to stand and cannot; none for a key or a
    /// dovetail.
    pub spots: Vec<Spot>,
    /// How long a metal rod to cut for each pair of holes, mm, in the order of `spots`.
    pub rods_mm: Vec<Scalar>,
    /// The room each fixing put in takes, for other cuts' joints to keep clear of.
    #[serde(skip)]
    pub claims: Vec<Claim>,
}

/// Where a fixing stands on the seam, or why it cannot stand where it was asked to.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Spot {
    pub at_mm: Vec3,
    pub refused: Option<Refusal>,
    /// The fixing's diameter and length as built, mm; none where it is refused.
    pub size_mm: Option<[Scalar; 2]>,
}

/// Why a fixing cannot stand where it was asked to.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Refusal {
    /// The point is off the cut face.
    OffFace,
    /// Too little resin would be left between its socket and the edge of the face.
    AtEdge,
    /// Too near another fixing.
    Crowded,
    /// A half is not deep enough for it there.
    Shallow,
    /// The joint of another cut, by its place among the cuts, takes the room it needs.
    Taken { cut: usize },
}

impl fmt::Display for Refusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::OffFace => "it is off the cut face",
            Self::AtEdge => "it is too near the edge of the cut face",
            Self::Crowded => "it is too near another fixing",
            Self::Shallow => "the model is not deep enough there",
            Self::Taken { cut } => return write!(f, "the joint of cut {} is in its way", cut + 1),
        })
    }
}

/// What of a joint is built otherwise than asked.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(tag = "change", rename_all = "kebab-case")]
pub enum Change {
    /// A size is built smaller, at the least where pieces differ.
    Smaller {
        size: Size,
        asked_mm: Scalar,
        built_mm: Scalar,
    },
    /// Less resin than usual is left round a socket or a groove.
    ThinWall { wall_mm: Scalar },
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Smaller {
                size,
                asked_mm,
                built_mm,
            } => write!(
                f,
                "{} {built_mm:.2} mm, not the {asked_mm:.2} mm asked",
                size.named()
            ),
            Self::ThinWall { wall_mm } => write!(f, "only {wall_mm:.1} mm of wall round it"),
        }
    }
}

/// The largest one size may be for the joint to fit.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Most {
    pub size: Size,
    pub mm: Scalar,
}

impl fmt::Display for Most {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} up to {:.1} mm", self.size.named(), self.mm)
    }
}

/// What a joint would look like on its seam, in the halves' own space.
#[derive(Debug, Clone, Default)]
pub struct Shown {
    /// The fixings that go in, as built.
    pub stands: Mesh,
    /// Fixings as asked on the pieces of the face that take none.
    pub refused: Mesh,
}

/// A cut to be joined, asked what it takes of one joint after another without building any.
#[derive(Debug)]
pub struct Joinable {
    pub(crate) cut: Cut,
    pub(crate) seam: Seam,
    pub(crate) printed: Arc<Mesh>,
    pub(crate) solid: Option<Mesh>,
    /// The cut face, read on the first ask.
    pub(crate) face: OnceLock<Bvh>,
    pub(crate) probes: Probes,
    /// The seam turned to the way the parts go together furthest, and how far, mm, read on
    /// the first ask.
    pub(crate) assembled: OnceLock<(Seam, Scalar)>,
}

impl Joinable {
    /// The faces the cut closed the lower half with, in the halves' own space.
    pub fn face(&self) -> Mesh {
        let below = &self.cut.below;
        let from = below.faces.len().saturating_sub(self.cut.cap_faces);
        let mut face = Mesh::default();
        for corners in &below.faces[from..] {
            let first = face.vertices.len() as u32;
            face.vertices
                .extend(corners.map(|corner| below.vertices[corner as usize]));
            face.faces.push([first, first + 1, first + 2]);
        }
        face
    }

    /// Where `ray` meets the cut face.
    pub fn face_under(&self, ray: &Ray) -> Option<Vec3> {
        let face = self.face.get_or_init(|| Bvh::build(&self.face()));
        let hit = face.raycast(ray)?;
        Some(ray.origin + ray.direction * hit.t)
    }

    /// What `joints` comes to on this cut beside the `nearby` cuts, and how it looks; errors as
    /// [`Joints::check`], [`JointError::NotFlat`] and [`JointError::Blocked`] say.
    pub fn fit(&self, joints: &Joints, nearby: &Nearby) -> Result<(Fit, Shown), JointError> {
        joints.check()?;
        let (seam, free_mm) = self.seam_for(joints);
        let seam = seam.seen(joints.is_flipped());
        let face = self.face_seen(&seam, nearby, (joints, free_mm))?;
        let Some(site) = Site::of(face, joints.kind)? else {
            return Ok(Default::default());
        };
        let found = site.find(joints);
        Ok((site.fit(joints, &found), site.shown(joints, &found)))
    }

    /// What `joints` builds into the halves beside the `nearby` cuts, as [`Joinable::fit`] reads
    /// it, for [`crate::work_planned`]; [`Joinable::fit`]'s errors.
    pub fn planned(&self, joints: &Joints, nearby: &Nearby) -> Result<(Planned, Fit), JointError> {
        joints.check()?;
        let (seam, free_mm) = self.seam_for(joints);
        let seam = seam.seen(joints.is_flipped());
        planned_on(self.face_seen(&seam, nearby, (joints, free_mm))?, joints)
    }

    /// The seam `joints` goes in along, and how far the halves go together along it before
    /// they meet, mm: what stands out of a curved seam goes in the way the model leaves it
    /// most room, a plane through the whole piece parting it into half-spaces.
    fn seam_for(&self, joints: &Joints) -> (&Seam, Scalar) {
        let stands_out = !matches!(
            joints.kind,
            None | Some(JointKind::Dovetail | JointKind::Magnets)
        );
        let Some(surface) = self.seam.surface().filter(|_| stands_out) else {
            return (&self.seam, MOST_REACH_MM);
        };
        let (seam, free_mm) = self.assembled.get_or_init(|| {
            let ways = self.seam.ways(&self.face());
            let apart = Apart::of((&self.cut.below, &self.cut.above));
            let (at, free_mm) = apart.roomiest(surface, &ways, MOST_REACH_MM);
            (self.seam.along(ways[at]), free_mm)
        });
        (seam, *free_mm)
    }

    /// The face as `joints` reads it, seen from `seam`'s side; [`JointError::Blocked`] where
    /// a key would stand out further than the halves go together.
    fn face_seen<'a>(
        &'a self,
        seam: &'a Seam,
        nearby: &'a Nearby,
        (joints, free_mm): (&Joints, Scalar),
    ) -> Result<Face<'a>, JointError> {
        if joints.kind == Some(JointKind::Key) && joints.key.height_mm > free_mm {
            return Err(JointError::Blocked);
        }
        Ok(Face {
            cut: &self.cut,
            seam,
            printed: &self.printed,
            solid: self.solid.as_ref(),
            probes: &self.probes,
            nearby,
            free_mm,
        })
    }
}
