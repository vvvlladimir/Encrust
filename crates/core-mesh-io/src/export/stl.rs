use std::io::{BufWriter, Write};

use core_geometry::Vec3;

use super::{ExportPart, write_failed};
use crate::MeshIoError;

/// Never starts with `solid`, which readers take for the start of an ASCII file.
const HEADER: &[u8] = b"binary STL from Encrust, millimetres";

pub(super) fn write(parts: &[ExportPart<'_>], sink: impl Write) -> Result<(), MeshIoError> {
    let meshes = || parts.iter().flat_map(ExportPart::meshes);
    let faces = meshes().map(|mesh| mesh.faces.len()).sum();
    let count = face_count(faces)?;
    let mut out = BufWriter::new(sink);
    let mut header = [0; 80];
    header[..HEADER.len()].copy_from_slice(HEADER);
    out.write_all(&header).map_err(write_failed)?;
    out.write_all(&count.to_le_bytes()).map_err(write_failed)?;
    for mesh in meshes() {
        let vertices = &mesh.vertices;
        for face in &mesh.faces {
            let [a, b, c] = face.map(|index| vertices[index as usize]);
            let mut record = [0; 50];
            let corners = [(b - a).cross(c - a).normalize_or_zero(), a, b, c];
            let values = corners.iter().flat_map(Vec3::to_array);
            for (slot, value) in record.as_chunks_mut::<4>().0.iter_mut().zip(values) {
                *slot = value.to_le_bytes();
            }
            out.write_all(&record).map_err(write_failed)?;
        }
    }
    out.flush().map_err(write_failed)
}

/// The count field is 32 bits, so a bigger plate has no binary STL.
pub(super) fn face_count(faces: usize) -> Result<u32, MeshIoError> {
    u32::try_from(faces).map_err(|_| MeshIoError::TooManyFaces { faces })
}
