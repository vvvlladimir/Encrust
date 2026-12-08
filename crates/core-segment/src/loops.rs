//! Each part's border with the parts left as a line a cut follows, its teeth evened out, and
//! the points about every `LOOP_STEP_MM` along it to move it by.

use core_geometry::{Bvh, FastMap, Mesh, Scalar, Vec3, polyline_length_mm, spaced_along};
use rayon::prelude::*;

use crate::error::SegmentError;
use crate::faces::FaceGraph;
use crate::order::cutting_order;
use crate::segmentation::Segments;

mod cuttable;
mod even;

pub(crate) use cuttable::cuttable;
use even::{evened, evened_off};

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

/// The loops cutting parts off `mesh` in order, single-neighbour parts first.
/// Returns [`SegmentError::OtherMesh`] if the face count differs.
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
        for chain in chained(&parted.edges_left(part, &gone), &mesh.vertices) {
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

    fn corners_of(&self, chain: &Chain) -> Vec<Vec3> {
        (chain.corners.iter())
            .map(|at| self.graph.mesh.vertices[*at as usize])
            .collect()
    }

    /// The line along `chain`, the teeth of the faces it runs round evened out.
    fn points_of(&self, chain: &Chain, bvh: &Bvh) -> Vec<Vec3> {
        let corners = self.corners_of(chain);
        let step_mm = loop_step_mm(&corners, chain.closed);
        let even = evened(&corners, chain.closed, step_mm / 2.0, bvh);
        spaced_along(&even, LINE_STEP_MM.min(step_mm / 2.0), chain.closed)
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
fn chained(edges: &[([u32; 2], u32)], vertices: &[Vec3]) -> Vec<Chain> {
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
        let mut beside: FastMap<u32, Scalar> = FastMap::default();
        let mut closed = false;
        // Each step takes an edge out of `next`, so the walk ends within the edges' count.
        while let Some(([from, to], other)) = next
            .get_mut(chain.last().unwrap_or(&start))
            .and_then(Vec::pop)
        {
            *beside.entry(other).or_default() +=
                vertices[from as usize].distance(vertices[to as usize]);
            if to == start {
                closed = true;
                break;
            }
            chain.push(to);
        }
        let most = beside
            .into_iter()
            .max_by(|(a, a_mm), (b, b_mm)| a_mm.total_cmp(b_mm).then_with(|| b.cmp(a)));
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

/// `LOOP_STEP_MM`, closer on a loop too short for `FEWEST_POINTS` of them; an arc spans no film.
fn loop_step_mm(points: &[Vec3], closed: bool) -> Scalar {
    if !closed {
        return LOOP_STEP_MM;
    }
    LOOP_STEP_MM.min(polyline_length_mm(points, true) / FEWEST_POINTS)
}

/// The points of `line` to move it by, [`loop_step_mm`] apart along it; an arc's ends among them.
fn handles(line: &[Vec3], closed: bool) -> Vec<usize> {
    let Some(last) = line.len().checked_sub(1) else {
        return Vec::new();
    };
    let step_mm = loop_step_mm(line, closed);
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
    fn a_border_uses_the_neighbour_along_the_most_millimetres() {
        let vertices = [0.0, 0.5, 1.0, 4.0].map(|x| Vec3::X * x);
        let edges = [([0, 1], 0), ([1, 2], 0), ([2, 3], 1)];
        let chains = chained(&edges, &vertices);
        assert_eq!(chains.len(), 1);
        assert_eq!(
            chains[0].beside, 1,
            "3 mm beside part 1, only 1 mm beside part 0"
        );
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
    fn a_short_arc_is_moved_by_points_2_mm_apart_with_no_chord_counted() {
        let line = run(6.0, 0.25);
        let at: Vec<Scalar> = (handles(&line, false).iter())
            .map(|index| line[*index].x)
            .collect();
        assert_eq!(
            at,
            [0.0, 2.0, 4.0, 6.0],
            "only a loop under 16 mm is closer"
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
}
