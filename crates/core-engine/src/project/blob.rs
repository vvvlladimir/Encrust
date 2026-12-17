//! A mesh as bytes inside a project file, packed by meshoptimizer's codec (ADR 0505); a file
//! written before it holds them raw. Faces keep their order and their corners exactly.

use core_geometry::{Mesh, Vec3};
use meshoptimizer_rs::Workspace;
use meshoptimizer_rs::codec::{
    IndexEncoding, VertexEncoding, decode_index_sequence, decode_vertex_buffer,
    encode_index_sequence, encode_vertex_buffer,
};

use crate::project::ProjectError;

mod raw;

const PACKED: [u8; 4] = *b"ENCP";
/// Magic, vertex count, face count, length of the packed vertices.
const HEADER: usize = 16;
const VERTEX_BYTES: usize = 12;
const INDEX_BYTES: usize = 4;
/// What a reader's workspace may hold, the codec's default; a mesh whose vertices or indices
/// pass half of it is written raw.
const MOST_UNPACKED_BYTES: usize = 1 << 30;

pub fn write(mesh: &Mesh) -> Vec<u8> {
    packed(mesh).unwrap_or_else(|| raw::write(mesh))
}

/// `mesh` packed, or `None` where it is too large for a reader to unpack.
fn packed(mesh: &Mesh) -> Option<Vec<u8>> {
    let count = mesh.vertices.len();
    let indices: Vec<u32> = mesh.faces.iter().flatten().copied().collect();
    let largest = (count * VERTEX_BYTES).max(indices.len() * INDEX_BYTES);
    if largest > MOST_UNPACKED_BYTES / 2 {
        return None;
    }
    let vertices: Vec<u8> = (mesh.vertices.iter())
        .flat_map(|vertex| [vertex.x, vertex.y, vertex.z])
        .flat_map(f32::to_le_bytes)
        .collect();
    let mut workspace = Workspace::default();
    let vertices = encode_vertex_buffer(
        &vertices,
        count,
        VERTEX_BYTES,
        VertexEncoding::DEFAULT,
        &mut workspace,
    )
    .ok()?;
    let indices = encode_index_sequence(&indices, IndexEncoding::DEFAULT, &mut workspace).ok()?;
    if !plausible(count, mesh.faces.len(), vertices.len(), indices.len()) {
        return None;
    }
    let mut bytes = Vec::with_capacity(HEADER + vertices.len() + indices.len());
    bytes.extend_from_slice(&PACKED);
    for number in [count, mesh.faces.len(), vertices.len()] {
        bytes.extend_from_slice(&(number as u32).to_le_bytes());
    }
    bytes.extend_from_slice(&vertices);
    bytes.extend_from_slice(&indices);
    Some(bytes)
}

pub fn read(name: &str, bytes: &[u8]) -> Result<Mesh, ProjectError> {
    let bad = || ProjectError::BadMesh {
        name: name.to_owned(),
    };
    let mesh = match bytes.get(..4) {
        Some(magic) if magic == PACKED => unpacked(bytes),
        Some(magic) if magic == raw::MAGIC => raw::read(bytes),
        _ => None,
    }
    .ok_or_else(bad)?;
    let limit = mesh.vertices.len() as u32;
    if mesh.faces.iter().flatten().any(|index| *index >= limit) {
        return Err(bad());
    }
    Ok(mesh)
}

/// Whether a header's counts fit the bytes behind them, so nothing is unpacked for a count alone:
/// an index packs into a byte at least, a vertex into no less than 1/128 of one (ADR 0505).
fn plausible(vertices: usize, faces: usize, vertex_bytes: usize, index_bytes: usize) -> bool {
    let indices = faces.saturating_mul(3);
    indices <= index_bytes && vertices <= indices.saturating_add(vertex_bytes.saturating_mul(128))
}

/// The mesh packed in `bytes`, or `None` where they do not hold one.
fn unpacked(bytes: &[u8]) -> Option<Mesh> {
    let vertices = u32_at(bytes, 4)? as usize;
    let faces = u32_at(bytes, 8)? as usize;
    let packed_vertices = u32_at(bytes, 12)? as usize;
    let (vertex_bytes, index_bytes) = bytes.get(HEADER..)?.split_at_checked(packed_vertices)?;
    if !plausible(vertices, faces, vertex_bytes.len(), index_bytes.len()) {
        return None;
    }
    let mut workspace = Workspace::default();
    let vertex_bytes =
        decode_vertex_buffer(vertices, VERTEX_BYTES, vertex_bytes, &mut workspace).ok()?;
    let indices = faces.checked_mul(3)?;
    let index_bytes =
        decode_index_sequence(indices, INDEX_BYTES, index_bytes, &mut workspace).ok()?;
    let (floats, _) = vertex_bytes.as_chunks::<4>();
    let floats: Vec<f32> = floats.iter().copied().map(f32_of).collect();
    let (indices, _) = index_bytes.as_chunks::<4>();
    let indices: Vec<u32> = indices.iter().copied().map(u32::from_le_bytes).collect();
    let (corners, _) = indices.as_chunks::<3>();
    Some(Mesh::new(
        (floats.as_chunks::<3>().0.iter())
            .map(|&[x, y, z]| Vec3::new(x, y, z))
            .collect(),
        corners.to_vec(),
    ))
}

fn u32_at(bytes: &[u8], at: usize) -> Option<u32> {
    let four = bytes.get(at..at.checked_add(4)?)?;
    four.try_into().ok().map(u32::from_le_bytes)
}

fn f32_of(four: [u8; 4]) -> f32 {
    f32::from_le_bytes(four)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tetrahedron() -> Mesh {
        Mesh::new(
            vec![
                Vec3::ZERO,
                Vec3::new(1.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(0.0, 0.0, 1.0),
            ],
            vec![[0, 2, 1], [0, 1, 3], [0, 3, 2], [1, 2, 3]],
        )
    }

    #[test]
    fn a_mesh_comes_back_with_the_same_faces_in_the_same_order() {
        let mesh = tetrahedron();
        let back = read("models/0.mesh", &write(&mesh)).expect("what was just written reads");
        assert_eq!(
            back, mesh,
            "a face index is what a painted patch is stored as"
        );
    }

    #[test]
    fn a_mesh_written_raw_before_packing_reads_the_same() {
        let mesh = tetrahedron();
        let bytes = raw::write(&mesh);
        assert_eq!(bytes[..4], raw::MAGIC, "the old layout");
        let back = read("models/0.mesh", &bytes).expect("an older project's mesh reads");
        assert_eq!(back, mesh);
    }

    #[test]
    fn a_truncated_raw_blob_is_refused() {
        let bytes = raw::write(&tetrahedron());
        let error =
            read("models/0.mesh", &bytes[..bytes.len() - 4]).expect_err("the body is short");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }

    #[test]
    fn a_packed_blob_claiming_more_faces_than_it_holds_is_refused() {
        let mut bytes = write(&tetrahedron());
        bytes[8..12].copy_from_slice(&u32::MAX.to_le_bytes());
        let error = read("models/0.mesh", &bytes).expect_err("four billion faces are not there");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }

    #[test]
    fn a_mesh_is_written_packed() {
        let bytes = write(&tetrahedron());
        assert_eq!(bytes[..4], PACKED, "a mesh this small is packed");
    }

    #[test]
    fn a_ball_comes_back_bit_for_bit_with_every_corner_where_it_was() {
        let mut ball = core_geometry::ball(Vec3::new(0.1, -7.3, 2.9), 12.345, 40, 64);
        for (index, face) in ball.faces.iter_mut().enumerate() {
            face.rotate_left(index % 3);
        }
        let back = read("models/0.mesh", &write(&ball)).expect("a packed ball reads");
        assert_eq!(
            back.faces, ball.faces,
            "each face, its corners in their order"
        );
        let bits = |mesh: &Mesh| -> Vec<[u32; 3]> {
            let bits = |vertex: &Vec3| [vertex.x.to_bits(), vertex.y.to_bits(), vertex.z.to_bits()];
            mesh.vertices.iter().map(bits).collect()
        };
        assert_eq!(bits(&back), bits(&ball), "every coordinate to the bit");
    }

    #[test]
    fn a_header_counting_more_vertices_than_its_bytes_could_hold_is_refused() {
        let mut bytes = write(&tetrahedron());
        bytes[4..8].copy_from_slice(&50_000_000_u32.to_le_bytes());
        let error =
            read("models/0.mesh", &bytes).expect_err("fifty million vertices in a few bytes");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }

    #[test]
    fn the_densest_mesh_the_codec_packs_still_reads() {
        // A million equal vertices and no face pack at some 85 vertices a byte.
        let loose = Mesh::new(vec![Vec3::ZERO; 1_000_000], Vec::new());
        let bytes = write(&loose);
        assert_eq!(
            bytes[..4],
            PACKED,
            "packed, its counts within what a reader allows"
        );
        let back = read("models/0.mesh", &bytes).expect("what was just written reads");
        assert_eq!(back.vertices.len(), 1_000_000);
    }

    #[test]
    fn an_empty_mesh_round_trips() {
        let back = read("models/0.mesh", &write(&Mesh::default())).expect("an empty mesh reads");
        assert!(back.is_empty());
    }

    #[test]
    fn a_blob_without_the_magic_is_refused() {
        let error = read("models/0.mesh", b"not a mesh at all").expect_err("the magic is wrong");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }

    #[test]
    fn a_truncated_blob_is_refused() {
        let bytes = write(&tetrahedron());
        let error =
            read("models/0.mesh", &bytes[..bytes.len() - 4]).expect_err("the body is short");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }

    #[test]
    fn a_face_pointing_past_the_vertices_is_refused() {
        let mesh = Mesh::new(vec![Vec3::ZERO], vec![[0, 1, 2]]);
        let error = read("models/0.mesh", &write(&mesh)).expect_err("the face is out of range");
        assert!(matches!(error, ProjectError::BadMesh { .. }));
    }
}
