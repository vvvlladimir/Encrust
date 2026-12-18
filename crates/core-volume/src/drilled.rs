use std::borrow::Cow;
use std::ops::Range;
use std::sync::Arc;

use core_csg::Solid;
use core_geometry::{Aabb, Bvh, Mesh, Scalar, split};
use rayon::prelude::*;

use crate::boolean::solid_of;
use crate::cancel::{Cancel, Step};
use crate::drain::CUT_WEIGHT;
use crate::error::VolumeError;
use crate::mend::readable;
use crate::model_read::ModelRead;
use local::cut_near;

pub(crate) use local::held_in;

mod cap;
mod chain;
mod local;
mod site;

/// `mesh` with the cuts [`crate::drill`] made taken out of it exactly, mended first where the
/// engine refuses it (ADR 0322); only the faces near them go through where it is closed.
pub fn drilled(mesh: &Mesh, cuts: &Mesh) -> Result<Mesh, VolumeError> {
    let once = once_over(cuts)?;
    // Every reason it was not cut near the cuts is one the whole model is tried for.
    if let Ok((left, _)) = cut_near(mesh, None, &once, Cancel::never()) {
        return Ok(left);
    }
    cut_by(mesh, &solid_of(&once)?)
}

/// `mesh`, mended where the engine refuses it, less `cutter`.
fn cut_by(mesh: &Mesh, cutter: &Solid) -> Result<Mesh, VolumeError> {
    let never = Cancel::never();
    less(&readable(mesh, never)?, cutter, never)
}

/// `printed` less `cutter`, an error where that leaves nothing.
fn less(printed: &Solid, cutter: &Solid, cancel: Cancel<'_>) -> Result<Mesh, VolumeError> {
    cancel.begin(Step::Combining, 0);
    let left = printed.difference(cutter)?;
    cancel.begin(Step::Finishing, 0);
    let left = left.mesh();
    if left.faces.is_empty() {
        return Err(VolumeError::NothingLeft);
    }
    Ok(left)
}

/// How far a face of a drilled shell may stand off the cavity it came from and still be part
/// of it, millimetres: the engine hands back what it was given, rounded through `f64`.
const ON_CAVITY_MM: Scalar = 1e-3;

/// A model with its cuts taken out exactly, as a viewport draws it and a plate prints it.
#[derive(Debug, Clone, PartialEq)]
pub struct Drilled {
    pub mesh: Arc<Mesh>,
    /// Which faces of `mesh` bound the cavity, as `Shell::cavity` names them for the shell;
    /// its infill follows it to the end, as in the shell.
    pub cavity: Option<Range<usize>>,
}

impl Drilled {
    /// `source` drilled as [`drilled`] does; `cavity`, the faces of a hollowed model's shell
    /// that bound its cavity, carried over onto what is left.
    pub fn of(
        source: &Mesh,
        cavity: Option<Range<usize>>,
        cuts: &Mesh,
    ) -> Result<Self, VolumeError> {
        Self::of_printed(source, cavity, false, cuts)
    }

    /// `source` drilled as the window drills it where no read is at hand: built on a read of its
    /// model alone where `on_its_model`, the model beginning its shell byte for byte (ADR 0412).
    pub fn of_printed(
        source: &Mesh,
        cavity: Option<Range<usize>>,
        on_its_model: bool,
        cuts: &Mesh,
    ) -> Result<Self, VolumeError> {
        let never = Cancel::never();
        let once = once_over(cuts)?;
        if let Some(drilled) = Self::near(source, cavity.as_ref(), &once, never) {
            return Ok(drilled);
        }
        match cavity {
            Some(range) if on_its_model => {
                let read = ModelRead::of_shell(source, &range);
                Self::on_read(&read, source, Some(range), &once, never)
            }
            cavity => {
                let cutter = solid_of(&once)?;
                Self::finished(&readable(source, never)?, &cutter, source, cavity, never)
            }
        }
    }

    /// The same, `source` being what `read`'s model prints from, it or its shell, built on
    /// that read where it can be, so the model's plugs and its drill read it once (ADR 0412).
    pub fn of_read(
        read: &ModelRead,
        source: &Mesh,
        cavity: Option<Range<usize>>,
        cuts: &Mesh,
        cancel: Cancel<'_>,
    ) -> Result<Self, VolumeError> {
        if cancel.asked() {
            return Err(VolumeError::Cancelled);
        }
        let once = once_over(cuts)?;
        let near = Self::near(source, cavity.as_ref(), &once, cancel);
        if cancel.asked() {
            return Err(VolumeError::Cancelled);
        }
        if let Some(drilled) = near {
            return Ok(drilled);
        }
        Self::on_read(read, source, cavity, &once, cancel)
    }

    /// [`Self::of_read`] through the engine whole, less the outward bodies `once`.
    fn on_read(
        read: &ModelRead,
        source: &Mesh,
        cavity: Option<Range<usize>>,
        once: &Mesh,
        cancel: Cancel<'_>,
    ) -> Result<Self, VolumeError> {
        let cutter = solid_of(once)?;
        let shared = match &cavity {
            None if std::ptr::eq(source, read.model().as_ref()) => {
                Some(Cow::Borrowed(read.solid(cancel)?))
            }
            None => None,
            Some(range) => read.shell(source, range, cancel).map(Cow::Owned),
        };
        if cancel.asked() {
            return Err(VolumeError::Cancelled);
        }
        let printed = match shared {
            Some(printed) => printed,
            None => Cow::Owned(readable(source, cancel)?),
        };
        if cancel.asked() {
            return Err(VolumeError::Cancelled);
        }
        Self::finished(&printed, &cutter, source, cavity, cancel)
    }

    /// `source` less `once`, cut near each body alone with its cavity followed; `None` where
    /// the whole of it has to go through the engine.
    fn near(
        source: &Mesh,
        cavity: Option<&Range<usize>>,
        once: &Mesh,
        cancel: Cancel<'_>,
    ) -> Option<Self> {
        let (mesh, cavity) = cut_near(source, cavity, once, cancel).ok()?;
        Some(Self {
            mesh: Arc::new(mesh),
            cavity,
        })
    }

    /// `printed` less `cutter`, laid out as `source` is.
    fn finished(
        printed: &Solid,
        cutter: &Solid,
        source: &Mesh,
        cavity: Option<Range<usize>>,
        cancel: Cancel<'_>,
    ) -> Result<Self, VolumeError> {
        let left = less(printed, cutter, cancel)?;
        let Some(cavity) = cavity else {
            return Ok(Self {
                mesh: Arc::new(left),
                cavity: None,
            });
        };
        let (mesh, cavity) = cavity_last(left, source, (cavity, Unmatched::Own));
        Ok(Self {
            mesh: Arc::new(mesh),
            cavity: Some(cavity),
        })
    }
}

/// Where a face of `drilled` on none of `source` goes in [`cavity_last`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unmatched {
    /// A bore cut through the model: its own.
    Own,
    /// A wall standing in a cavity a combination joined: the inside's.
    Cavity,
}

/// `drilled` laid out as `source` is: its own faces, then those on `source`'s `cavity`, then
/// those on the infill after it; with the cavity's range.
pub(crate) fn cavity_last(
    drilled: Mesh,
    source: &Mesh,
    (cavity, unmatched): (Range<usize>, Unmatched),
) -> (Mesh, Range<usize>) {
    let bvh = Bvh::build(source);
    let part: Vec<u8> = drilled
        .faces
        .par_iter()
        .map(|face| {
            let middle = face
                .iter()
                .map(|corner| drilled.vertices[*corner as usize])
                .sum::<core_geometry::Vec3>()
                / 3.0;
            match bvh.closest_within(middle, ON_CAVITY_MM) {
                Some(on) if on.face >= cavity.end => 2,
                Some(on) if on.face >= cavity.start => 1,
                None if unmatched == Unmatched::Cavity => 1,
                _ => 0,
            }
        })
        .collect();
    let mut faces = Vec::with_capacity(drilled.faces.len());
    let mut ends = [0; 3];
    for (wanted, end) in ends.iter_mut().enumerate() {
        faces.extend(
            drilled
                .faces
                .iter()
                .zip(&part)
                .filter(|(_, part)| usize::from(**part) == wanted)
                .map(|(face, _)| *face),
        );
        *end = faces.len();
    }
    (Mesh::new(drilled.vertices, faces), ends[0]..ends[1])
}

/// `mesh` with each of its separate pieces that `cuts` reach drilled as [`drilled`] does, and
/// the rest as they were: the support trees under a model, few of which stand in a hole.
///
/// A piece the engine cannot cut is kept whole, so a tree it refuses still stands.
pub fn drilled_pieces(mesh: &Mesh, cuts: &Mesh) -> Mesh {
    drilled_reached(mesh, cuts).unwrap_or_else(|| mesh.clone())
}

/// [`drilled_pieces`], or `None` where `cuts` reach none of `mesh`'s pieces or cannot be read.
pub fn drilled_reached(mesh: &Mesh, cuts: &Mesh) -> Option<Mesh> {
    let once = once_over(cuts).ok()?;
    let bodies: Vec<Aabb> = split(&once).iter().filter_map(Mesh::aabb).collect();
    let reached = |piece: &Mesh| {
        piece
            .aabb()
            .is_some_and(|bounds| bodies.iter().any(|body| meets(&bounds, body)))
    };
    if !reached(mesh) {
        return None;
    }
    let pieces = split(mesh);
    if !pieces.iter().any(reached) {
        return None;
    }
    let cutter = solid_of(&once).ok()?;
    let pieces: Vec<Mesh> = pieces
        .into_par_iter()
        .map(|piece| {
            if reached(&piece) {
                cut_by(&piece, &cutter).unwrap_or(piece)
            } else {
                piece
            }
        })
        .collect();
    let mut whole = Mesh::default();
    for piece in &pieces {
        whole.append(piece);
    }
    Some(whole)
}

/// The bodies of `cuts` once over and wound outward: [`crate::drill`] lays them
/// [`CUT_WEIGHT`] deep, wound inward, each copy on vertices of its own.
fn once_over(cuts: &Mesh) -> Result<Mesh, VolumeError> {
    let (vertices, faces) = (cuts.vertices.len(), cuts.faces.len());
    let once = &cuts.faces[..faces / CUT_WEIGHT];
    let laid = vertices % CUT_WEIGHT == 0 && faces % CUT_WEIGHT == 0 && faces > 0;
    let own = (vertices / CUT_WEIGHT) as u32;
    if !laid || once.iter().flatten().any(|corner| *corner >= own) {
        return Err(VolumeError::NotCuts);
    }
    Ok(Mesh::new(
        cuts.vertices[..own as usize].to_vec(),
        once.iter().map(|[a, b, c]| [*a, *c, *b]).collect(),
    ))
}

/// Whether two boxes share any point, their faces included.
pub(crate) fn meets(one: &Aabb, other: &Aabb) -> bool {
    one.mins.cmple(other.maxs).all() && one.maxs.cmpge(other.mins).all()
}

#[cfg(test)]
mod tests;
