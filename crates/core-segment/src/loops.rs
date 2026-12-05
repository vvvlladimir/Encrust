//! Each part's border with the parts left as a line a cut follows, its teeth evened out, and
//! the points about every `LOOP_STEP_MM` along it to move it by.

use core_geometry::{Bvh, FastMap, Mesh, Scalar, Vec3};
use rayon::prelude::*;

use crate::error::SegmentError;
use crate::faces::FaceGraph;
use crate::order::cutting_order;
use crate::segmentation::Segments;

mod cuttable;
mod even;

pub(crate) use cuttable::cuttable;
use even::evened;

/// How far apart the points to move a loop by are, mm, at most.
const LOOP_STEP_MM: Scalar = 2.0;
/// How far apart a loop's line keeps its points, mm, at most: a step's chord strays under
/// 0.01 mm off a bend of 1 mm radius.
const LINE_STEP_MM: Scalar = 0.25;
/// Points a loop keeps at least, so a small one still spans a film.
const FEWEST_POINTS: Scalar = 8.0;

/// A loop on the border of a part with the parts still joined to it, to cut it off along.
#[derive(Debug, Clone, PartialEq)]
pub struct PartLoop {
    /// The line the cut follows, on the surface in the mesh's frame, a point about every
    /// `LINE_STEP_MM`.
    pub line: Vec<Vec3>,
    /// The points of `line` to move it by, by index, rising; an arc's ends among them.
    pub handles: Vec<usize>,
    /// Whether `line` closes; an arc ends where a part cut off before met this one, and the
    /// walk over the cut surface closes it.
    pub closed: bool,
    /// The part it takes off, then the one it borders along most of its length.
    pub parts: [u32; 2],
}

/// The loops that cut the parts of `segments` off `mesh`, the mesh they were painted on, in
/// the order to cut them, a part with one neighbour first; [`SegmentError::OtherMesh`] where
/// `segments` paints another.
pub fn cut_loops(mesh: &Mesh, segments: &Segments) -> Result<Vec<PartLoop>, SegmentError> {
    if segments.part_of_face.len() != mesh.faces.len() {
        return Err(SegmentError::OtherMesh {
            faces: mesh.faces.len(),
            labelled: segments.part_of_face.len(),
        });
    }
    let graph = FaceGraph::of(mesh);
    let parted = Parted::of(&graph, segments);
    let bvh = Bvh::build(mesh);
    let mut gone = vec![false; segments.count];
    let mut loops = Vec::new();
    for part in cutting_order(&parted.neighbours, &parted.areas_mm2) {
        gone[part as usize] = true;
        for chain in chained(&parted.edges_left(part, &gone)) {
            let beside = chain.beside;
            let line = parted.points_of(&chain, &bvh);
            let handles = handles(&line, chain.closed);
            if handles.len() < 3 {
                continue;
            }
            loops.push(PartLoop {
                line,
                handles,
                closed: chain.closed,
                parts: [part, beside],
            });
        }
    }
    Ok(loops)
}

/// A mesh painted into parts, read for the borders between them.
struct Parted<'g> {
    graph: &'g FaceGraph<'g>,
    /// The edges between two parts, keyed lower part first, wound as its faces wind them.
    borders: FastMap<[u32; 2], Vec<[u32; 2]>>,
    neighbours: Vec<Vec<u32>>,
    areas_mm2: Vec<Scalar>,
}

impl<'g> Parted<'g> {
    fn of(graph: &'g FaceGraph<'g>, segments: &Segments) -> Self {
        let borders = border_edges(graph, segments);
        let mut neighbours: Vec<Vec<u32>> = vec![Vec::new(); segments.count];
        for [a, b] in borders.keys() {
            neighbours[*a as usize].push(*b);
            neighbours[*b as usize].push(*a);
        }
        let mut areas_mm2 = vec![0.0; segments.count];
        for (face, part) in segments.part_of_face.iter().enumerate() {
            areas_mm2[*part as usize] += graph.areas_mm2[face];
        }
        Self {
            graph,
            borders,
            neighbours,
            areas_mm2,
        }
    }

    /// The edges between `part` and the parts not `gone`, wound as `part`'s faces wind them,
    /// each with the part across it.
    fn edges_left(&self, part: u32, gone: &[bool]) -> Vec<([u32; 2], u32)> {
        (self.neighbours[part as usize].iter())
            .filter(|other| !gone[**other as usize])
            .flat_map(|&other| {
                let flipped = part > other;
                let pair = [part.min(other), part.max(other)];
                (self.borders[&pair].iter())
                    .map(move |&[from, to]| (if flipped { [to, from] } else { [from, to] }, other))
            })
            .collect()
    }

    /// The line along `chain`, the teeth of the faces it runs round evened out.
    fn points_of(&self, chain: &Chain, bvh: &Bvh) -> Vec<Vec3> {
        let vertices = &self.graph.mesh.vertices;
        let corners: Vec<Vec3> = (chain.corners.iter())
            .map(|at| vertices[*at as usize])
            .collect();
        let step_mm = loop_step_mm(&corners);
        let even = evened(&corners, chain.closed, step_mm / 2.0, bvh);
        spaced(even, LINE_STEP_MM.min(step_mm / 2.0), chain.closed)
    }
}

/// The edges between two parts, each as the lower part's face winds it, by the pair.
fn border_edges(graph: &FaceGraph<'_>, segments: &Segments) -> FastMap<[u32; 2], Vec<[u32; 2]>> {
    let part = &segments.part_of_face;
    (0..graph.len())
        .into_par_iter()
        .fold(FastMap::default, |mut found, face| {
            for other in graph.neighbours(face) {
                let (mine, theirs) = (part[face], part[other]);
                if mine < theirs
                    && let Some(edge) = graph.mesh.shared_edge(face, other)
                {
                    found
                        .entry([mine, theirs])
                        .or_insert_with(Vec::new)
                        .push(edge);
                }
            }
            found
        })
        .reduce(FastMap::default, |mut into, from| {
            for (pair, mut edges) in from {
                into.entry(pair).or_insert_with(Vec::new).append(&mut edges);
            }
            into
        })
}

/// A run of border edges.
struct Chain {
    corners: Vec<u32>,
    /// The part it borders along most of its length.
    beside: u32,
    closed: bool,
}

/// The chains `edges` make: arcs from where one starts first, then closed loops.
fn chained(edges: &[([u32; 2], u32)]) -> Vec<Chain> {
    let mut sorted = edges.to_vec();
    sorted.sort_unstable();
    let mut next: FastMap<u32, Vec<([u32; 2], u32)>> = FastMap::default();
    let mut entered: FastMap<u32, usize> = FastMap::default();
    for edge in &sorted {
        next.entry(edge.0[0]).or_default().push(*edge);
        *entered.entry(edge.0[1]).or_default() += 1;
    }
    let arcs = (sorted.iter()).filter(|(edge, _)| !entered.contains_key(&edge[0]));
    let starts: Vec<u32> = arcs.chain(&sorted).map(|(edge, _)| edge[0]).collect();
    let mut chains = Vec::new();
    for start in starts {
        let mut chain = vec![start];
        let mut beside: FastMap<u32, usize> = FastMap::default();
        let mut closed = false;
        // Each step takes an edge out of `next`, so the walk ends within the edges' count.
        while let Some(([_, to], other)) = next
            .get_mut(chain.last().unwrap_or(&start))
            .and_then(Vec::pop)
        {
            *beside.entry(other).or_default() += 1;
            if to == start {
                closed = true;
                break;
            }
            chain.push(to);
        }
        let most = beside
            .into_iter()
            .max_by_key(|(other, count)| (*count, std::cmp::Reverse(*other)));
        if let (true, Some((other, _))) = (chain.len() >= 3, most) {
            chains.push(Chain {
                corners: chain,
                beside: other,
                closed,
            });
        }
    }
    chains
}

fn loop_step_mm(points: &[Vec3]) -> Scalar {
    LOOP_STEP_MM.min(perimeter_mm(points) / FEWEST_POINTS)
}

/// `all` kept `step_mm` apart, an arc's last point kept too.
fn spaced(all: Vec<Vec3>, step_mm: Scalar, closed: bool) -> Vec<Vec3> {
    let end = (!closed).then(|| all.last().copied()).flatten();
    let mut kept: Vec<Vec3> = Vec::new();
    for point in all {
        if kept
            .last()
            .is_none_or(|last| last.distance(point) >= step_mm)
        {
            kept.push(point);
        }
    }
    let near_start = |last: &Vec3| kept.len() > 3 && kept[0].distance(*last) < step_mm;
    if closed && kept.last().is_some_and(near_start) {
        kept.pop();
    }
    if let Some(end) = end.filter(|end| kept.last() != Some(end)) {
        kept.push(end);
    }
    kept
}

/// The points of `line` to move it by, about `LOOP_STEP_MM` apart along it, closer on a loop
/// too short for `FEWEST_POINTS` of them; an arc's ends among them.
fn handles(line: &[Vec3], closed: bool) -> Vec<usize> {
    let Some(last) = line.len().checked_sub(1) else {
        return Vec::new();
    };
    let step_mm = loop_step_mm(line);
    let mut kept = vec![0];
    let mut since_mm = 0.0;
    for at in 1..line.len() {
        since_mm += line[at].distance(line[at - 1]);
        if since_mm >= step_mm {
            kept.push(at);
            since_mm = 0.0;
        }
    }
    let left_mm = if closed {
        since_mm + line[last].distance(line[0])
    } else {
        since_mm
    };
    // What is left past the last is too short a step: it goes, or for an arc, moves to the end.
    if left_mm < step_mm / 2.0 && kept.len() > 3 {
        kept.pop();
    }
    if !closed && kept.last() != Some(&last) {
        kept.push(last);
    }
    kept
}

/// The length round `points` as a closed loop, mm.
fn perimeter_mm(points: &[Vec3]) -> Scalar {
    (0..points.len())
        .map(|at| points[at].distance(points[(at + 1) % points.len()]))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A straight run along x of `length_mm`, a point every `step_mm`.
    fn run(length_mm: Scalar, step_mm: Scalar) -> Vec<Vec3> {
        let count = (length_mm / step_mm).round() as usize;
        (0..=count)
            .map(|at| Vec3::new(at as Scalar * step_mm, 0.0, 0.0))
            .collect()
    }

    #[test]
    fn an_arc_is_moved_by_points_2_mm_apart_and_by_both_its_ends() {
        let line = run(8.5, 0.25);
        let handles = handles(&line, false);
        let at: Vec<Scalar> = handles.iter().map(|index| line[*index].x).collect();
        assert_eq!(
            at,
            [0.0, 2.0, 4.0, 6.0, 8.5],
            "the last 0.5 mm too short a step"
        );
    }

    #[test]
    fn a_closed_loop_has_no_point_beside_its_first() {
        let corners = [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)];
        let square: Vec<Vec3> = (0..64)
            .map(|at| {
                let (side, along) = (at / 16, (at % 16) as Scalar / 16.0);
                let (from, to) = (corners[side], corners[(side + 1) % 4]);
                Vec3::new(
                    from.0 + (to.0 - from.0) * along,
                    from.1 + (to.1 - from.1) * along,
                    0.0,
                )
            })
            .collect();
        let handles = handles(&square, true);
        assert_eq!(
            handles,
            [0, 8, 16, 24, 32, 40, 48, 56],
            "every 2 mm of 16 mm round"
        );
    }

    #[test]
    fn a_line_keeps_an_arcs_end_however_near_its_last_step() {
        let mut line = run(1.0, 0.1);
        line.push(Vec3::new(1.05, 0.0, 0.0));
        let kept = spaced(line, 0.25, false);
        assert_eq!(kept.first().map(|at| at.x), Some(0.0));
        assert_eq!(kept.last().map(|at| at.x), Some(1.05), "the arc's end");
        assert!(kept.windows(2).all(|pair| pair[0].distance(pair[1]) < 0.35));
    }
}
