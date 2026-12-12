//! Plugs laid beside an object for its drain holes (ADR 0313, 0321, 0490).

use std::sync::Arc;

use core_edit::ObjectId;
use core_engine::project::{PieceRole, PlugsLaid, hollow_of};
use core_geometry::{Aabb, Bvh, FastMap, Mesh, Scalar, Transform, Vec2, transform_mesh};
use core_plate::{ArrangeSettings, Footprint, PlateArea, place};
use core_volume::{
    Cancel, DrainHole, ModelHollow, ModelRead, PLUG_SPACING_MM, laid_beside, plug_wall_mm,
    plugs_kept, plugs_of_some,
};

use crate::apply::{Applied, Report};
use crate::arrange::{footprint_of, standing_of, supports_of};
use crate::document::Document;
use crate::error::ApplyError;
use crate::piece::{Piece, Role};

/// `plugs`, plate mm, each moved to the nearest spot clear of `taken` and of one another in
/// `area`, and how many fit nowhere there, set aside past its edge.
pub fn spaced_plugs(
    plugs: impl IntoIterator<Item = (usize, Mesh)>,
    taken: &[Footprint],
    area: PlateArea,
) -> (Vec<(usize, Mesh)>, usize) {
    let settings = ArrangeSettings {
        clearance_mm: PLUG_SPACING_MM,
        ..ArrangeSettings::default()
    };
    let mut footprints = taken.to_vec();
    let mut laid = Vec::new();
    for (number, plug) in plugs {
        if let Some(footprint) = Footprint::of(&plug, Transform::default(), settings.cell_mm) {
            footprints.push(footprint);
            laid.push((number, plug));
        }
    }
    let moving: Vec<usize> = (taken.len()..footprints.len()).collect();
    let placed = place(&footprints, &moving, area, &settings);
    let mut shifts = vec![Vec2::ZERO; laid.len()];
    for one in placed.placed.iter().chain(&placed.aside) {
        shifts[one.index - taken.len()] = one.offset_mm;
    }
    let spaced = (laid.into_iter().zip(shifts))
        .map(|((number, plug), shift)| {
            let moved = Transform::from_translation(shift.extend(0.0));
            (number, transform_mesh(&plug, moved))
        })
        .collect();
    (spaced, placed.left_out.len())
}

/// Each plug `kept` keeps, found by its number in `standing`, by the number of the hole it
/// now answers.
pub fn plugs_renumbered(
    kept: &[Option<usize>],
    standing: impl Fn(usize) -> Option<ObjectId>,
) -> FastMap<ObjectId, usize> {
    (kept.iter().enumerate())
        .filter_map(|(hole, kept)| Some((standing((*kept)? + 1)?, hole + 1)))
        .collect()
}

/// The plugs `made` for `holes` of a model standing at `transform` within `beside`, plate mm,
/// in a row past it, each numbered after its hole; an empty one, as a kept one is, is left out.
pub fn numbered_beside(
    made: &[Mesh],
    holes: &[DrainHole],
    transform: Transform,
    beside: Aabb,
) -> Vec<(usize, Mesh)> {
    let numbers = (1..)
        .zip(made)
        .filter(|(_, plug)| !plug.is_empty())
        .map(|(number, _)| number);
    numbers
        .zip(laid_beside(made, holes, transform, beside))
        .collect()
}

/// What each printable object of `plate` but `going` covers with its supports and raft; one
/// covering nothing takes no room, as in the window.
fn footprints(
    document: &Document,
    plate: u32,
    going: &[ObjectId],
) -> Result<Vec<Footprint>, ApplyError> {
    let ids: Vec<ObjectId> = (document.printable_on(plate).into_iter())
        .filter(|id| !going.contains(id))
        .collect();
    let supports = supports_of(document, &ids);
    let standing = standing_of(document, &ids, &supports)?;
    let cell_mm = ArrangeSettings::default().cell_mm;
    Ok((standing.iter())
        .filter_map(|one| footprint_of(one, cell_mm))
        .collect())
}

/// The plugs a model of `hollow` standing scaled by `least_scale` asks for, `gap_mm` narrower
/// a side on the plate: one a hole as it is cut, in its own space.
pub fn plugs_asked(hollow: &ModelHollow, least_scale: Scalar, gap_mm: Scalar) -> PlugsLaid {
    PlugsLaid {
        holes: hollow.cut().0.to_vec(),
        wall_mm: (hollow.asked())
            .and_then(|asked| plug_wall_mm(asked.mode, asked.thickness_mm / least_scale)),
        gap_mm: gap_mm / least_scale,
    }
}

/// For each hole `wanted` asks for, the number less one of the plug `laid` cut that still holds
/// and `stands`, so is kept where it stands rather than cut again (ADR 0490).
pub fn plugs_still_holding(
    laid: Option<&PlugsLaid>,
    wanted: &PlugsLaid,
    stands: impl Fn(usize) -> bool,
) -> Vec<Option<usize>> {
    // Exact: the same numbers asked again come out of the same sums, bit for bit.
    let Some(laid) =
        laid.filter(|laid| (laid.wall_mm, laid.gap_mm) == (wanted.wall_mm, wanted.gap_mm))
    else {
        return vec![None; wanted.holes.len()];
    };
    plugs_kept(&laid.holes, &wanted.holes, wanted.wall_mm)
        .into_iter()
        .map(|kept| kept.filter(|before| stands(before + 1)))
        .collect()
}

/// The plugs object `id` asks for at `gap_mm`, which of those standing are kept, and those cut
/// for the rest, each numbered after its hole and laid in a row past the object.
fn plugs_wanted(
    document: &Document,
    id: ObjectId,
    gap_mm: Scalar,
    cancel: Cancel<'_>,
) -> Result<Wanted, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let transform = state.transform;
    let hollow = hollow_of(&state.hollow, meshes);
    let asked = plugs_asked(&hollow, transform.least_scale(), gap_mm);
    let plugs = document.plugs_of(id);
    let standing: FastMap<usize, ObjectId> = plugs.iter().copied().collect();
    let kept = plugs_still_holding(state.plugs_laid.as_ref(), &asked, |number| {
        standing.contains_key(&number)
    });
    let cut: Vec<bool> = kept.iter().map(Option::is_none).collect();
    let read = ModelRead::new(Arc::clone(&meshes.source));
    let on = (&read, &Bvh::build(&meshes.source));
    let made = plugs_of_some(
        &mut None,
        on,
        (&asked.holes, &cut),
        asked.wall_mm,
        asked.gap_mm,
        cancel,
    )
    .map_err(|error| ApplyError::of_volume(id, error))?;
    let beside =
        (transform_mesh(meshes.printed(), transform).aabb()).ok_or(ApplyError::NoSurface(id))?;
    Ok(Wanted {
        standing: plugs.into_iter().map(|(_, plug)| plug).collect(),
        kept: plugs_renumbered(&kept, |number| standing.get(&number).copied()),
        cut: numbered_beside(&made.meshes, &asked.holes, transform, beside),
        closed: made.closed,
        asked,
    })
}

/// What a `Plugs` edit asks of one object before anything on the plate changes.
struct Wanted {
    asked: PlugsLaid,
    /// Every plug standing for the object before, in the file's order.
    standing: Vec<ObjectId>,
    /// The plugs standing that still hold, by the number of the hole each now answers.
    kept: FastMap<ObjectId, usize>,
    cut: Vec<(usize, Mesh)>,
    closed: usize,
}

/// Lays a plug `gap_mm` narrower a side than each hole of object `id`, keeping those laid
/// before that still hold: the rest in a row past it, or at the nearest clear spot of
/// `area_mm` (corner, size).
pub(crate) fn apply_plugs(
    document: &mut Document,
    id: ObjectId,
    gap_mm: Scalar,
    area_mm: Option<([Scalar; 2], [Scalar; 2])>,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let wanted = plugs_wanted(document, id, gap_mm, cancel)?;
    let going: Vec<ObjectId> = (wanted.standing.iter())
        .filter(|plug| !wanted.kept.contains_key(plug))
        .copied()
        .collect();
    let spaced = match area_mm {
        Some((low_mm, size_mm)) => {
            let low_mm = Vec2::from_array(low_mm);
            let area = PlateArea {
                low_mm,
                high_mm: low_mm + Vec2::from_array(size_mm),
            };
            let plate = document.object(id).map_or(0, |(state, _)| state.plate);
            let taken = footprints(document, plate, &going)?;
            spaced_plugs(wanted.cut, &taken, area)
        }
        None => (wanted.cut, 0),
    };
    let (cut, crowded) = spaced;
    let mut removed = Vec::new();
    for plug in wanted.standing {
        match wanted.kept.get(&plug) {
            Some(&number) => document.renumber_plug(plug, number),
            None => removed.extend(document.remove(plug)),
        }
    }
    let pieces: Vec<Piece> = cut
        .into_iter()
        .map(|(number, mesh)| Piece::sound(Role::Made(PieceRole::Plug(number)), mesh))
        .collect();
    let plugs = wanted.kept.len() + pieces.len();
    let added = document
        .add_plugs(id, pieces, wanted.asked)
        .ok_or(ApplyError::NoObject(id))?;
    Ok(Applied {
        removed,
        added,
        report: Report::Plugged {
            plugs,
            closed: wanted.closed,
            crowded,
        },
    })
}
