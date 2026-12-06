//! A model's surface split along a closed line walked over it, exactly: each face the line
//! crosses is parted along it, so the cut runs where the line was drawn, not where a sheet
//! near it meets the surface. See `docs/design/cutting.md`, "A loop".

mod faces;
mod placed;

use crate::cut_surface::loop_ring::LoopRing;
use crate::{Bvh, Components, FastMap, FastSet, Mesh, ring_contains};

use super::Line;
use super::split::{Segment, Split};
use placed::{At, Placed, placed};

/// `mesh` split along the closed `line` walked over it, the faces on its left over it; none where
/// the line cannot part it (`docs/design/cutting.md`, "Along the line"). `bordered`: a region.
// TODO(step-2): carry the line onto such a shell along the surface's normals and split it there too.
pub(super) fn split_along(
    mesh: &Mesh,
    bvh: &Bvh,
    (line, looped): (Line<'_>, &LoopRing),
    bordered: bool,
) -> Option<Split> {
    let placed = placed(mesh, bvh, line)?;
    let faces_at = placed.faces_at(mesh);
    let chords = chords(&placed, &faces_at)?;
    let (faces, parent) = rebuilt((mesh, &placed), &faces_at, &chords)?;
    let mut split = Split {
        mesh: Mesh::new(placed.vertices.clone(), faces),
        parent,
        over: Vec::new(),
        segments: Vec::new(),
    };
    split.segments = segments(&split.mesh, &placed)?;
    split.over = over(&split, looped, bordered)?;
    Some(split)
}

/// The faces a point at `at` lies on.
fn faces_of(at: At, faces_at: &FastMap<u32, Vec<usize>>) -> Vec<usize> {
    let around = |corner: u32| faces_at.get(&corner).map_or(&[][..], Vec::as_slice);
    match at {
        At::Corner(corner) => around(corner).to_vec(),
        At::Edge([a, b]) => (around(a).iter())
            .filter(|face| around(b).contains(face))
            .copied()
            .collect(),
        At::Inside(face) => vec![face],
    }
}

/// The runs of the line inside each face, as points of the mesh from its outline to its
/// outline. A step two faces share runs along their edge and parts neither.
fn chords(
    placed: &Placed,
    faces_at: &FastMap<u32, Vec<usize>>,
) -> Option<FastMap<usize, Vec<Vec<u32>>>> {
    let count = placed.nodes.len();
    let step_face = |at: usize| -> Option<Option<usize>> {
        let ends = [placed.nodes[at].1, placed.nodes[(at + 1) % count].1];
        let [from, to] = ends.map(|end| faces_of(end, faces_at));
        let shared: Vec<usize> = from.into_iter().filter(|face| to.contains(face)).collect();
        match shared.len() {
            0 => None,
            1 => Some(Some(shared[0])),
            _ => Some(None),
        }
    };
    let steps: Vec<Option<usize>> = (0..count).map(step_face).collect::<Option<_>>()?;
    // A run starts where the face changes. A line along edges alone parts no face; one inside
    // a face parts nothing.
    let Some(start) = (0..count).find(|at| steps[*at] != steps[(at + count - 1) % count]) else {
        return steps.iter().all(Option::is_none).then(FastMap::default);
    };
    let mut chords: FastMap<usize, Vec<Vec<u32>>> = FastMap::default();
    let mut run: Vec<u32> = Vec::new();
    for offset in 0..count {
        let at = (start + offset) % count;
        let node = placed.nodes[at].0;
        let next = placed.nodes[(at + 1) % count].0;
        if run.is_empty() {
            run.push(node);
        }
        run.push(next);
        if steps[(at + 1) % count] != steps[at] || offset + 1 == count {
            if let Some(face) = steps[at] {
                chords
                    .entry(face)
                    .or_default()
                    .push(std::mem::take(&mut run));
            }
            run.clear();
        }
    }
    Some(chords)
}

/// Every face of the mesh, those with the line's points on or in them parted along it, and
/// the face each came from.
fn rebuilt(
    (mesh, placed): (&Mesh, &Placed),
    faces_at: &FastMap<u32, Vec<usize>>,
    chords: &FastMap<usize, Vec<Vec<u32>>>,
) -> Option<(Vec<[u32; 3]>, Vec<u32>)> {
    let mut touched: FastSet<usize> = chords.keys().copied().collect();
    for edge in placed.on_edge.keys() {
        touched.extend(faces_of(At::Edge(*edge), faces_at));
    }
    let mut faces = Vec::with_capacity(mesh.faces.len() + 4 * touched.len());
    let mut parent = Vec::with_capacity(faces.capacity());
    for (face, ids) in mesh.faces.iter().enumerate() {
        if !touched.contains(&face) {
            faces.push(*ids);
            parent.push(face as u32);
            continue;
        }
        let own = chords.get(&face).map_or(&[][..], Vec::as_slice);
        let pieces = faces::parted((mesh, placed), face, own)?;
        parent.extend(std::iter::repeat_n(face as u32, pieces.len()));
        faces.extend(pieces);
    }
    Some((faces, parent))
}

/// Each step of the line with the face that walks it, under, and the one that walks it back,
/// over; none where a step is no edge of the mesh made.
fn segments(mesh: &Mesh, placed: &Placed) -> Option<Vec<Segment>> {
    let on_line: FastSet<u32> = placed.nodes.iter().map(|(vertex, _)| *vertex).collect();
    let mut walking: FastMap<(u32, u32), u32> = FastMap::default();
    for (face, ids) in mesh.faces.iter().enumerate() {
        for side in 0..3 {
            let (from, to) = (ids[side], ids[(side + 1) % 3]);
            if on_line.contains(&from) && on_line.contains(&to) {
                walking.insert((from, to), face as u32);
            }
        }
    }
    let count = placed.nodes.len();
    (0..count)
        .map(|at| {
            let (from, to) = (placed.nodes[at].0, placed.nodes[(at + 1) % count].0);
            Some(Segment {
                from,
                to,
                under: *walking.get(&(from, to))?,
                over: *walking.get(&(to, from))?,
            })
        })
        .collect()
}

/// Whether each face of `split` is on the line's left, over it, by what it stays joined to
/// across every edge but the line's; none where the line leaves the two sides joined, an edge
/// has one face, or a shell the line is not on lies inside `looped`.
fn over(split: &Split, looped: &LoopRing, bordered: bool) -> Option<Vec<bool>> {
    let walls: FastSet<(u32, u32)> = (split.segments.iter())
        .map(|segment| (segment.from.min(segment.to), segment.from.max(segment.to)))
        .collect();
    let mut joined = Components::new(split.mesh.faces.len());
    let mut first: FastMap<(u32, u32), (u32, u32)> = FastMap::default();
    for (face, ids) in split.mesh.faces.iter().enumerate() {
        for side in 0..3 {
            let (from, to) = (ids[side], ids[(side + 1) % 3]);
            let edge = (from.min(to), from.max(to));
            let (other, faces) = first.entry(edge).or_insert((face as u32, 0));
            *faces += 1;
            if !walls.contains(&edge) {
                joined.union(*other, face as u32);
            }
        }
    }
    let open = first.values().filter(|(_, faces)| *faces < 2);
    if !bordered && open.clone().next().is_some() {
        return None;
    }
    let (labels, count) = joined.labels();
    let mut reaches_out = vec![false; count];
    for (face, _) in open {
        reaches_out[labels[*face as usize] as usize] = true;
    }
    let (mut left, mut right) = (vec![false; count], vec![false; count]);
    for segment in &split.segments {
        left[labels[segment.over as usize] as usize] = true;
        right[labels[segment.under as usize] as usize] = true;
    }
    if left.iter().zip(&right).any(|(left, right)| *left && *right) {
        return None;
    }
    let apart = |label: u32| {
        let label = label as usize;
        !left[label] && !right[label] && !reaches_out[label]
    };
    if holds_a_shell(split, (&labels, apart), looped) {
        return None;
    }
    Some(labels.iter().map(|label| left[*label as usize]).collect())
}

/// Whether a face of a shell `apart` says the line is not on, by its `labels`, has a corner
/// inside `looped`, seen along the loop's normal.
fn holds_a_shell(
    split: &Split,
    (labels, apart): (&[u32], impl Fn(u32) -> bool),
    looped: &LoopRing,
) -> bool {
    let inside = |at: u32| {
        let flat = looped.frame.flat(split.mesh.vertices[at as usize]);
        ring_contains(looped.ring.iter().copied(), flat)
    };
    let (low, high) = looped.bounds();
    let in_box = |at: u32| {
        let flat = looped.frame.flat(split.mesh.vertices[at as usize]);
        flat.cmpge(low).all() && flat.cmple(high).all()
    };
    (split.mesh.faces.iter().zip(labels))
        .filter(|(_, label)| apart(**label))
        .any(|(ids, _)| ids.iter().any(|at| in_box(*at) && inside(*at)))
}

#[cfg(test)]
mod tests;
