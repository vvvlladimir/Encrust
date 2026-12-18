//! A mesh as a project wrote it before its meshes were packed: every vertex then every face,
//! as little-endian numbers.

use core_geometry::{Mesh, Vec3};

use super::{f32_of, u32_at};

pub(super) const MAGIC: [u8; 4] = *b"ENCM";
const HEADER: usize = 12;

/// `mesh` raw: what is written where it is too large to pack.
pub(super) fn write(mesh: &Mesh) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(HEADER + (mesh.vertices.len() + mesh.faces.len()) * 12);
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&(mesh.vertices.len() as u32).to_le_bytes());
    bytes.extend_from_slice(&(mesh.faces.len() as u32).to_le_bytes());
    let coordinates = (mesh.vertices.iter()).flat_map(|vertex| [vertex.x, vertex.y, vertex.z]);
    bytes.extend(coordinates.flat_map(f32::to_le_bytes));
    bytes.extend(
        mesh.faces
            .iter()
            .flatten()
            .flat_map(|index| index.to_le_bytes()),
    );
    bytes
}

/// The mesh in `bytes`, or `None` where its counts do not match its length.
pub(super) fn read(bytes: &[u8]) -> Option<Mesh> {
    let vertices = u32_at(bytes, 4)? as usize;
    let faces = u32_at(bytes, 8)? as usize;
    let body = bytes.get(HEADER..)?;
    if body.len() != vertices.checked_add(faces)?.checked_mul(12)? {
        return None;
    }
    let (vertex_bytes, face_bytes) = body.split_at(vertices * 12);
    let (xyz, _) = vertex_bytes.as_chunks::<12>();
    let (abc, _) = face_bytes.as_chunks::<12>();
    Some(Mesh::new(
        xyz.iter()
            .map(|xyz| Vec3::from(triple(xyz).map(f32_of)))
            .collect(),
        abc.iter()
            .map(|abc| triple(abc).map(u32::from_le_bytes))
            .collect(),
    ))
}

/// Twelve bytes as three little-endian four-byte numbers.
fn triple(twelve: &[u8; 12]) -> [[u8; 4]; 3] {
    let (fours, _) = twelve.as_chunks::<4>();
    [fours[0], fours[1], fours[2]]
}
