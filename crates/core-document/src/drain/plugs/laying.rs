//! The plugs of one model kept, renumbered and laid by one logic on any plate that holds them:
//! the document's for the command line and the agents, the scene's for the window (ADR 0490).

use core_edit::ObjectId;
use core_engine::project::{PieceRole, PlugsLaid};
use core_geometry::{Aabb, FastMap, FastSet, Mesh, Transform};
use core_plate::{Footprint, PlateArea};

use super::{numbered_beside, plugs_still_holding, spaced_plugs};
use crate::error::ApplyError;
use crate::piece::Role;

/// A plate that holds models and their plugs: what stores them and carries out the changes,
/// never the rules, which are this module's.
pub trait PlugsPlate {
    /// Each plug laid for `model`, by the number of the hole it answers, in plate order.
    fn plugs_of(&self, model: ObjectId) -> Vec<(usize, ObjectId)>;
    /// Where `model` stands, and its bounds on the plate, plate mm.
    fn standing_at(&self, model: ObjectId) -> Result<(Transform, Aabb), ApplyError>;
    /// What every printable object on `model`'s plate but `leaving` covers with its supports
    /// and raft; one covering nothing takes no room.
    fn taken(&self, model: ObjectId, leaving: &[ObjectId]) -> Result<Vec<Footprint>, ApplyError>;
    /// Names plug `plug` after hole `number`.
    fn renumber(&mut self, plug: ObjectId, number: usize);
    /// Takes `plug` off the plate, answering the ids gone.
    fn take_off(&mut self, plug: ObjectId) -> Vec<ObjectId>;
    /// Stands `plugs`, numbered and in plate mm, on `model`'s plate as its plugs, all cut for
    /// `laid`; answers their ids in order.
    fn add(
        &mut self,
        model: ObjectId,
        plugs: Vec<(usize, Mesh)>,
        laid: PlugsLaid,
    ) -> Result<Vec<ObjectId>, ApplyError>;
}

/// What laying a model's plugs changed: those taken off, those added, how many it has now and
/// how many found no room on the area and were set aside past it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlugsLaidOut {
    pub removed: Vec<ObjectId>,
    pub added: Vec<(ObjectId, Role)>,
    pub plugs: usize,
    pub crowded: usize,
}

/// For each hole `wanted` asks of `model`, the number less one of the plug `laid` cut that
/// still holds and still stands on `plate`, so is kept rather than cut again.
pub fn plugs_holding(
    plate: &impl PlugsPlate,
    model: ObjectId,
    laid: Option<&PlugsLaid>,
    wanted: &PlugsLaid,
) -> Vec<Option<usize>> {
    let standing: FastSet<usize> = (plate.plugs_of(model).into_iter())
        .map(|(number, _)| number)
        .collect();
    plugs_still_holding(laid, wanted, |number| standing.contains(&number))
}

/// Keeps the plugs of `model` that `kept` names for the holes of `wanted`, renumbered after
/// them, takes off the rest, and lays `made` for the holes cut again in a row past the model,
/// or on the nearest free room of `area`; records `wanted` as what they were cut for.
pub fn lay_plugs(
    plate: &mut impl PlugsPlate,
    model: ObjectId,
    (wanted, kept): (&PlugsLaid, &[Option<usize>]),
    made: &[Mesh],
    area: Option<PlateArea>,
) -> Result<PlugsLaidOut, ApplyError> {
    let standing = plate.plugs_of(model);
    let by_number: FastMap<usize, ObjectId> = standing.iter().copied().collect();
    let renumbered = plugs_renumbered(kept, |number| by_number.get(&number).copied());
    let leaving: Vec<ObjectId> = (standing.iter())
        .map(|&(_, plug)| plug)
        .filter(|plug| !renumbered.contains_key(plug))
        .collect();
    let (transform, beside) = plate.standing_at(model)?;
    let cut = numbered_beside(made, &wanted.holes, transform, beside);
    let (cut, crowded) = match area {
        Some(area) => spaced_plugs(cut, &plate.taken(model, &leaving)?, area),
        None => (cut, 0),
    };
    let mut removed = Vec::new();
    for (_, plug) in standing {
        match renumbered.get(&plug) {
            Some(&number) => plate.renumber(plug, number),
            None => removed.extend(plate.take_off(plug)),
        }
    }
    let numbers: Vec<usize> = cut.iter().map(|(number, _)| *number).collect();
    let ids = plate.add(model, cut, wanted.clone())?;
    let added = (ids.into_iter().zip(&numbers))
        .map(|(id, number)| (id, Role::Made(PieceRole::Plug(*number))))
        .collect();
    Ok(PlugsLaidOut {
        removed,
        added,
        plugs: renumbered.len() + numbers.len(),
        crowded,
    })
}

/// Each plug `kept` keeps, found by its number in `standing`, by the number of the hole it
/// now answers.
fn plugs_renumbered(
    kept: &[Option<usize>],
    standing: impl Fn(usize) -> Option<ObjectId>,
) -> FastMap<ObjectId, usize> {
    (kept.iter().enumerate())
        .filter_map(|(hole, kept)| Some((standing((*kept)? + 1)?, hole + 1)))
        .collect()
}
