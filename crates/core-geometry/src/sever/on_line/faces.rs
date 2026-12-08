//! A face the line crosses, or touches on an edge, made again: its outline with the line's
//! points on its edges, parted along each run of the line inside it, then filled.

use crate::triangulate::{flip_folded, folded_corner};
use crate::{FastMap, Mesh, Vec2, Vec3, triangulate};

use super::placed::Placed;

/// Face `face` of `mesh` as triangles parted along `chords`, runs of the line's points from
/// its outline to its outline; none where a run does not part one piece of it.
pub(super) fn parted(
    (mesh, placed): (&Mesh, &Placed),
    face: usize,
    chords: &[Vec<u32>],
) -> Option<Vec<[u32; 3]>> {
    let ids = mesh.faces[face];
    let mut pieces = vec![outline(placed, ids)];
    for chord in chords.iter().filter(|chord| chord.len() >= 2) {
        let (first, last) = (chord[0], chord[chord.len() - 1]);
        let inner = &chord[1..chord.len() - 1];
        let piece =
            (pieces.iter()).position(|piece| piece.contains(&first) && piece.contains(&last))?;
        let ring = &pieces[piece];
        let (from, to) = (
            ring.iter().position(|at| *at == first)?,
            ring.iter().position(|at| *at == last)?,
        );
        let beside = (from + 1) % ring.len() == to || (to + 1) % ring.len() == from;
        if from == to || (inner.is_empty() && beside) {
            continue;
        }
        let ahead = arc(ring, from, to);
        let back = arc(ring, to, from);
        let one: Vec<u32> = ahead
            .into_iter()
            .chain(inner.iter().rev().copied())
            .collect();
        let other: Vec<u32> = back.into_iter().chain(inner.iter().copied()).collect();
        pieces.splice(piece..=piece, [one, other]);
    }
    let plane = FacePlane::of(ids.map(|id| placed.vertices[id as usize]));
    Some(
        pieces
            .iter()
            .flat_map(|piece| filled(piece, &plane, placed))
            .collect(),
    )
}

/// The corners of a face and the points on its edges, in the order it winds.
fn outline(placed: &Placed, ids: [u32; 3]) -> Vec<u32> {
    let mut ring = Vec::new();
    for side in 0..3 {
        let (from, to) = (ids[side], ids[(side + 1) % 3]);
        ring.push(from);
        let Some(points) = placed.on_edge.get(&[from.min(to), from.max(to)]) else {
            continue;
        };
        let start = placed.vertices[from as usize];
        let mut points = points.clone();
        points.sort_by(|a, b| {
            let off = |at: &u32| placed.vertices[*at as usize].distance_squared(start);
            off(a).total_cmp(&off(b))
        });
        ring.extend(points);
    }
    ring
}

/// The corners of `ring` from `from` round to `to`, both kept.
fn arc(ring: &[u32], from: usize, to: usize) -> Vec<u32> {
    let steps = (to + ring.len() - from) % ring.len();
    (0..=steps)
        .map(|step| ring[(from + step) % ring.len()])
        .collect()
}

/// A face's plane, laid out so that it winds anticlockwise.
struct FacePlane {
    origin: Vec3,
    across: Vec3,
    up: Vec3,
}

impl FacePlane {
    fn of([a, b, c]: [Vec3; 3]) -> Self {
        let across = (b - a).normalize_or_zero();
        let normal = (b - a).cross(c - a);
        Self {
            origin: a,
            across,
            up: normal.cross(across).normalize_or_zero(),
        }
    }

    fn flat(&self, point: Vec3) -> Vec2 {
        let off = point - self.origin;
        Vec2::new(off.dot(self.across), off.dot(self.up))
    }
}

/// `piece`, a ring of points of `placed`, filled with triangles wound as the face was, none with
/// no area: three points of one side, flat on the plane by rounding, are flipped away.
fn filled(piece: &[u32], plane: &FacePlane, placed: &Placed) -> Vec<[u32; 3]> {
    let mut local: FastMap<u32, u32> = FastMap::default();
    let mut flat = Vec::with_capacity(piece.len());
    let ring: Vec<u32> = (piece.iter())
        .map(|at| {
            *local.entry(*at).or_insert_with(|| {
                flat.push(plane.flat(placed.vertices[*at as usize]));
                (flat.len() - 1) as u32
            })
        })
        .collect();
    let global: Vec<u32> = {
        let mut global = vec![0; flat.len()];
        for (at, index) in &local {
            global[*index as usize] = *at;
        }
        global
    };
    let mut triangles: Vec<[u32; 3]> = (triangulate(&ring, &[], &flat).into_iter())
        .map(|triangle| triangle.map(|at| global[at as usize]))
        .collect();
    flip_folded(&mut triangles, |triangle| {
        folded_corner(triangle, &placed.vertices)
    });
    triangles
}
