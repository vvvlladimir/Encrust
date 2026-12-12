//! Which plugs laid before still hold, and the laying of the rest beside their model on free
//! room (ADR 0488).

use core_document::spaced_plugs;
use core_engine::project::PieceRole;
use core_geometry::{FastMap, Mesh};
use core_plate::PlateArea;
use core_volume::{DrainHole, laid_beside, plugs_kept};

use super::PlugsLaid;
use crate::arrange::footprints_on;
use crate::landing::place;
use crate::scene::{ModelName, ObjectId, Scene, SceneObject};

/// Names plug `id` after hole `number`.
fn renumber(scene: &mut Scene, id: ObjectId, number: usize) {
    if let Some(plug) = scene.get_mut(id)
        && let Some(last) = plug.name.roles.last_mut()
    {
        *last = PieceRole::Plug(number);
    }
}

/// For each hole `wanted` of `object`, the hole laid before whose plug still holds and still
/// stands on the plate, so is kept where it stands rather than cut again.
pub(super) fn still_holding(
    scene: &Scene,
    object: &SceneObject,
    wanted: &PlugsLaid,
) -> Vec<Option<usize>> {
    let Some(laid) = (object.plugs_laid.as_ref())
        .filter(|laid| laid.wall_mm == wanted.wall_mm && laid.gap_mm == wanted.gap_mm)
    else {
        return vec![None; wanted.holes.len()];
    };
    let standing = plug_numbers(scene, object.id);
    plugs_kept(&laid.holes, &wanted.holes, wanted.wall_mm)
        .into_iter()
        .map(|kept| kept.filter(|before| standing.contains_key(&(before + 1))))
        .collect()
}

/// Each plug laid for model `id`, by its number.
fn plug_numbers(scene: &Scene, id: ObjectId) -> FastMap<usize, ObjectId> {
    (scene.objects().iter())
        .filter(|object| object.plug_of == Some(id))
        .filter_map(|object| match object.name.roles.last() {
            Some(PieceRole::Plug(number)) => Some((*number, object.id)),
            _ => None,
        })
        .collect()
}

/// Keeps the plugs `kept` names for model `id`'s `holes`, renumbered, and lays `made` for the
/// rest on the usable `area`; answers how many found no room on it.
pub(super) fn replace(
    scene: &mut Scene,
    id: ObjectId,
    (holes, kept): (&[DrainHole], &[Option<usize>]),
    made: &[Mesh],
    area: PlateArea,
) -> usize {
    let standing = plug_numbers(scene, id);
    let renumbered: FastMap<ObjectId, usize> = (kept.iter().enumerate())
        .filter_map(|(hole, kept)| Some((*standing.get(&((*kept)? + 1))?, hole + 1)))
        .collect();
    let selection = scene.selection().to_vec();
    for plug in standing.into_values() {
        match renumbered.get(&plug) {
            Some(&number) => renumber(scene, plug, number),
            None => scene.remove(plug),
        }
    }
    let found = scene.get(id).and_then(|object| {
        let beside = object.world_bounds()?;
        Some((beside, object.transform, object.name.clone(), object.plate))
    });
    let mut crowded = 0;
    if let Some((beside, transform, name, plate)) = found {
        // `laid_beside` leaves out an empty plug, so each is numbered after its own hole.
        let numbers = (1..).zip(made).filter(|(_, plug)| !plug.is_empty());
        let laid = numbers
            .map(|(number, _)| number)
            .zip(laid_beside(made, holes, transform, beside));
        crowded = lay_out(scene, id, plate, &name, laid, area);
    }
    scene.select_many(&selection);
    crowded
}

/// Puts `plugs`, numbered, in plate mm, on `plate` as plugs of `model`, each on the free spot
/// nearest it; answers how many found no room and were set aside past the plate.
fn lay_out(
    scene: &mut Scene,
    model: ObjectId,
    plate: u32,
    name: &ModelName,
    plugs: impl Iterator<Item = (usize, Mesh)>,
    area: PlateArea,
) -> usize {
    let (spaced, crowded) = spaced_plugs(plugs, &footprints_on(scene, plate), area);
    for (number, plug) in spaced {
        let (id, _) = place(scene, plate, name.then(Some(PieceRole::Plug(number))), plug);
        if let Some(plug) = scene.get_mut(id) {
            plug.plug_of = Some(model);
        }
    }
    crowded
}
