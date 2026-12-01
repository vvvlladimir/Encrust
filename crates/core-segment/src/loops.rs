//! Each part's border with the parts left as loops of points a cut can follow, one about every
//! `LOOP_STEP_MM`; the cut walks over the surface between them, which pulls the loop taut.

use core_geometry::{Bvh, FastMap, Mesh, Scalar, Vec3};
use rayon::prelude::*;

use crate::faces::FaceGraph;
use crate::order::cutting_order;
use crate::segmentation::Segments;

mod even;
mod inward;

use even::evened;
use inward::inward_edges;

/// How far apart a loop's points are kept, mm, at most.
const LOOP_STEP_MM: Scalar = 2.0;
/// Points a loop keeps at least, so a small one still spans a film.
const FEWEST_POINTS: Scalar = 8.0;

/// A loop on the border of a part with the parts still joined to it, to cut it off along.
#[derive(Debug, Clone, PartialEq)]
pub struct PartLoop {
    /// On the surface, in the mesh's frame. Closed, or an arc between two points where a part
    /// cut off before met this one: the walk over the cut surface closes it.
    pub points: Vec<Vec3>,
    /// The same loop moved into the part, further each, to try in turn where the film over
    /// `points` would slice into the rest, as at a limb's slanted join.
    pub inward: Vec<Vec<Vec3>>,
    /// The part it takes off, then the one it borders along most of its length.
    pub parts: [u32; 2],
}

/// The loops that cut the parts of `segments` off `mesh`, the mesh they were painted on, in
/// the order to cut them: each part's border with those not yet cut off, a part with one
/// neighbour first.
pub fn cut_loops(mesh: &Mesh, segments: &Segments) -> Vec<PartLoop> {
    let parted = Parted::of(mesh, segments);
    let mut gone = vec![false; segments.count];
    let mut loops = Vec::new();
    for part in cutting_order(&parted.neighbours, &parted.areas_mm2) {
        gone[part as usize] = true;
        let chains = chained(&parted.edges_left(part, &gone));
        let lone = chains.len() == 1;
        for chain in chains {
            let beside = chain.beside;
            let points = parted.points_of(&chain);
            if points.len() < 3 {
                continue;
            }
            let inward = if lone {
                parted.inward_rings((part, beside), &gone, perimeter_mm(&points))
            } else {
                Vec::new()
            };
            loops.push(PartLoop {
                points,
                inward,
                parts: [part, beside],
            });
        }
    }
    loops
}

/// A mesh painted into parts, read for the borders between them.
struct Parted<'m> {
    graph: FaceGraph<'m>,
    part_of_face: &'m [u32],
    /// The edges between two parts, keyed lower part first, wound as its faces wind them.
    borders: FastMap<[u32; 2], Vec<[u32; 2]>>,
    neighbours: Vec<Vec<u32>>,
    areas_mm2: Vec<Scalar>,
    faces_of: Vec<Vec<usize>>,
    bvh: Bvh,
}

impl<'m> Parted<'m> {
    fn of(mesh: &'m Mesh, segments: &'m Segments) -> Self {
        let graph = FaceGraph::of(mesh);
        let borders = border_edges(&graph, segments);
        let mut neighbours: Vec<Vec<u32>> = vec![Vec::new(); segments.count];
        for [a, b] in borders.keys() {
            neighbours[*a as usize].push(*b);
            neighbours[*b as usize].push(*a);
        }
        let mut areas_mm2 = vec![0.0; segments.count];
        let mut faces_of: Vec<Vec<usize>> = vec![Vec::new(); segments.count];
        for (face, part) in segments.part_of_face.iter().enumerate() {
            areas_mm2[*part as usize] += graph.areas_mm2[face];
            faces_of[*part as usize].push(face);
        }
        Self {
            graph,
            part_of_face: &segments.part_of_face,
            borders,
            neighbours,
            areas_mm2,
            faces_of,
            bvh: Bvh::build(mesh),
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

    /// `part`'s one loop moved into it at each of the depths, beside `beside`, the loop
    /// `perimeter_mm` round; a depth the part does not reach gives none.
    fn inward_rings(
        &self,
        (part, beside): (u32, u32),
        gone: &[bool],
        perimeter_mm: Scalar,
    ) -> Vec<Vec<Vec3>> {
        let left = |other: u32| !gone[other as usize];
        let faces = (
            part,
            self.faces_of[part as usize].as_slice(),
            &left as &dyn Fn(u32) -> bool,
        );
        let radius_mm = perimeter_mm / std::f32::consts::TAU;
        (inward_edges(&self.graph, self.part_of_face, faces, radius_mm).iter())
            .filter_map(|ring| {
                let tagged: Vec<([u32; 2], u32)> =
                    ring.iter().map(|edge| (*edge, beside)).collect();
                let longest =
                    (chained(&tagged).into_iter()).max_by_key(|chain| chain.corners.len())?;
                Some(self.points_of(&longest)).filter(|points| points.len() >= 3)
            })
            .collect()
    }

    /// The points of a loop along `chain`, the teeth of the faces it runs round evened out.
    fn points_of(&self, chain: &Chain) -> Vec<Vec3> {
        let vertices = &self.graph.mesh.vertices;
        let corners: Vec<Vec3> = (chain.corners.iter())
            .map(|at| vertices[*at as usize])
            .collect();
        let half_mm = loop_step_mm(&corners) / 2.0;
        thinned(evened(&corners, chain.closed, half_mm, &self.bvh))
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

/// A closed loop's points kept `LOOP_STEP_MM` apart, closer on a loop too short for
/// `FEWEST_POINTS` of them.
fn thinned(all: Vec<Vec3>) -> Vec<Vec3> {
    let step_mm = loop_step_mm(&all);
    let mut kept: Vec<Vec3> = Vec::new();
    for point in all {
        if kept
            .last()
            .is_none_or(|last| last.distance(point) >= step_mm)
        {
            kept.push(point);
        }
    }
    if kept.len() > 3 && kept[0].distance(kept[kept.len() - 1]) < step_mm {
        kept.pop();
    }
    kept
}

/// The length round `points` as a closed loop, mm.
fn perimeter_mm(points: &[Vec3]) -> Scalar {
    (0..points.len())
        .map(|at| points[at].distance(points[(at + 1) % points.len()]))
        .sum()
}
