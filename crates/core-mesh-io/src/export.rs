//! Writing meshes back out as a model file another program opens (ADR 0484).

mod stl;
#[cfg(test)]
mod tests;
mod three_mf;

use std::io::{self, Seek, Write};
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
    write_mesh_until(format, parts, sink, &|| false)
}

/// The same, failing as a write that broke off once `stopped` says so.
pub fn write_mesh_until<W: Write + Seek>(
    format: MeshFormat,
    parts: &[ExportPart<'_>],
    sink: W,
    stopped: &dyn Fn() -> bool,
) -> Result<(), MeshIoError> {
    match format {
        MeshFormat::Stl => stl::write(parts, Stoppable { sink, stopped }),
        MeshFormat::ThreeMf => three_mf::write(parts, sink, stopped),
    }
}

/// Where the triangles go until `stopped`. Over a `ZipWriter` and never under it: one that fails
/// as it goes back to an entry's header cannot end its archive when dropped.
struct Stoppable<'a, W> {
    sink: W,
    stopped: &'a dyn Fn() -> bool,
}

impl<W: Write> Write for Stoppable<'_, W> {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        if (self.stopped)() {
            return Err(io::Error::other("stopped"));
        }
        self.sink.write(bytes)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.sink.flush()
    }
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
