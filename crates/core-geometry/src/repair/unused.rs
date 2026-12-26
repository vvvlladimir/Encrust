use crate::Mesh;

/// Drops every vertex no face uses, the rest renumbered in their order; a mesh with a corner past
/// its last vertex stays as it is.
pub(crate) fn drop_unused_vertices(mesh: &mut Mesh) {
    let mut used = vec![false; mesh.vertices.len()];
    for &corner in mesh.faces.iter().flatten() {
        match used.get_mut(corner as usize) {
            Some(flag) => *flag = true,
            None => return,
        }
    }
    let mut renumbered = vec![0; used.len()];
    let mut kept = 0;
    for (from, _) in used.iter().enumerate().filter(|(_, used)| **used) {
        mesh.vertices[kept] = mesh.vertices[from];
        renumbered[from] = kept as u32;
        kept += 1;
    }
    mesh.vertices.truncate(kept);
    for corner in mesh.faces.iter_mut().flatten() {
        *corner = renumbered[*corner as usize];
    }
}
