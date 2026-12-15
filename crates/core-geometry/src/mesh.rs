use crate::{Aabb, BoundingVolume, Scalar, Triangle, Vec3};

/// An indexed triangle mesh in model space, millimetres.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub faces: Vec<[u32; 3]>,
}

impl Mesh {
    pub fn new(vertices: Vec<Vec3>, faces: Vec<[u32; 3]>) -> Self {
        Self { vertices, faces }
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Resolves a face index into its three vertices.
    pub fn triangle(&self, face: usize) -> Option<Triangle> {
        let [i, j, k] = *self.faces.get(face)?;
        Some(Triangle::new(
            *self.vertices.get(i as usize)?,
            *self.vertices.get(j as usize)?,
            *self.vertices.get(k as usize)?,
        ))
    }

    /// The edge face `from` shares with face `to`, in the order `from` winds it; `None` where
    /// they share no two corners or either is out of range.
    pub fn shared_edge(&self, from: usize, to: usize) -> Option<[u32; 2]> {
        let (a, b) = (self.faces.get(from)?, self.faces.get(to)?);
        (0..3)
            .map(|at| [a[at], a[(at + 1) % 3]])
            .find(|edge| edge.iter().all(|corner| b.contains(corner)))
    }

    pub fn triangles(&self) -> impl Iterator<Item = Triangle> + '_ {
        (0..self.faces.len()).filter_map(|i| self.triangle(i))
    }

    /// Total area of every face, in square millimetres.
    ///
    /// What a field over the mesh costs follows this rather than the model's longest side:
    /// a spire and a block of the same height are not the same surface.
    pub fn surface_area(&self) -> Scalar {
        self.triangles().map(|triangle| triangle.area()).sum()
    }

    /// Axis-aligned bounds of all vertices, or `None` for a mesh without vertices.
    pub fn aabb(&self) -> Option<Aabb> {
        aabb_of(&self.vertices)
    }

    /// Axis-aligned bounds of face `face`.
    pub fn face_aabb(&self, face: usize) -> Aabb {
        triangle_aabb(&self.faces[face].map(|corner| self.vertices[corner as usize]))
    }

    /// Adds `other`'s vertices and faces after this mesh's own, renumbered to point at them.
    pub fn append(&mut self, other: &Mesh) {
        let offset = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.faces.extend(
            other
                .faces
                .iter()
                .map(|[a, b, c]| [a + offset, b + offset, c + offset]),
        );
    }
}

/// Axis-aligned bounds of the triangle with corners `at`.
pub fn triangle_aabb(at: &[Vec3; 3]) -> Aabb {
    Aabb::new(at[0].min(at[1]).min(at[2]), at[0].max(at[1]).max(at[2]))
}

/// Axis-aligned bounds of `points`, or `None` for none.
pub fn aabb_of(points: &[Vec3]) -> Option<Aabb> {
    let first = *points.first()?;
    let (low, high) = (points.iter()).fold((first, first), |(low, high), at| {
        (low.min(*at), high.max(*at))
    });
    Some(Aabb::new(low, high))
}

/// The box around both of `a` and `b`, either of which may be empty.
pub fn aabb_union(a: Option<Aabb>, b: Option<Aabb>) -> Option<Aabb> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a.merged(&b)),
        (a, b) => a.or(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_union_bounds_both_boxes_or_whichever_there_is() {
        let low = Aabb::new(Vec3::ZERO, Vec3::ONE);
        let high = Aabb::new(Vec3::splat(2.0), Vec3::splat(3.0));
        assert_eq!(
            aabb_union(Some(low), Some(high)),
            Some(Aabb::new(Vec3::ZERO, Vec3::splat(3.0)))
        );
        assert_eq!(aabb_union(None, Some(high)), Some(high));
        assert_eq!(aabb_union(Some(low), None), Some(low));
        assert_eq!(aabb_union(None, None), None);
    }

    #[test]
    fn an_appended_mesh_keeps_its_own_triangles() {
        let mut merged = slanted_quad();
        let other = Mesh::new(vec![Vec3::X, Vec3::Y, Vec3::Z], vec![[0, 1, 2]]);
        merged.append(&other);
        assert_eq!(merged.vertices.len(), 7);
        assert_eq!(merged.faces.len(), 3);
        assert_eq!(
            merged.triangle(2),
            other.triangle(0),
            "renumbered past the first four"
        );
    }

    fn slanted_quad() -> Mesh {
        Mesh::new(
            vec![
                Vec3::new(0.0, 0.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(1.0, 1.0, 2.0),
                Vec3::new(0.0, 1.0, 2.0),
            ],
            vec![[0, 1, 2], [0, 2, 3]],
        )
    }

    #[test]
    fn aabb_covers_every_vertex() {
        let aabb = slanted_quad().aabb().expect("mesh has vertices");
        assert_eq!(aabb.mins, Vec3::ZERO);
        assert_eq!(aabb.maxs, Vec3::new(1.0, 1.0, 2.0));
    }

    #[test]
    fn empty_mesh_has_no_aabb() {
        assert!(Mesh::default().aabb().is_none());
    }

    #[test]
    fn triangles_match_face_count() {
        let mesh = slanted_quad();
        let total: Scalar = mesh.triangles().map(|t| t.area()).sum();
        assert_eq!(mesh.triangles().count(), 2);
        assert!(total > 0.0);
    }

    #[test]
    fn a_shared_edge_is_wound_as_its_first_face_winds_it() {
        let quad = slanted_quad();
        assert_eq!(quad.shared_edge(0, 1), Some([2, 0]));
        assert_eq!(quad.shared_edge(1, 0), Some([0, 2]));
        assert_eq!(quad.shared_edge(0, 9), None);
    }

    #[test]
    fn out_of_range_face_is_none() {
        assert!(slanted_quad().triangle(9).is_none());
    }
}
