//! A painting redrawn along a cut that was moved: the faces between its old line and its new
//! one change part. See `docs/design/segmentation.md`, "A moved cut".

use std::collections::VecDeque;
use std::ops::ControlFlow;

use core_geometry::{
    Adjacency, Bvh, Components, FastMap, FastSet, Mat4, Mesh, Scalar, SurfacePoint, Triangle, Vec3,
    cell_of_point, cells_around, surface_path,
};

/// No side yet: a face the new line crosses, or one of a part cut off before.
const NONE: u32 = u32::MAX;

/// The share of both sides one group holds where the line let them through: what it still
/// closes off is a sliver.
const LEAKED: f64 = 0.98;

/// The least cell of the grid a moved cut's old points are matched to the border in, mm.
const MIN_CELL_MM: Scalar = 1e-3;

/// Times the grid is widened, by [`WIDENED`] each, where no corner lies a cell from a moved
/// cut's old points.
const WIDENINGS: usize = 4;
const WIDENED: Scalar = 4.0;

/// A cut that was moved.
#[derive(Debug, Clone, PartialEq)]
pub struct MovedCut {
    /// The part it takes off.
    pub part: u32,
    /// The parts cut off before it, which it leaves as they are.
    pub gone: Vec<u32>,
    /// Points on the border it ran along until now.
    pub was: Vec<Vec3>,
    /// The line as it runs over the surface now, walked: a point on each edge it crosses, so
    /// each segment's middle lies in the face it crosses.
    pub line: Vec<Vec3>,
    /// Whether the line closes; an arc ends on the parts gone.
    pub closed: bool,
}

/// The corner of the least distance among `offs`, the lower on a tie.
fn nearest(offs: impl Iterator<Item = (Scalar, u32)>) -> Option<u32> {
    (offs.min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))).map(|(_, at)| at)
}

/// The faces of `mesh`, painted as `part_of_face` says, that change part for `cut`, each with
/// its new one; `None` where its line no longer parts the two sides.
pub fn recut(
    read: (&Mesh, &Adjacency, &Bvh),
    part_of_face: &[u32],
    cut: &MovedCut,
) -> Option<Vec<(usize, u32)>> {
    let gone: FastSet<u32> = cut.gone.iter().copied().collect();
    let mut sides = Sides {
        read,
        part_of_face,
        cut,
        in_play: part_of_face
            .iter()
            .map(|part| !gone.contains(part))
            .collect(),
        opened: FastSet::default(),
    };
    sides.opened = sides.old_border();
    let walls = sides.walls();
    let (group_of, areas) = sides.groups(&walls);
    let is_part = part_groups(&areas)?;
    Some(sides.repainted(&group_of, &is_part))
}

struct Sides<'a> {
    read: (&'a Mesh, &'a Adjacency, &'a Bvh),
    part_of_face: &'a [u32],
    cut: &'a MovedCut,
    /// The faces of the parts not gone.
    in_play: Vec<bool>,
    /// The edges of the border the cut ran along, which no longer part anything.
    opened: FastSet<[u32; 2]>,
}

impl Sides<'_> {
    fn neighbours(&self, face: usize) -> impl Iterator<Item = usize> + '_ {
        let (_, adjacency, _) = self.read;
        adjacency.neighbours(face).iter().map(|&at| at as usize)
    }

    /// The edge two faces share, lower corner first.
    fn edge(&self, face: usize, other: usize) -> Option<[u32; 2]> {
        let [from, to] = self.read.0.shared_edge(face, other)?;
        Some([from.min(to), from.max(to)])
    }

    fn at(&self, corner: u32) -> Vec3 {
        self.read.0.vertices[corner as usize]
    }

    /// The chain of the part's border that runs nearest the points it ran along: another cut
    /// of the same part keeps its own.
    fn old_border(&self) -> FastSet<[u32; 2]> {
        let part = self.cut.part;
        let mine = (0..self.part_of_face.len()).filter(|face| self.part_of_face[*face] == part);
        let edges: Vec<[u32; 2]> = mine
            .flat_map(|face| {
                self.neighbours(face)
                    .filter(|other| self.in_play[*other] && self.part_of_face[*other] != part)
                    .filter_map(move |other| self.edge(face, other))
            })
            .collect();
        let mut number: FastMap<u32, u32> = FastMap::default();
        for corner in edges.iter().flatten() {
            let next = number.len() as u32;
            number.entry(*corner).or_insert(next);
        }
        let mut chains = Components::new(number.len());
        for [from, to] in &edges {
            chains.union(number[from], number[to]);
        }
        let Some(corner) = self.nearest_corner(&edges, &number.keys().copied().collect::<Vec<_>>())
        else {
            return FastSet::default();
        };
        let chain = chains.find(number[&corner]);
        (edges.into_iter())
            .filter(|[from, _]| chains.find(number[from]) == chain)
            .collect()
    }

    /// The corner of `corners`, ends of `edges`, nearest a point the cut ran along, through a
    /// grid an edge long: those points lie on the border, so one is a cell away.
    fn nearest_corner(&self, edges: &[[u32; 2]], corners: &[u32]) -> Option<u32> {
        let longest = edges
            .iter()
            .map(|[from, to]| self.at(*from).distance(self.at(*to)));
        let edge_mm = longest.fold(MIN_CELL_MM, Scalar::max);
        (0..WIDENINGS).find_map(|widened| {
            let cell_mm = edge_mm * WIDENED.powi(i32::try_from(widened).unwrap_or(i32::MAX));
            self.nearest_in_grid(corners, cell_mm)
        })
    }

    fn nearest_in_grid(&self, corners: &[u32], cell_mm: Scalar) -> Option<u32> {
        let mut grid: FastMap<[i32; 3], Vec<u32>> = FastMap::default();
        for corner in corners {
            let cell = cell_of_point(self.at(*corner), cell_mm);
            grid.entry(cell).or_default().push(*corner);
        }
        let near = |was: &Vec3| {
            let cells = cells_around(cell_of_point(*was, cell_mm));
            cells.filter_map(|cell| grid.get(&cell)).flatten().copied()
        };
        let off = |was: &Vec3, at: u32| (was.distance_squared(self.at(at)), at);
        nearest((self.cut.was.iter()).flat_map(|was| near(was).map(move |at| off(was, at))))
    }

    /// The faces the new line crosses, an arc's carried on to the parts gone.
    fn walls(&self) -> Vec<bool> {
        let mut walls = vec![false; self.part_of_face.len()];
        let mut mark = |line: &[Vec3]| {
            let middles = line.windows(2).map(|ends| (ends[0] + ends[1]) / 2.0);
            for point in middles.chain(line.iter().copied()) {
                if let Some(closest) = self.read.2.closest(point) {
                    walls[closest.face] = true;
                }
            }
        };
        let line = &self.cut.line;
        mark(line);
        let (Some(first), Some(last)) = (line.first(), line.last()) else {
            return walls;
        };
        if self.cut.closed {
            mark(&[*last, *first]);
            return walls;
        }
        let shore = self.shore();
        for end in [*first, *last] {
            if let Some(path) = self.to_shore(end, &shore) {
                mark(&path);
            }
        }
        walls
    }

    /// Where the faces in play meet those of the parts gone.
    fn shore(&self) -> Vec<SurfacePoint> {
        let inside = (0..self.in_play.len()).filter(|face| self.in_play[*face]);
        inside
            .flat_map(|face| {
                (self.neighbours(face).filter(|other| !self.in_play[*other]))
                    .filter_map(move |other| self.edge(face, other))
                    .flatten()
                    .map(move |corner| SurfacePoint {
                        face,
                        point: self.at(corner),
                    })
            })
            .collect()
    }

    fn to_shore(&self, end: Vec3, shore: &[SurfacePoint]) -> Option<Vec<Vec3>> {
        let (mesh, adjacency, bvh) = self.read;
        let off = |at: &SurfacePoint| at.point.distance_squared(end);
        let to = *shore.iter().min_by(|a, b| off(a).total_cmp(&off(b)))?;
        let closest = bvh.closest(end)?;
        let from = SurfacePoint {
            face: closest.face,
            point: closest.point,
        };
        let mut watch = |_: Scalar| ControlFlow::Continue(());
        let path = surface_path(mesh, adjacency, Mat4::IDENTITY, from, to, &mut watch).ok()?;
        Some(path.points)
    }

    /// Whether nothing but the new line can part two faces: both on one side, or across the
    /// border the cut ran along.
    fn open(&self, face: usize, other: usize) -> bool {
        let is_part = |face: usize| self.part_of_face[face] == self.cut.part;
        is_part(face) == is_part(other)
            || (self.edge(face, other)).is_some_and(|edge| self.opened.contains(&edge))
    }

    /// The group of each face the new line leaves joined, and each group's area in the part
    /// and out of it, mm².
    fn groups(&self, walls: &[bool]) -> (Vec<u32>, Vec<[f64; 2]>) {
        let mut group_of = vec![NONE; walls.len()];
        let mut areas: Vec<[f64; 2]> = Vec::new();
        let mut waiting = Vec::new();
        for seed in 0..walls.len() {
            if walls[seed] || !self.in_play[seed] || group_of[seed] != NONE {
                continue;
            }
            let group = areas.len() as u32;
            let mut area = [0.0; 2];
            group_of[seed] = group;
            waiting.push(seed);
            while let Some(face) = waiting.pop() {
                let outside = usize::from(self.part_of_face[face] != self.cut.part);
                let [a, b, c] = self.read.0.faces[face].map(|corner| self.at(corner));
                area[outside] += f64::from(Triangle::new(a, b, c).area());
                for other in self.neighbours(face) {
                    if self.in_play[other]
                        && !walls[other]
                        && group_of[other] == NONE
                        && self.open(face, other)
                    {
                        group_of[other] = group;
                        waiting.push(other);
                    }
                }
            }
            areas.push(area);
        }
        (group_of, areas)
    }

    /// The faces whose part changes: each group takes its side's, and what the line crosses
    /// the part beside it.
    fn repainted(&self, group_of: &[u32], is_part: &[bool]) -> Vec<(usize, u32)> {
        let part = self.cut.part;
        let side = |face: usize| is_part.get(group_of[face] as usize).copied();
        let mut to = vec![NONE; group_of.len()];
        let mut queue = VecDeque::new();
        for (face, now) in self.part_of_face.iter().enumerate() {
            to[face] = match side(face) {
                Some(true) => part,
                Some(false) if *now != part => *now,
                _ => continue,
            };
            queue.push_back(face);
        }
        while let Some(face) = queue.pop_front() {
            for other in self.neighbours(face) {
                if !self.in_play[other] || to[other] != NONE {
                    continue;
                }
                let now = self.part_of_face[other];
                // What the part gives up goes to a part beside, and never back to it.
                if side(other) == Some(false) && to[face] == part {
                    continue;
                }
                to[other] = if to[face] != part && now != part {
                    now
                } else {
                    to[face]
                };
                queue.push_back(other);
            }
        }
        let changed = (to.into_iter().enumerate())
            .filter(|(face, to)| *to != NONE && *to != self.part_of_face[*face]);
        changed.collect()
    }
}

/// Whether each group is the part's side, by which side it holds the larger share of; `None`
/// where one group holds nearly all of both, or a side keeps none.
fn part_groups(areas: &[[f64; 2]]) -> Option<Vec<bool>> {
    let total = |side: usize| areas.iter().map(|area| area[side]).sum::<f64>();
    let totals = [total(0), total(1)];
    let shares: Vec<[f64; 2]> = (areas.iter())
        .map(|area| [0, 1].map(|side| area[side] / totals[side].max(f64::MIN_POSITIVE)))
        .collect();
    if shares
        .iter()
        .any(|[part, rest]| *part > LEAKED && *rest > LEAKED)
    {
        return None;
    }
    let sides: Vec<bool> = shares.iter().map(|[part, rest]| part > rest).collect();
    (sides.contains(&true) && sides.contains(&false)).then_some(sides)
}

#[cfg(test)]
mod tests;
