//! A cap kept inside the model it closes: between its points, which stand on the sheet, its
//! flat triangles can pass through the surface beside the rim, and both sides would hold that.

use rayon::prelude::*;

use crate::intersect::depth_through;
use crate::{Aabb, Bvh, FastMap, Mesh, Region, Scalar, Transform, Triangle, Vec3, point_triangle};

use super::Over;
use super::even::{Inner, inner};
use super::membrane::tucked;
use super::split::Split;

/// A cap passing this far through the surface, mm, is rounding of the points they share.
const ROUNDING_MM: Scalar = 1e-3;

/// How far inside the surface a point put back under it stands, mm.
const INSIDE_MM: Scalar = 2e-3;

/// A surface leaning less than this to the loop's plane, as a cosine, is a wall no point over
/// the plane gets under by its height.
const STEEP: Scalar = 0.1;

/// The shortest edge worth halving, mm.
const FINEST_MM: Scalar = 0.01;

/// Rounds of putting back at most: each halves a triangle passing through, so its share of
/// what passes is left a thousandth.
const ROUNDS: usize = 24;

/// The triangles of a cap, its points those of a split mesh followed by `made`.
struct Cleared<'a> {
    split: &'a Split,
    over: &'a Over,
    made: Vec<Vec3>,
    faces: Vec<[u32; 3]>,
    /// For a cap faired off the sheet, the way the surface faces at each rim point: its points
    /// are put back square to the surface, and kept under it beside the rim.
    rim_normals: Option<&'a FastMap<u32, Vec3>>,
}

/// `made` and `faces`, over the points of `split`, halved where they pass through the model's
/// surface, their inner points put back inside it, until none does or, `fixed`, only read.
/// Answers the round that passed through it least, and how far, mm.
pub(super) fn cleared(
    (split, over): (&Split, &Over),
    (made, faces): (Vec<Vec3>, Vec<[u32; 3]>),
    (fixed, rim_normals): (bool, Option<&FastMap<u32, Vec3>>),
) -> (Vec<Vec3>, Vec<[u32; 3]>, Scalar) {
    let mut cap = Cleared {
        split,
        over,
        made,
        faces,
        rim_normals,
    };
    let Some((near, bvh)) = cap.surface() else {
        return (cap.made, cap.faces, 0.0);
    };
    let mut asked: Vec<usize> = (0..cap.faces.len()).collect();
    let mut best: Option<(Vec<Vec3>, Vec<[u32; 3]>, Scalar)> = None;
    for _ in 0..if fixed { 1 } else { ROUNDS } {
        let through = cap.through(&near, &bvh, &asked);
        let depth_mm = (through.iter().map(|found| found.depth_mm)).fold(0.0, Scalar::max);
        if best.as_ref().is_none_or(|(.., least)| depth_mm < *least) {
            best = Some((cap.made.clone(), cap.faces.clone(), depth_mm));
        }
        if through.is_empty() {
            break;
        }
        asked = cap.put_back(&near, &through);
    }
    best.unwrap_or((cap.made, cap.faces, 0.0))
}

/// A triangle of the cap that passes through the surface, the faces of it, and how far.
struct Through {
    face: usize,
    passed: Vec<u32>,
    depth_mm: Scalar,
}

impl Cleared<'_> {
    fn point(&self, at: u32) -> Vec3 {
        let own = &self.split.mesh.vertices;
        (own.get(at as usize).copied()).unwrap_or_else(|| self.made[at as usize - own.len()])
    }

    fn corners(&self, face: usize) -> [Vec3; 3] {
        self.faces[face].map(|at| self.point(at))
    }

    /// What of the model's surface lies in the cap's box, and its hierarchy.
    fn surface(&self) -> Option<(Mesh, Bvh)> {
        let corners = (0..self.faces.len()).flat_map(|face| self.corners(face));
        let bounds = (corners.map(|at| Aabb::new(at, at)))
            .reduce(|a, b| Aabb::new(a.mins.min(b.mins), a.maxs.max(b.maxs)))?;
        let model = &self.split.mesh;
        let in_box = |face: &usize| {
            let at = model.faces[*face].map(|corner| model.vertices[corner as usize]);
            let (low, high) = (at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]));
            low.cmple(bounds.maxs).all() && high.cmpge(bounds.mins).all()
        };
        let near: Region = (0..model.faces.len()).filter(in_box).collect();
        let near = near.submesh(model, Transform::default(), 0.0)?;
        let bvh = Bvh::build(&near);
        Some((near, bvh))
    }

    /// The faces of `asked` that pass through `near`, each with the faces of it they pass.
    fn through(&self, near: &Mesh, bvh: &Bvh, asked: &[usize]) -> Vec<Through> {
        (asked.par_iter())
            .map_init(Vec::new, |found, &face| {
                let at = self.corners(face);
                let bounds = Aabb::new(at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]));
                bvh.faces_meeting(&bounds, found);
                let mut through = Through {
                    face,
                    passed: Vec::new(),
                    depth_mm: 0.0,
                };
                for &other in found.iter() {
                    let others = near.faces[other as usize].map(|at| near.vertices[at as usize]);
                    let depth_mm = depth_through(at, others);
                    if depth_mm > ROUNDING_MM {
                        through.passed.push(other);
                        through.depth_mm = through.depth_mm.max(depth_mm);
                    }
                }
                through
            })
            .filter(|through| !through.passed.is_empty())
            .collect()
    }

    /// Cuts each face of `through` finer and puts its inner points back under what it passes
    /// through. Answers the faces to ask again.
    fn put_back(&mut self, near: &Mesh, through: &[Through]) -> Vec<usize> {
        let count = self.split.mesh.vertices.len() as u32;
        let mut under: FastMap<u32, Vec<u32>> = FastMap::default();
        for found in through {
            for corner in self.faces[found.face].into_iter().filter(|at| *at >= count) {
                under.entry(corner).or_default().extend(&found.passed);
            }
        }
        let mut again = vec![false; self.faces.len()];
        for (point, passed) in self.finer(through, &mut again) {
            under.entry(point).or_default().extend(passed);
        }
        self.sink(near, &under);
        if let Some(normals) = self.rim_normals {
            let vertices = &self.split.mesh.vertices;
            let rim = |at: u32| vertices[at as usize];
            let normal_at = |at: u32| normals.get(&at).copied().unwrap_or_default();
            tucked(&self.faces, (count, &mut self.made), (rim, normal_at));
        }
        again.resize(self.faces.len(), true);
        for found in through {
            again[found.face] = true;
        }
        (0..self.faces.len())
            .filter(|face| {
                again[*face] || self.faces[*face].iter().any(|at| under.contains_key(at))
            })
            .collect()
    }

    /// Halves each face of `through` at its longest inner edge, or in three where all its sides
    /// are the rim's, none twice; `taken` says which changed. Answers each point made and the
    /// faces it is to lie under.
    fn finer(&mut self, through: &[Through], taken: &mut [bool]) -> Vec<(u32, Vec<u32>)> {
        let edges: Vec<Inner> = inner(&self.faces);
        let mut beside: FastMap<usize, Vec<usize>> = FastMap::default();
        for (at, edge) in edges.iter().enumerate() {
            for face in edge.faces {
                beside.entry(face).or_default().push(at);
            }
        }
        let mut points = Vec::new();
        for found in through {
            if taken[found.face] {
                continue;
            }
            let length = |at: &usize| {
                let (a, b) = edges[*at].edge;
                self.point(a).distance(self.point(b))
            };
            let longest = (beside.get(&found.face).into_iter().flatten().copied())
                .filter(|at| edges[*at].faces.iter().all(|face| !taken[*face]))
                .filter(|at| length(at) > FINEST_MM)
                .max_by(|a, b| length(a).total_cmp(&length(b)));
            let point = match longest {
                Some(at) => {
                    edges[at].faces.iter().for_each(|face| taken[*face] = true);
                    self.halve(&edges[at])
                }
                None if !beside.contains_key(&found.face) => {
                    taken[found.face] = true;
                    self.in_three(found.face)
                }
                // Its neighbour was halved this round, or it is as fine as it gets.
                None => continue,
            };
            points.push((point, found.passed.clone()));
        }
        points
    }

    /// Puts a point in the middle of `between` and answers its number: on the sheet, or for a
    /// faired cap off it by as much as they stand on the whole.
    fn make(&mut self, between: &[u32]) -> u32 {
        let points: Vec<Vec3> = between.iter().map(|at| self.point(*at)).collect();
        let count = points.len().max(1) as Scalar;
        let middle = points.iter().sum::<Vec3>() / count;
        let lift_mm = if self.rim_normals.is_some() {
            points
                .iter()
                .map(|at| self.over.height(*at))
                .sum::<Scalar>()
                / count
        } else {
            0.0
        };
        let along = self.over.looped.frame.along;
        self.made.push(self.over.onto(middle) + along * lift_mm);
        (self.split.mesh.vertices.len() + self.made.len() - 1) as u32
    }

    fn halve(&mut self, edge: &Inner) -> u32 {
        let (a, b) = edge.edge;
        let made = self.make(&[a, b]);
        for face in edge.faces {
            let before = self.faces[face];
            self.faces[face] = before.map(|at| if at == b { made } else { at });
            self.faces
                .push(before.map(|at| if at == a { made } else { at }));
        }
        made
    }

    fn in_three(&mut self, face: usize) -> u32 {
        let [a, b, c] = self.faces[face];
        let made = self.make(&[a, b, c]);
        self.faces[face] = [a, b, made];
        self.faces.extend([[b, c, made], [c, a, made]]);
        made
    }

    /// Moves each point of `under` inside the faces it is to lie under, where it is near them.
    fn sink(&mut self, near: &Mesh, under: &FastMap<u32, Vec<u32>>) {
        let count = self.split.mesh.vertices.len();
        let along = self.over.looped.frame.along;
        for (point, faces) in under {
            let at = &mut self.made[*point as usize - count];
            for &face in faces {
                let [a, b, c] = near.faces[face as usize].map(|at| near.vertices[at as usize]);
                let normal = (b - a).cross(c - a).normalize_or_zero();
                let height = (*at - a).dot(normal);
                let off = point_triangle(*at, &Triangle { a, b, c }) - *at;
                // Over the face itself, not past its side.
                let beside = (off + normal * height).length();
                if height > -INSIDE_MM && beside <= height.abs() + INSIDE_MM {
                    let lean = normal.dot(along);
                    if self.rim_normals.is_some() {
                        *at -= normal * (height + INSIDE_MM);
                    } else if lean.abs() > STEEP {
                        *at -= along * ((height + INSIDE_MM) / lean);
                    }
                }
            }
        }
    }
}
