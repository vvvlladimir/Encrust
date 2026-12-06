//! Each loop's seam cut off a model, nothing joined, kept so that moving one loop cuts again
//! only what it changes (`docs/design/segmentation.md`, "In the window").

mod local;

use std::hash::{Hash, Hasher};
use std::sync::Arc;

use core_edit::{CutLine, ObjectId};
use core_geometry::{FastHasher, FastMap, Mesh};
use core_joint::{Joinable, JointError, joinable_along};
use core_volume::{Cancel, LineCut, PartedOff};

use super::beside::{Beside, BesideCut};
use super::in_turn::{Cutting, Sides, cut_in_turn};
use super::parts_mesh;
use crate::cut::CutModel;
use crate::error::ApplyError;

/// A loop's seam, to be asked what it takes of a joint; the error where it takes none.
pub type Seam = Result<Arc<Joinable>, JointError>;

/// Each loop's seam, and the cuts that made them, to be given to the next read.
#[derive(Default)]
pub struct CutSeams {
    /// In the loops' order; none for a loop that cuts nothing.
    pub seams: Vec<Option<Seam>>,
    printed: Option<Arc<Mesh>>,
    cuts: Vec<KeptCut>,
    /// The loops that cut nothing.
    missed: Vec<Vec<CutLine>>,
}

impl std::fmt::Debug for CutSeams {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CutSeams")
            .field("seams", &self.seams.len())
            .finish_non_exhaustive()
    }
}

/// One loop's cut, by the loop's place, what it was made on, its place in the order the cuts
/// were made, and the cut that made its piece, by that place.
#[derive(Clone)]
struct KeptCut {
    at: usize,
    rings: Vec<CutLine>,
    made: Made,
    order: usize,
    parent: Option<usize>,
}

/// What a cut makes: the piece it was made on, its two sides, the surface it ran along and its
/// seam.
#[derive(Clone)]
pub(super) struct Made {
    piece: Arc<Mesh>,
    below: Arc<Mesh>,
    above: Arc<Mesh>,
    pub face: Arc<Mesh>,
    pub seam: Seam,
}

impl Made {
    /// `cut` of `piece`, its seam read off its two sides.
    fn of(piece: &Arc<Mesh>, cut: LineCut) -> Self {
        let PartedOff { part, rest } = cut.parted;
        let seam = joinable_along(
            Arc::clone(piece),
            (rest.clone(), part.clone()),
            (cut.toward_part, &cut.seam),
        );
        Self {
            piece: Arc::clone(piece),
            below: Arc::new(rest),
            above: Arc::new(part),
            face: Arc::new(cut.seam),
            seam: seam.map(Arc::new),
        }
    }

    fn sides(self) -> Sides<Self> {
        Sides {
            below: Arc::clone(&self.below),
            above: Arc::clone(&self.above),
            made: self,
        }
    }
}

/// Each of `loops` cut as [`super::cut_into_parts`] would, unjoined, for what its seam takes of
/// a joint, cutting again only what moved since `before`; `id` names the model in the error.
pub fn joinable_parts(
    model: &CutModel,
    loops: &[Vec<CutLine>],
    before: &CutSeams,
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<CutSeams, ApplyError> {
    let printed = parts_mesh(model, id)?;
    let printed = match &before.printed {
        Some(same) if **same == printed => Arc::clone(same),
        _ => Arc::new(printed),
    };
    if let Some(alone) = local::moved_alone(&printed, loops, before, cancel, id) {
        return alone;
    }
    let by_rings = before.by_rings();
    let kept = |rings: &[CutLine]| -> Vec<(Arc<Mesh>, Sides<Made>)> {
        let found = by_rings.get(&rings_key(rings)).into_iter().flatten();
        (found.map(|at| &before.cuts[*at]))
            .filter(|cut| cut.rings == rings)
            .map(|cut| (Arc::clone(&cut.made.piece), cut.made.clone().sides()))
            .collect()
    };
    let done = cut_in_turn(Arc::clone(&printed), loops, (&made, &kept), cancel, id)?;
    let mut seams: Vec<Option<Seam>> = loops.iter().map(|_| None).collect();
    let mut sides: FastMap<usize, usize> = FastMap::default();
    for (order, (_, made)) in done.made.iter().enumerate() {
        sides.insert(Arc::as_ptr(&made.below).addr(), order);
        sides.insert(Arc::as_ptr(&made.above).addr(), order);
    }
    let mut cuts = Vec::with_capacity(done.made.len());
    for (order, (at, made)) in done.made.into_iter().enumerate() {
        seams[at] = Some(made.seam.clone());
        cuts.push(KeptCut {
            at,
            rings: loops[at].clone(),
            parent: sides.get(&Arc::as_ptr(&made.piece).addr()).copied(),
            made,
            order,
        });
    }
    let missed = done.failed.iter().map(|at| loops[*at].clone()).collect();
    Ok(CutSeams {
        seams,
        printed: Some(printed),
        cuts,
        missed,
    })
}

/// Each of `loops` cut off `printed` in turn as [`joinable_parts`] cuts it, nothing joined, and
/// the pieces left.
pub(super) fn cut_plain(
    printed: Arc<Mesh>,
    loops: &[Vec<CutLine>],
    cancel: Cancel<'_>,
    id: ObjectId,
) -> Result<Cutting<Made>, ApplyError> {
    cut_in_turn(printed, loops, (&made, &|_| Vec::new()), cancel, id)
}

fn made(_: usize, piece: &Arc<Mesh>, cut: LineCut) -> Sides<Made> {
    Made::of(piece, cut).sides()
}

impl CutSeams {
    /// The cuts as their joints are planned beside one another.
    pub fn beside(&self) -> Beside {
        let mut cuts: Vec<&KeptCut> = self.cuts.iter().collect();
        cuts.sort_by_key(|cut| cut.order);
        Beside::new(
            (cuts.into_iter())
                .map(|cut| BesideCut {
                    at: cut.at,
                    face: Arc::clone(&cut.made.face),
                    parent: cut.parent,
                })
                .collect(),
        )
    }

    /// The cuts by their loop's key, a few to a key.
    fn by_rings(&self) -> FastMap<u64, Vec<usize>> {
        let mut by_rings: FastMap<u64, Vec<usize>> = FastMap::default();
        for (at, cut) in self.cuts.iter().enumerate() {
            by_rings.entry(rings_key(&cut.rings)).or_default().push(at);
        }
        by_rings
    }
}

/// A hash of `rings`' points, bit for bit.
fn rings_key(rings: &[CutLine]) -> u64 {
    let mut hasher = FastHasher::default();
    for ring in rings {
        for point in &ring.points {
            point.to_array().map(f32::to_bits).hash(&mut hasher);
        }
        ring.points.len().hash(&mut hasher);
    }
    hasher.finish()
}
