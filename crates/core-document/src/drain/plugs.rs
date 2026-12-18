//! Plugs laid beside an object for its drain holes (ADR 0313, 0321, 0490).

use std::sync::Arc;

use core_edit::ObjectId;
use core_engine::project::{PlugsLaid, hollow_of};
use core_geometry::{Aabb, Bvh, Mesh, Scalar, Transform, Vec2, transform_mesh};
use core_plate::{ArrangeSettings, Footprint, PlateArea, place};
use core_volume::{
    Cancel, DrainHole, ModelHollow, ModelRead, PLUG_SPACING_MM, laid_beside, plug_wall_mm,
    plugs_kept, plugs_of_some,
};

use crate::apply::{Applied, Report};
use crate::document::Document;
use crate::error::ApplyError;

mod laying;

pub use laying::{PlugsLaidOut, PlugsPlate, lay_plugs, plugs_holding};

/// `plugs`, plate mm, each moved to the nearest spot clear of `taken` and of one another in
/// `area`, and how many fit nowhere there, set aside past its edge.
fn spaced_plugs(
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

/// The plugs `made` for `holes` of a model standing at `transform` within `beside`, plate mm,
/// in a row past it, each numbered after its hole; an empty one, as a kept one is, is left out.
fn numbered_beside(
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

/// The plugs a model of `hollow` standing scaled by `least_scale` asks for, `gap_mm` narrower
/// a side on the plate: one a hole as it is cut, in its own space.
pub fn plugs_asked(hollow: &ModelHollow, least_scale: Scalar, gap_mm: Scalar) -> PlugsLaid {
    PlugsLaid {
        unplugged: Vec::new(),
        holes: hollow.cut().0.to_vec(),
        wall_mm: (hollow.asked())
            .and_then(|asked| plug_wall_mm(asked.mode, asked.thickness_mm / least_scale)),
        gap_mm: gap_mm / least_scale,
    }
}

/// For each hole `wanted` asks for, the number less one of the plug `laid` cut that still holds
/// and `stands`, so is kept where it stands rather than cut again (ADR 0490).
fn plugs_still_holding(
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

/// Which holes of `wanted` get a plug cut: those whose plug is not `kept` and that are not left
/// without one.
pub fn plugs_to_cut(wanted: &PlugsLaid, kept: &[Option<usize>]) -> Vec<bool> {
    (kept.iter().zip(wanted.plugged()))
        .map(|(kept, plugged)| kept.is_none() && plugged)
        .collect()
}

/// Lays a plug `gap_mm` narrower a side than each hole of object `id`, keeping those laid
/// before that still hold: the rest in a row past it, or at the nearest clear spot of
/// `area`.
pub(crate) fn apply_plugs(
    document: &mut Document,
    id: ObjectId,
    gap_mm: Scalar,
    area: Option<PlateArea>,
    cancel: Cancel<'_>,
) -> Result<Applied, ApplyError> {
    let (state, meshes) = document.object(id).ok_or(ApplyError::NoObject(id))?;
    let hollow = hollow_of(&state.hollow, meshes);
    let laid = state.plugs_laid.as_ref();
    let wanted = plugs_asked(&hollow, state.transform.least_scale(), gap_mm);
    let wanted = wanted.unplugged_after(laid, true);
    let kept = plugs_holding(document, id, laid, &wanted);
    let cut = plugs_to_cut(&wanted, &kept);
    let read = ModelRead::new(Arc::clone(&meshes.source));
    let made = plugs_of_some(
        &mut None,
        (&read, &Bvh::build(&meshes.source)),
        (&wanted.holes, &cut),
        wanted.wall_mm,
        wanted.gap_mm,
        cancel,
    )
    .map_err(|error| ApplyError::of_volume(id, error))?;
    let laid = lay_plugs(document, id, (&wanted, &kept), &made.meshes, area)?;
    Ok(Applied {
        removed: laid.removed,
        added: laid.added,
        report: Report::Plugged {
            plugs: laid.plugs,
            closed: made.closed,
            crowded: laid.crowded,
        },
    })
}
