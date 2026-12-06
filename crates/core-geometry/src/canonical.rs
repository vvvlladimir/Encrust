use rayon::slice::ParallelSliceMut;

use crate::{Mesh, point_key};

/// `mesh` renumbered so its order follows from its triangles alone, winding kept: what breaks
/// ties by index then reads the same surface alike however a boolean shuffled it. Beside it,
/// the face of `mesh` each of its faces was.
pub fn in_canonical_order(mesh: &Mesh) -> (Mesh, Vec<u32>) {
    let mut by_key: Vec<([u32; 3], u32)> = (mesh.vertices.iter().enumerate())
        .map(|(at, vertex)| (point_key(*vertex), at as u32))
        .collect();
    by_key.par_sort_unstable_by_key(|(key, _)| *key);
    let mut renumbered = vec![0u32; mesh.vertices.len()];
    for (new, (_, old)) in by_key.iter().enumerate() {
        renumbered[*old as usize] = new as u32;
    }
    let vertices = (by_key.iter())
        .map(|(_, old)| mesh.vertices[*old as usize])
        .collect();
    let mut faces: Vec<([u32; 3], u32)> = (mesh.faces.iter().enumerate())
        .map(|(at, face)| {
            let face = lowest_first(face.map(|corner| renumbered[corner as usize]));
            (face, at as u32)
        })
        .collect();
    faces.par_sort_unstable();
    let was = faces.iter().map(|(_, at)| *at).collect();
    let faces = faces.into_iter().map(|(face, _)| face).collect();
    (Mesh::new(vertices, faces), was)
}

/// `face` turned to start at its lowest corner, so its winding stays.
fn lowest_first(face: [u32; 3]) -> [u32; 3] {
    let [a, b, c] = face;
    if a <= b && a <= c {
        [a, b, c]
    } else if b <= c {
        [b, c, a]
    } else {
        [c, a, b]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Vec3, ball, signed_volume};

    /// `mesh` with its vertices and faces in reverse and every face's corners turned once.
    fn shuffled(mesh: &Mesh) -> Mesh {
        let last = mesh.vertices.len() as u32 - 1;
        let vertices = mesh.vertices.iter().rev().copied().collect();
        let faces = (mesh.faces.iter().rev())
            .map(|face| {
                let [a, b, c] = face.map(|corner| last - corner);
                [b, c, a]
            })
            .collect();
        Mesh::new(vertices, faces)
    }

    #[test]
    fn a_shuffled_mesh_comes_out_the_same() {
        let mesh = ball(Vec3::ZERO, 5.0, 12, 16);
        assert_eq!(
            in_canonical_order(&shuffled(&mesh)).0,
            in_canonical_order(&mesh).0,
            "the same triangles in another order"
        );
    }

    #[test]
    fn the_surface_and_its_winding_stay() {
        let mesh = ball(Vec3::ZERO, 5.0, 12, 16);
        let (ordered, was) = in_canonical_order(&mesh);
        let (before, after) = (signed_volume(&mesh), signed_volume(&ordered));
        assert!(
            (before - after).abs() < 1e-3 * before.abs(),
            "the volume of the ball, {before} mm³, stays outward, got {after} mm³"
        );
        assert_eq!(ordered.faces.len(), mesh.faces.len());
        let mut was = was;
        was.sort_unstable();
        assert!(
            was.iter().enumerate().all(|(at, face)| *face == at as u32),
            "each face of the ball is one of the faces renumbered"
        );
    }
}
