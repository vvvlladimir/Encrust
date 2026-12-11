//! A shell kept under a model whose outside a relief or a label remade: its cavity carried
//! over rather than cut again, while the wall keeps enough of itself (ADR 0486).

use std::sync::Arc;

use core_geometry::{Bvh, Mat3, Mat4, Mesh, Scalar, Vec3};
use rayon::prelude::*;

use crate::model_read::faces_of;
use crate::{HollowMode, HollowSettings, Shell};

/// The share of the wall asked for that a detail sunk into it may leave before the cavity is
/// cut again: the user's call between a wall kept whole and a cavity never cut twice.
pub const KEPT_WALL_SHARE: Scalar = 0.5;

/// How far apart two placements may measure the same length and keep one wall: what a turn
/// leaves of float dust, relative to the longest side.
const SAME_LENGTHS: Scalar = 1e-4;

/// How a model's own space moved under an edit that remade its outside.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resurfacing {
    /// The old own space into the new one: what the edit pressed into the mesh.
    pub carry: Mat4,
    /// The new placement with its turn taken out (`Transform::unturned`).
    pub shape: Mat3,
}

/// A shell carried under a model's new outside, and how thin the wall came out there.
#[derive(Debug, Clone, PartialEq)]
pub struct KeptShell {
    pub shell: Shell,
    /// The thinnest wall between the new outside and the cavity, plate mm, where thinner than
    /// the lattice allows the one asked for; `None` where it is as asked.
    pub thinnest_mm: Option<Scalar>,
}

/// `shell`'s cavity and infill under `surface`, the model's new outside in its own space,
/// kept as `settings` ask. `None` where the cavity must be cut again: a mould, an open floor,
/// a carry that changes the plate's lengths, or a wall left under [`KEPT_WALL_SHARE`].
pub fn kept_under(
    shell: &Shell,
    surface: &Mesh,
    resurfacing: Resurfacing,
    settings: HollowSettings,
) -> Option<KeptShell> {
    let carry = Mat3::from_mat4(resurfacing.carry);
    let keeps = settings.mode == HollowMode::Internal
        && shell.settings.mode == HollowMode::Internal
        && settings.open_toward.is_none()
        && shell.settings.open_toward.is_none()
        && !shell.cavity.is_empty()
        && shell.cavity.end <= shell.mesh.faces.len()
        && same_lengths(resurfacing.shape * carry, shell.shape);
    if !keeps {
        return None;
    }
    let inside = carried(shell, resurfacing.carry);
    let cavity_faces = shell.cavity.len();
    let wall_mm = settings.thickness_mm;
    let limit_mm = wall_mm - shell.voxel_mm;
    let spacing_mm = limit_mm / SAMPLES_PER_LIMIT;
    let thinnest_mm = thinnest(
        (surface, &inside, cavity_faces),
        resurfacing.shape,
        (limit_mm, spacing_mm),
    );
    // A sample stands no further than a third of the root of three spacings from any point.
    let missed_mm = spacing_mm / Scalar::sqrt(3.0);
    if thinnest_mm.is_some_and(|thinnest| thinnest - missed_mm < KEPT_WALL_SHARE * wall_mm) {
        return None;
    }
    let mut mesh = surface.clone();
    let cavity = mesh.faces.len()..mesh.faces.len() + cavity_faces;
    mesh.append(&inside);
    Some(KeptShell {
        shell: Shell {
            mesh: Arc::new(mesh),
            cavity,
            shape: resurfacing.shape,
            settings,
            ..shell.clone()
        },
        thinnest_mm,
    })
}

/// Whether `moved` measures every length as `shape` did, whatever it turns.
fn same_lengths(moved: Mat3, shape: Mat3) -> bool {
    let (now, then) = (moved.transpose() * moved, shape.transpose() * shape);
    let size = then
        .abs()
        .to_cols_array()
        .into_iter()
        .fold(1.0, Scalar::max);
    now.abs_diff_eq(then, SAME_LENGTHS * size)
}

/// The cavity and infill of `shell`, its faces from the cavity's first, carried by `carry`;
/// a mirroring carry turns them over so they still face the way they did.
fn carried(shell: &Shell, carry: Mat4) -> Mesh {
    let mirrored = Mat3::from_mat4(carry).determinant() < 0.0;
    let mut inside = faces_of(
        &shell.mesh,
        shell.cavity.start..shell.mesh.faces.len(),
        mirrored,
    );
    for vertex in &mut inside.vertices {
        *vertex = carry.transform_point3(*vertex);
    }
    inside
}

/// The nearest `surface` comes to the first `cavity_faces` faces of `inside`, both placed by
/// `shape`, plate mm, where nearer than `limit_mm`, sampled `spacing_mm` apart; `None` where
/// nowhere is.
fn thinnest(
    (surface, inside, cavity_faces): (&Mesh, &Mesh, usize),
    shape: Mat3,
    (limit_mm, spacing_mm): (Scalar, Scalar),
) -> Option<Scalar> {
    if limit_mm <= 0.0 {
        return None;
    }
    let placed = |vertex: &Vec3| shape * *vertex;
    let cavity = Mesh::new(
        inside.vertices.iter().map(placed).collect(),
        inside.faces[..cavity_faces].to_vec(),
    );
    let bvh = Bvh::build(&cavity);
    let surface = Mesh::new(
        surface.vertices.iter().map(placed).collect(),
        surface.faces.clone(),
    );
    samples(&surface, spacing_mm)
        .into_par_iter()
        .filter_map(|point| bvh.closest_within(point, limit_mm))
        .map(|closest| closest.distance)
        .min_by(Scalar::total_cmp)
}

/// Samples a limit is spaced by: an eighth, so what sampling misses of the thinnest wall is
/// under a twentieth of it, and a crossing into the cavity is found.
const SAMPLES_PER_LIMIT: Scalar = 8.0;

/// Points over `mesh` no further than `spacing_mm` from any of its points: its corners, and
/// where a face is wider, the middles of its halves split along their longest side until not.
fn samples(mesh: &Mesh, spacing_mm: Scalar) -> Vec<Vec3> {
    let mut points = mesh.vertices.clone();
    points.par_extend(mesh.faces.par_iter().flat_map_iter(|face| {
        let corners = face.map(|corner| mesh.vertices[corner as usize]);
        split_until(corners, spacing_mm)
    }));
    points
}

/// The middles of `triangle` halved along its longest side until each is narrower than
/// `spacing_mm`; none where it already is. Halving a sliver halves it, so it costs its length.
fn split_until(triangle: [Vec3; 3], spacing_mm: Scalar) -> Vec<Vec3> {
    let mut middles = Vec::new();
    if longest_side(triangle).2 <= spacing_mm {
        return middles;
    }
    let mut open = vec![triangle];
    while let Some(piece) = open.pop() {
        let (from, to, length) = longest_side(piece);
        if length <= spacing_mm {
            middles.push((piece[0] + piece[1] + piece[2]) / 3.0);
            continue;
        }
        let across = piece[3 - from - to];
        let half = (piece[from] + piece[to]) / 2.0;
        open.push([piece[from], half, across]);
        open.push([half, piece[to], across]);
    }
    middles
}

/// The corners `triangle`'s longest side runs between, and its length.
fn longest_side(triangle: [Vec3; 3]) -> (usize, usize, Scalar) {
    [(0, 1), (1, 2), (2, 0)]
        .into_iter()
        .map(|(from, to)| (from, to, triangle[from].distance(triangle[to])))
        .fold(
            (0, 1, -1.0),
            |best, side| if side.2 > best.2 { side } else { best },
        )
}

#[cfg(test)]
mod tests;
