//! The surface as the painting reads it, in f64: each face's area and centre, and each edge two
//! faces share with the angle the surface turns through across it.

use core_geometry::Mesh;
use core_geometry::glam::DVec3;
use rayon::prelude::*;

/// Below this the surface counts as turning in across an edge: a hair of numeric noise is flat.
const INWARD_BELOW_RAD: f64 = -1e-6;
/// What a fold out costs against a fold in of the same angle (docs/design/segmentation.md).
const OUTWARD_SHARE: f64 = 0.05;

/// An edge exactly two faces share, walked `from -> to` by `faces[0]` and back by `faces[1]`.
pub(crate) struct Edge {
    pub faces: [u32; 2],
    pub length: f64,
    pub midpoint: DVec3,
    /// Signed turn from `faces[0]`'s normal to `faces[1]`'s, radians; below nought folds in.
    pub angle: f64,
}

impl Edge {
    /// `1 - cos` of the turn, whole where the surface folds in, a twentieth where it folds out.
    pub fn fold(&self) -> f64 {
        let share = if self.angle < INWARD_BELOW_RAD {
            1.0
        } else {
            OUTWARD_SHARE
        };
        share * (1.0 - self.angle.cos())
    }

    /// The step from one face's centre to the other's through the edge's midpoint.
    pub fn walk(&self, surface: &Surface) -> f64 {
        let [a, b] = self.faces.map(|face| surface.centre[face as usize]);
        a.distance(self.midpoint) + self.midpoint.distance(b)
    }
}

/// A face across an edge from another, and the edge.
#[derive(Clone, Copy)]
pub(crate) struct Link {
    pub face: u32,
    pub edge: u32,
}

/// A welded mesh's faces and the edges between them.
pub(crate) struct Surface {
    pub area: Vec<f64>,
    pub centre: Vec<DVec3>,
    pub edges: Vec<Edge>,
    /// The links of face `f` are `links[first[f]..first[f + 1]]`, in edge order.
    first: Vec<u32>,
    links: Vec<Link>,
    /// Length of each face's edges no other face shares, or more than one does, mm.
    pub open: Vec<f64>,
    pub diagonal: f64,
    pub total_area: f64,
    pub vertices: Vec<DVec3>,
    pub faces: Vec<[u32; 3]>,
}

/// One face's side of an edge: the edge's corners lower first, the face, the corner it leaves.
type Side = (u64, u32, u32);

impl Surface {
    pub fn of(mesh: &Mesh) -> Self {
        let vertices: Vec<DVec3> = mesh.vertices.iter().map(|v| v.as_dvec3()).collect();
        let (area, (centre, normal)): (Vec<f64>, (Vec<DVec3>, Vec<DVec3>)) =
            (mesh.faces.par_iter())
                .map(|face| {
                    let [a, b, c] = face.map(|corner| vertices[corner as usize]);
                    let cross = (b - a).cross(c - a);
                    (
                        cross.length() / 2.0,
                        ((a + b + c) * (1.0 / 3.0), cross.normalize_or_zero()),
                    )
                })
                .unzip();
        let mut surface = Self {
            total_area: area.iter().sum(),
            diagonal: diagonal(&vertices, &mesh.faces),
            open: vec![0.0; mesh.faces.len()],
            area,
            centre,
            edges: Vec::new(),
            first: Vec::new(),
            links: Vec::new(),
            faces: mesh.faces.clone(),
            vertices,
        };
        surface.join(&normal);
        surface
    }

    pub fn len(&self) -> usize {
        self.area.len()
    }

    /// The faces across the edges of `face`, kept beside each other so a walk reads no edge.
    pub fn links_of(&self, face: usize) -> &[Link] {
        &self.links[self.first[face] as usize..self.first[face + 1] as usize]
    }

    /// Pairs the faces over their shared edges, in the order of the edges' corners.
    fn join(&mut self, normal: &[DVec3]) {
        let mut sides: Vec<Side> = (self.faces.par_iter().enumerate())
            .flat_map_iter(|(face, corners)| {
                (0..3).map(move |at| {
                    let (a, b) = (corners[at], corners[(at + 1) % 3]);
                    (
                        (u64::from(a.min(b)) << 32) | u64::from(a.max(b)),
                        face as u32,
                        a,
                    )
                })
            })
            .collect();
        sides.par_sort_unstable();
        for same in sides.chunk_by(|x, y| x.0 == y.0) {
            self.pair(same, normal);
        }
        self.index_edges();
    }

    #[expect(
        clippy::many_single_char_names,
        reason = "an edge's ends p, q and faces f, g"
    )]
    fn pair(&mut self, same: &[Side], normal: &[DVec3]) {
        let key = same[0].0;
        let (low, high) = ((key >> 32) as usize, (key & 0xffff_ffff) as usize);
        let (p, q) = (self.vertices[low], self.vertices[high]);
        let length = p.distance(q);
        let [(_, f, from), (_, g, other)] = same[..] else {
            for (_, face, _) in same {
                self.open[*face as usize] += length;
            }
            return;
        };
        if from == other {
            self.open[f as usize] += length;
            self.open[g as usize] += length;
            return;
        }
        let along = if from as usize == low { q - p } else { p - q };
        let (n, m) = (normal[f as usize], normal[g as usize]);
        let sine = n.cross(m).dot(along) / length.max(f64::MIN_POSITIVE);
        self.edges.push(Edge {
            faces: [f, g],
            length,
            midpoint: (p + q) / 2.0,
            angle: sine.atan2(n.dot(m).clamp(-1.0, 1.0)),
        });
    }

    fn index_edges(&mut self) {
        let mut first = vec![0u32; self.len() + 1];
        for edge in &self.edges {
            for face in edge.faces {
                first[face as usize + 1] += 1;
            }
        }
        for face in 0..self.len() {
            first[face + 1] += first[face];
        }
        let mut next = first.clone();
        let mut links = vec![Link { face: 0, edge: 0 }; first[self.len()] as usize];
        for (id, edge) in self.edges.iter().enumerate() {
            let [a, b] = edge.faces;
            for (face, other) in [(a, b), (b, a)] {
                links[next[face as usize] as usize] = Link {
                    face: other,
                    edge: id as u32,
                };
                next[face as usize] += 1;
            }
        }
        (self.first, self.links) = (first, links);
    }
}

/// The diagonal of the box round the corners the faces use, mm.
fn diagonal(vertices: &[DVec3], faces: &[[u32; 3]]) -> f64 {
    let (low, high) = (faces.iter().flatten()).fold(
        (DVec3::splat(f64::MAX), DVec3::splat(f64::MIN)),
        |(low, high), corner| {
            let at = vertices[*corner as usize];
            (low.min(at), high.max(at))
        },
    );
    if faces.is_empty() {
        0.0
    } else {
        low.distance(high)
    }
}
