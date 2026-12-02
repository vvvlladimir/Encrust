//! The triangles a sheet crosses split along it, each piece wholly over it or under.

use crate::{FastMap, Mesh, Scalar, Vec3};

use super::Over;
use super::refine::Refined;

/// Nearer the sheet than this, mm, a vertex counts as over it: no point of the cut falls on
/// a vertex, so none of its triangles is without area.
const CLEAR_MM: Scalar = 1e-3;

/// Halvings of an edge toward the sheet: past them its ends are one `f32` apart.
const HALVINGS: usize = 20;

/// Where the sheet crosses one face: the two points, as the face under it walks them, and
/// the two faces beside them.
#[derive(Debug, Clone, Copy)]
pub(super) struct Segment {
    pub from: u32,
    pub to: u32,
    pub over: u32,
    pub under: u32,
}

/// A mesh none of whose faces crosses the sheet.
pub(super) struct Split {
    pub mesh: Mesh,
    /// The face of the model each face was cut from, and whether it is over the sheet.
    pub parent: Vec<u32>,
    pub over: Vec<bool>,
    pub segments: Vec<Segment>,
}

/// The points edges are crossed at, one an edge, so the faces at it share it.
struct Crossings<'a> {
    over: &'a Over,
    heights: Vec<Scalar>,
    made: FastMap<(u32, u32), u32>,
}

/// `refined` split along the sheet.
pub(super) fn split(refined: Refined, over: &Over) -> Split {
    let Refined { mesh, parent } = refined;
    let heights: Vec<Scalar> = (mesh.vertices.iter())
        .map(|vertex| over.height(*vertex))
        .map(|height| {
            if height.abs() < CLEAR_MM {
                CLEAR_MM
            } else {
                height
            }
        })
        .collect();
    let mut crossings = Crossings {
        over,
        heights,
        made: FastMap::default(),
    };
    let mut split = Split {
        mesh: Mesh::new(mesh.vertices, Vec::with_capacity(mesh.faces.len())),
        parent: Vec::with_capacity(parent.len()),
        over: Vec::with_capacity(parent.len()),
        segments: Vec::new(),
    };
    for (face, parent) in mesh.faces.iter().zip(parent) {
        let sides = face.map(|corner| crossings.heights[corner as usize] > 0.0);
        match (0..3)
            .find(|at| sides[*at] != sides[(at + 1) % 3] && sides[*at] != sides[(at + 2) % 3])
        {
            None => split.push(*face, parent, sides[0]),
            Some(lone) => split.cross(face, lone, (parent, sides[lone]), &mut crossings),
        }
    }
    split
}

impl Split {
    /// The way the surface faces at each of its points a cap's `faces` have, those before
    /// `first_made`: the mean of the faces at it, by area.
    pub fn normals_at(&self, faces: &[[u32; 3]], first_made: u32) -> FastMap<u32, Vec3> {
        let mut normals: FastMap<u32, Vec3> = FastMap::default();
        for at in faces.iter().flatten().filter(|at| **at < first_made) {
            normals.insert(*at, Vec3::ZERO);
        }
        for ids in &self.mesh.faces {
            if !ids.iter().any(|at| normals.contains_key(at)) {
                continue;
            }
            let [a, b, c] = ids.map(|at| self.mesh.vertices[at as usize]);
            let normal = (b - a).cross(c - a);
            for at in ids {
                if let Some(sum) = normals.get_mut(at) {
                    *sum += normal;
                }
            }
        }
        for normal in normals.values_mut() {
            *normal = normal.normalize_or_zero();
        }
        normals
    }

    fn push(&mut self, face: [u32; 3], parent: u32, over: bool) {
        self.mesh.faces.push(face);
        self.parent.push(parent);
        self.over.push(over);
    }

    /// Splits `face` between its corner `lone`, on the side `over` says, and the other two.
    fn cross(
        &mut self,
        face: &[u32; 3],
        lone: usize,
        (parent, over): (u32, bool),
        crossings: &mut Crossings<'_>,
    ) {
        let [a, b, c] = [0, 1, 2].map(|step| face[(lone + step) % 3]);
        let near = crossings.at(&mut self.mesh.vertices, a, b);
        let far = crossings.at(&mut self.mesh.vertices, a, c);
        let first = self.mesh.faces.len() as u32;
        self.push([a, near, far], parent, over);
        self.push([near, b, c], parent, !over);
        self.push([near, c, far], parent, !over);
        // The corner's face walks the cut from `near` to `far`, the other side's back.
        self.segments.push(if over {
            Segment {
                from: far,
                to: near,
                over: first,
                under: first + 2,
            }
        } else {
            Segment {
                from: near,
                to: far,
                over: first + 2,
                under: first,
            }
        });
    }
}

impl Crossings<'_> {
    /// The point the sheet crosses the edge from `a` to `b` at, found from its lower vertex.
    fn at(&mut self, vertices: &mut Vec<Vec3>, a: u32, b: u32) -> u32 {
        let key = (a.min(b), a.max(b));
        if let Some(point) = self.made.get(&key) {
            return *point;
        }
        let ends = [key.0, key.1].map(|at| vertices[at as usize]);
        let heights = [key.0, key.1].map(|at| self.heights[at as usize]);
        let at = ends[0].lerp(ends[1], self.share(ends, heights));
        let point = vertices.len() as u32;
        vertices.push(at);
        self.made.insert(key, point);
        point
    }

    /// How far along an edge the sheet crosses it, clear of both ends.
    fn share(&self, ends: [Vec3; 2], heights: [Scalar; 2]) -> Scalar {
        let (mut low, mut high) = (0.0, 1.0);
        for _ in 0..HALVINGS {
            let middle: Scalar = Scalar::midpoint(low, high);
            let over = self.over.height(ends[0].lerp(ends[1], middle)) > 0.0;
            if over == (heights[0] > 0.0) {
                low = middle;
            } else {
                high = middle;
            }
        }
        let clear = (CLEAR_MM / ends[0].distance(ends[1]).max(Scalar::EPSILON)).min(0.25);
        Scalar::midpoint(low, high).clamp(clear, 1.0 - clear)
    }
}
