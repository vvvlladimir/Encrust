//! Writing meshes back out as a model file another program opens (ADR 0484).

mod stl;
#[cfg(test)]
mod tests;
mod three_mf;

use std::io::{Seek, Write};
use std::path::Path;

use core_geometry::Mesh;

use crate::MeshIoError;

/// One model of an exported file, millimetres: a name a reader can show, its body, and what
/// stands under it, which a 3MF keeps as an object of its own named after the model.
#[derive(Debug, Clone, Copy)]
pub struct ExportPart<'a> {
    pub name: &'a str,
    pub body: &'a Mesh,
    pub supports: Option<&'a Mesh>,
}

impl<'a> ExportPart<'a> {
    /// A model with nothing under it.
    pub fn bare(name: &'a str, body: &'a Mesh) -> Self {
        Self {
            name,
            body,
            supports: None,
        }
    }

    /// Its body, then its supports where it has any.
    fn meshes(&self) -> impl Iterator<Item = &'a Mesh> {
        let supports = self.supports.filter(|supports| !supports.is_empty());
        std::iter::once(self.body).chain(supports)
    }
}

/// A model file Encrust writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeshFormat {
    /// Binary STL: every part in one nameless triangle list.
    Stl,
    /// A 3MF package: each part its own named object, units stated.
    ThreeMf,
}

impl MeshFormat {
    /// The format a file name's extension asks for.
    pub fn for_path(path: &Path) -> Result<Self, MeshIoError> {
        let extension = path
            .extension()
            .and_then(|text| text.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        match extension.as_str() {
            "stl" => Ok(Self::Stl),
            "3mf" => Ok(Self::ThreeMf),
            _ => Err(MeshIoError::UnsupportedExtension(extension)),
        }
    }
}

/// Writes `parts` into `sink` as `format`.
pub fn write_mesh<W: Write + Seek>(
    format: MeshFormat,
    parts: &[ExportPart<'_>],
    sink: W,
) -> Result<(), MeshIoError> {
    match format {
        MeshFormat::Stl => stl::write(parts, sink),
        MeshFormat::ThreeMf => three_mf::write(parts, sink),
    }
}

/// Writes `parts` to the file at `path` in the format its extension names, leaving no
/// half-written file behind.
pub fn write_mesh_file(path: &Path, parts: &[ExportPart<'_>]) -> Result<(), MeshIoError> {
    let format = MeshFormat::for_path(path)?;
    let file_failed = |source| MeshIoError::WriteFile {
        path: path.to_owned(),
        source,
    };
    let file = std::fs::File::create(path).map_err(file_failed)?;
    let written = write_mesh(format, parts, file);
    if written.is_err() {
        // The write's own error is the one to report; a leftover that will not go is no worse.
        let _ = std::fs::remove_file(path);
    }
    written.map_err(|error| match error {
        MeshIoError::Write { source } => file_failed(source),
        other => other,
    })
}

/// The file `write_mesh` would write, in memory: what a browser downloads and a window hands
/// itself as a dropped file.
pub fn mesh_bytes(format: MeshFormat, parts: &[ExportPart<'_>]) -> Result<Vec<u8>, MeshIoError> {
    let mut bytes = std::io::Cursor::new(Vec::new());
    write_mesh(format, parts, &mut bytes)?;
    Ok(bytes.into_inner())
}

fn write_failed(source: std::io::Error) -> MeshIoError {
    MeshIoError::Write { source }
}
