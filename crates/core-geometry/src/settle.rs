use crate::mend::wrong;
use crate::{
    DEFAULT_SEAM_TOLERANCE, Mesh, Orientation, Stitched, diagnose, orient_outward,
    remove_duplicate_faces, stitch_seams,
};

/// What [`settle`] changed on a welded mesh.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settled {
    /// Faces laid over others that went, by their index before any did.
    pub doubled: Vec<u32>,
    pub stitched: Stitched,
    pub orientation: Orientation,
    /// The faces turned, by index: only for a `mapped` mesh, whose map turns with them.
    pub turned: Vec<u32>,
}

/// Every change import makes unasked to a welded mesh: doubled faces dropped, seams stitched,
/// winding fixed. A `mapped` mesh keeps its seams, since a split face has no place in its map.
pub fn settle(mesh: &mut Mesh, mapped: bool) -> Settled {
    let doubled = remove_duplicate_faces(mesh);
    let before = mapped.then(|| mesh.faces.clone());
    let mut orientation = orient_outward(mesh);
    let mut stitched = Stitched::default();
    if !mapped {
        // After the winding: a seam is known by its two sides walking it opposite ways.
        stitched = stitch_unless_worse(mesh);
    }
    if stitched.edges_split > 0 {
        orientation = orientation.then(orient_outward(mesh));
    }
    let turned = before.map_or_else(Vec::new, |before| changed(&before, &mesh.faces));
    Settled {
        doubled,
        stitched,
        orientation,
        turned,
    }
}

fn stitch_unless_worse(mesh: &mut Mesh) -> Stitched {
    let found = mesh.faces.clone();
    let stitched = stitch_seams(mesh, DEFAULT_SEAM_TOLERANCE);
    if stitched.edges_split == 0 {
        return stitched;
    }
    let after = wrong(&diagnose(mesh));
    let faces = std::mem::replace(&mut mesh.faces, found);
    if after > wrong(&diagnose(mesh)) {
        return Stitched::default();
    }
    mesh.faces = faces;
    stitched
}

fn changed(before: &[[u32; 3]], after: &[[u32; 3]]) -> Vec<u32> {
    before
        .iter()
        .zip(after)
        .enumerate()
        .filter(|(_, (was, is))| was != is)
        .map(|(face, _)| face as u32)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fixtures::cube_with_a_finer_top;
    use crate::signed_volume;

    #[test]
    fn a_seam_is_closed_without_moving_or_adding_a_vertex() {
        let mut mesh = cube_with_a_finer_top(3, 0.0);
        let vertices = mesh.vertices.clone();

        let settled = settle(&mut mesh, false);

        assert_eq!(settled.stitched.edges_split, 4, "one rim edge on each side");
        assert_eq!(mesh.vertices, vertices);
        assert!(diagnose(&mesh).is_sound(), "got {:?}", diagnose(&mesh));
        let volume = signed_volume(&mesh);
        assert!((volume - 1.0).abs() < 1e-6, "expected 1 mm^3, got {volume}");
    }

    #[test]
    fn a_seamed_body_inside_out_is_turned_once_its_seams_are_closed() {
        let mut mesh = cube_with_a_finer_top(2, 0.0);
        mesh.faces.iter_mut().for_each(|face| face.swap(1, 2));

        let settled = settle(&mut mesh, false);

        assert_eq!(settled.orientation.inverted_shells, 1);
        let volume = signed_volume(&mesh);
        assert!((volume - 1.0).abs() < 1e-6, "expected 1 mm^3, got {volume}");
    }

    #[test]
    fn a_face_wound_wrong_beside_a_seam_does_not_keep_it_open() {
        let mut mesh = cube_with_a_finer_top(2, 0.0);
        let last = mesh.faces.len() - 1;
        mesh.faces[last].swap(1, 2);

        settle(&mut mesh, false);

        assert!(diagnose(&mesh).is_sound(), "got {:?}", diagnose(&mesh));
    }

    #[test]
    fn a_hole_is_left_open() {
        let mut mesh = cube_with_a_finer_top(2, 0.0);
        mesh.faces.pop();

        settle(&mut mesh, false);

        assert_eq!(diagnose(&mesh).holes, 1, "a hole is closed only when asked");
    }

    #[test]
    fn a_mapped_mesh_keeps_its_seams_and_says_which_faces_turned() {
        let mut mesh = cube_with_a_finer_top(2, 0.0);
        let faces = mesh.faces.len();
        let last = faces - 1;
        mesh.faces[last].swap(1, 2);

        let settled = settle(&mut mesh, true);

        assert_eq!(settled.stitched, Stitched::default());
        assert_eq!(mesh.faces.len(), faces);
        assert_eq!(settled.turned, [last as u32]);
    }
}
