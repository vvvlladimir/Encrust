//! Which of the supports the viewport draws: whole, their tips, or their contacts and the way
//! each tip leaves the model (ADR 0503).

use core_geometry::{Scalar, Transform};
use core_supports::Shaded;
use egui::Color32;

use crate::render::vertex::LineVertex;
use crate::scene::SceneObject;
use crate::workspace::SupportsView;

/// The meshes `object`'s supports are drawn as under `view`, each with its group, none empty;
/// the raft goes with the first group, whose profile it is built to, and only drawn whole.
pub(super) fn meshes(object: &SceneObject, view: SupportsView) -> Vec<(usize, &Shaded)> {
    let supports = &object.supports;
    let tips = supports.drawn_tips().iter().enumerate();
    let meshes: Vec<(usize, &Shaded)> = match view {
        SupportsView::Whole => (supports.drawn().iter().enumerate())
            .chain(object.raft_shown().map(|raft| (0, raft)))
            .collect(),
        SupportsView::Tips => tips.map(|(group, tips)| (group, &tips.heads)).collect(),
        SupportsView::Contacts => tips.map(|(group, tips)| (group, &tips.contacts)).collect(),
    };
    (meshes.into_iter())
        .filter(|(_, shaded)| !shaded.mesh.is_empty())
        .collect()
}

/// Under [`SupportsView::Contacts`], each tip's axis from its contact out to its neck as a
/// thin line, carried by `shift`, in the colour `tint` gives its group; `shown` picks groups.
pub(super) fn needles(
    object: &SceneObject,
    view: SupportsView,
    shift: Transform,
    shown: impl Fn(usize) -> bool,
    tint: impl Fn(usize) -> Color32,
) -> Vec<LineVertex> {
    if view != SupportsView::Contacts {
        return Vec::new();
    }
    let matrix = shift.to_matrix();
    let groups = object.supports.drawn_tips().iter().enumerate();
    groups
        .filter(|(group, _)| shown(*group))
        .flat_map(|(group, tips)| {
            let colour = tint(group);
            tips.needles.iter().flat_map(move |ends| {
                ends.map(|end| LineVertex::new(matrix.transform_point3(end), colour))
            })
        })
        .collect()
}

/// `lines`, pairs of ends, cut to what stands between `low_mm` and `high_mm`: the section cuts
/// a tip's line where it cuts the meshes the shader draws.
pub(super) fn cut_between(
    lines: Vec<LineVertex>,
    low_mm: Option<Scalar>,
    high_mm: Option<Scalar>,
) -> Vec<LineVertex> {
    if low_mm.is_none() && high_mm.is_none() {
        return lines;
    }
    let (low_mm, high_mm) = (
        low_mm.unwrap_or(Scalar::NEG_INFINITY),
        high_mm.unwrap_or(Scalar::INFINITY),
    );
    (lines.as_chunks::<2>().0.iter())
        .filter_map(|&[from, to]| cut_line(from, to, low_mm, high_mm))
        .flatten()
        .collect()
}

/// The stretch of `from`..`to` between the two heights, none where it has none.
fn cut_line(
    from: LineVertex,
    to: LineVertex,
    low_mm: Scalar,
    high_mm: Scalar,
) -> Option<[LineVertex; 2]> {
    let (z_from, z_to) = (from.position[2], to.position[2]);
    let rise = z_to - z_from;
    let at = |z: Scalar| {
        if rise == 0.0 {
            0.0
        } else {
            (z - z_from) / rise
        }
    };
    let (low, high) = if rise >= 0.0 {
        (at(low_mm), at(high_mm))
    } else {
        (at(high_mm), at(low_mm))
    };
    let (start, end) = (low.max(0.0), high.min(1.0));
    if rise == 0.0 && !(low_mm..=high_mm).contains(&z_from) || start > end {
        return None;
    }
    let point = |share: Scalar| {
        let mut vertex = from;
        vertex.position = std::array::from_fn(|axis| {
            from.position[axis] + (to.position[axis] - from.position[axis]) * share
        });
        vertex
    };
    Some([point(start), point(end)])
}
