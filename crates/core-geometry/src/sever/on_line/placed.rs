//! The points of a line walked over a mesh, each placed on a corner, an edge or inside a face
//! of it, and made a point of the mesh.

use crate::{Bvh, FastMap, FastSet, Mesh, Scalar, Vec3};

use super::Line;

/// Farther than this off the surface, mm, a point was not walked over it.
const OFF_MM: Scalar = 1e-3;

/// Nearer a corner or a point already made than this, mm, a point is that one: no cut face is
/// left without area, and points an `f32` apart are not told apart by their order.
const SAME_MM: Scalar = 1e-3;

/// Nearer an edge than this, mm, a point is on it: a walk puts its crossings there to rounding.
const EDGE_MM: Scalar = 1e-4;

/// Where on a mesh a point of the line lies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) enum At {
    Corner(u32),
    /// On the edge between two corners, lower first.
    Edge([u32; 2]),
    Inside(usize),
}

/// The line's points made points of a mesh: the mesh's own and those added on its edges and
/// inside its faces.
pub(super) struct Placed {
    pub vertices: Vec<Vec3>,
    /// The line, a point of `vertices` each and where it lies, none the same as the next.
    pub nodes: Vec<(u32, At)>,
    /// The points added on each edge, by the edge, lower corner first.
    pub on_edge: FastMap<[u32; 2], Vec<u32>>,
}

/// `line` placed on `mesh`, closed, a point on the edge it crossed where known; none where a
/// point of it is off the surface, or it has fewer than three.
pub(super) fn placed(mesh: &Mesh, bvh: &Bvh, line: Line<'_>) -> Option<Placed> {
    let mut placed = Placed {
        vertices: mesh.vertices.clone(),
        nodes: Vec::with_capacity(line.points.len()),
        on_edge: FastMap::default(),
    };
    let mut nodes = Vec::with_capacity(line.points.len());
    for (index, point) in line.points.iter().enumerate() {
        let crossed = line
            .crossed_at(index)
            .and_then(|edge| on_edge(mesh, edge, *point));
        let (at, on) = match crossed {
            Some(on_edge) => on_edge,
            None => locate(mesh, bvh, *point)?,
        };
        nodes.push((placed.vertex(at, on), at));
    }
    placed.nodes = placed.tidied(&nodes);
    let kept: FastSet<u32> = placed.nodes.iter().map(|(vertex, _)| *vertex).collect();
    for points in placed.on_edge.values_mut() {
        points.retain(|at| kept.contains(at));
    }
    placed.on_edge.retain(|_, points| !points.is_empty());
    (placed.nodes.len() >= 3).then_some(placed)
}

impl Placed {
    /// The point of the mesh at `on`, lying `at`: a corner, or one added there before or now.
    fn vertex(&mut self, at: At, on: Vec3) -> u32 {
        match at {
            At::Corner(corner) => corner,
            At::Edge(edge) => {
                let vertices = &mut self.vertices;
                let points = self.on_edge.entry(edge).or_default();
                let same = |at: &&u32| vertices[**at as usize].distance(on) < SAME_MM;
                if let Some(same) = points.iter().find(same) {
                    return *same;
                }
                vertices.push(on);
                points.push((vertices.len() - 1) as u32);
                (vertices.len() - 1) as u32
            }
            At::Inside(_) => {
                self.vertices.push(on);
                (self.vertices.len() - 1) as u32
            }
        }
    }

    /// `nodes` stepping along an edge through each point on it between, and with no step back
    /// over the one before: a walk that crosses an edge and comes back crosses nothing.
    fn tidied(&self, nodes: &[(u32, At)]) -> Vec<(u32, At)> {
        let count = nodes.len();
        let mut kept: Vec<(u32, At)> = Vec::with_capacity(count);
        let through = (0..count).flat_map(|at| {
            let (from, to) = (nodes[at], nodes[(at + 1) % count]);
            std::iter::once(from).chain(self.between(from, to))
        });
        for node in through {
            let back = kept.len().checked_sub(2).map(|at| kept[at].0);
            if back == Some(node.0) {
                kept.pop();
            } else if kept.last().is_none_or(|last| last.0 != node.0) {
                kept.push(node);
            }
        }
        // Where the line closes, each round takes a point away, so it ends.
        while let [first, second, .., before, last] = kept[..] {
            if first.0 == last.0 {
                kept.pop();
            } else if second.0 == last.0 {
                kept.pop();
                kept.remove(0);
            } else if before.0 == first.0 {
                kept.pop();
            } else {
                break;
            }
        }
        kept
    }

    /// The points between `from` and `to` on the edge both lie on, in order; none where they
    /// share no edge.
    fn between(&self, from: (u32, At), to: (u32, At)) -> Vec<(u32, At)> {
        let Some(edge) = shared_edge(from.1, to.1) else {
            return Vec::new();
        };
        let start = self.vertices[edge[0] as usize];
        let along = |at: u32| self.vertices[at as usize].distance_squared(start);
        let mut points: Vec<u32> = self.on_edge.get(&edge).cloned().unwrap_or_default();
        points.extend(edge);
        points.sort_by(|a, b| along(*a).total_cmp(&along(*b)));
        let (Some(a), Some(b)) = (
            points.iter().position(|at| *at == from.0),
            points.iter().position(|at| *at == to.0),
        ) else {
            return Vec::new();
        };
        let place = |at: u32| {
            if edge.contains(&at) {
                (at, At::Corner(at))
            } else {
                (at, At::Edge(edge))
            }
        };
        match a.cmp(&b) {
            std::cmp::Ordering::Less => points[a + 1..b].iter().map(|at| place(*at)).collect(),
            std::cmp::Ordering::Greater => {
                points[b + 1..a].iter().rev().map(|at| place(*at)).collect()
            }
            std::cmp::Ordering::Equal => Vec::new(),
        }
    }

    /// The corners the line's points stand on or beside, with every face that has one.
    pub fn faces_at(&self, mesh: &Mesh) -> FastMap<u32, Vec<usize>> {
        let mut corners: FastSet<u32> = FastSet::default();
        for (_, at) in &self.nodes {
            match at {
                At::Corner(corner) => {
                    corners.insert(*corner);
                }
                At::Edge(edge) => corners.extend(edge),
                At::Inside(_) => {}
            }
        }
        let mut faces: FastMap<u32, Vec<usize>> = FastMap::default();
        for (face, ids) in mesh.faces.iter().enumerate() {
            for corner in ids.iter().filter(|corner| corners.contains(corner)) {
                faces.entry(*corner).or_default().push(face);
            }
        }
        faces
    }
}

/// The edge two places both lie on, lower corner first: one edge, or a corner of it.
fn shared_edge(from: At, to: At) -> Option<[u32; 2]> {
    match (from, to) {
        (At::Edge(a), At::Edge(b)) => (a == b).then_some(a),
        (At::Corner(corner), At::Edge(edge)) | (At::Edge(edge), At::Corner(corner)) => {
            edge.contains(&corner).then_some(edge)
        }
        (At::Corner(a), At::Corner(b)) => Some([a.min(b), a.max(b)]),
        _ => None,
    }
}

/// Where `point`, on `edge` as a walk crossed it, lies on `mesh`: on that edge or a corner of
/// it, never on another edge however near; none off it. See `docs/design/cutting.md`, "A loop".
fn on_edge(mesh: &Mesh, [a, b]: [u32; 2], point: Vec3) -> Option<(At, Vec3)> {
    let from = *mesh.vertices.get(a as usize)?;
    let to = *mesh.vertices.get(b as usize)?;
    let length_squared = (to - from).length_squared();
    if length_squared <= 0.0 {
        return None;
    }
    let along = ((point - from).dot(to - from) / length_squared).clamp(0.0, 1.0);
    let foot = from.lerp(to, along);
    if foot.distance(point) > OFF_MM {
        return None;
    }
    let near = |at: &u32| mesh.vertices[*at as usize].distance(foot) < SAME_MM;
    Some(match [a, b].into_iter().find(near) {
        Some(corner) => (At::Corner(corner), mesh.vertices[corner as usize]),
        None => (At::Edge([a.min(b), a.max(b)]), foot),
    })
}

/// Where `point` lies on `mesh`, and the point there; none off its surface.
fn locate(mesh: &Mesh, bvh: &Bvh, point: Vec3) -> Option<(At, Vec3)> {
    let closest = bvh
        .closest(point)
        .filter(|closest| closest.distance <= OFF_MM)?;
    let ids = mesh.faces[closest.face];
    let at = ids.map(|id| mesh.vertices[id as usize]);
    let on = closest.point;
    if let Some(corner) = (0..3).find(|corner| at[*corner].distance(on) < SAME_MM) {
        return Some((At::Corner(ids[corner]), mesh.vertices[ids[corner] as usize]));
    }
    let edge = (0..3).find_map(|side| {
        let (from, to) = (at[side], at[(side + 1) % 3]);
        let along = ((on - from).dot(to - from) / (to - from).length_squared()).clamp(0.0, 1.0);
        let foot = from.lerp(to, along);
        (foot.distance(on) < EDGE_MM).then(|| {
            let [a, b] = [ids[side], ids[(side + 1) % 3]];
            (At::Edge([a.min(b), a.max(b)]), foot)
        })
    });
    Some(edge.unwrap_or((At::Inside(closest.face), on)))
}
