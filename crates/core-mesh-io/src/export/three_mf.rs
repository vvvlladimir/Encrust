use std::io::{BufWriter, Seek, Write};

use core_geometry::Mesh;
use quick_xml::escape::escape;
use zip::CompressionMethod;
use zip::result::ZipResult;
use zip::write::{SimpleFileOptions, ZipWriter};

use super::{ExportPart, Stoppable, write_failed};
use crate::MeshIoError;

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
<Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
<Default Extension="model" ContentType="application/vnd.ms-package.3dmanufacturing-3dmodel+xml"/>
</Types>
"#;

const RELATIONSHIPS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
<Relationship Target="/3D/3dmodel.model" Id="rel0" Type="http://schemas.microsoft.com/3dmanufacturing/2013/01/3dmodel"/>
</Relationships>
"#;

/// What a 3MF's metadata names as its writer; the crate shares the workspace's version.
const APPLICATION: &str = concat!("Encrust ", env!("CARGO_PKG_VERSION"));

/// Fewest triangles core §4.1 allows an object of type `model`.
const MIN_TRIANGLES: usize = 4;

/// Bytes of XML one vertex or one triangle takes at most, to know when the part needs Zip64:
/// an `f32` printed without exponent runs to 48 characters, three of them in a vertex.
const MOST_BYTES_PER_ELEMENT: u64 = 170;

pub(super) fn write(
    parts: &[ExportPart<'_>],
    sink: impl Write + Seek,
    stopped: &dyn Fn() -> bool,
) -> Result<(), MeshIoError> {
    package(parts, sink, stopped).map_err(|error| match error {
        zip::result::ZipError::Io(source) => write_failed(source),
        other => write_failed(std::io::Error::other(other)),
    })
}

fn package(
    parts: &[ExportPart<'_>],
    sink: impl Write + Seek,
    stopped: &dyn Fn() -> bool,
) -> ZipResult<()> {
    let elements: usize = (parts.iter().flat_map(ExportPart::meshes))
        .map(|mesh| mesh.vertices.len() + mesh.faces.len())
        .sum();
    let deflated = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    let mut zip = ZipWriter::new(sink);
    zip.start_file("[Content_Types].xml", deflated)?;
    zip.write_all(CONTENT_TYPES.as_bytes())?;
    zip.start_file("_rels/.rels", deflated)?;
    zip.write_all(RELATIONSHIPS.as_bytes())?;
    let large = elements as u64 * MOST_BYTES_PER_ELEMENT >= u64::from(u32::MAX);
    zip.start_file("3D/3dmodel.model", deflated.large_file(large))?;
    let sink = &mut zip;
    let mut out = BufWriter::new(Stoppable { sink, stopped });
    model(parts, &mut out)?;
    out.flush()?;
    drop(out);
    zip.finish()?;
    Ok(())
}

/// The root model part: each body and each set of supports an object of type `model`, which a
/// reader must print solid, placed once in the build in plate millimetres (ADR 0484).
fn model(parts: &[ExportPart<'_>], out: &mut impl Write) -> std::io::Result<()> {
    writeln!(out, r#"<?xml version="1.0" encoding="UTF-8"?>"#)?;
    writeln!(
        out,
        r#"<model unit="millimeter" xml:lang="und" xmlns="http://schemas.microsoft.com/3dmanufacturing/core/2015/02">"#
    )?;
    writeln!(
        out,
        r#"<metadata name="Application">{}</metadata>"#,
        escape(APPLICATION)
    )?;
    writeln!(out, "<resources>")?;
    let mut ids = Vec::with_capacity(parts.len() * 2);
    for part in parts {
        let supports_name = format!("{} supports", part.name);
        let names = [part.name, supports_name.as_str()];
        for (name, mesh) in names.into_iter().zip(part.meshes()) {
            let id = ids.len() + 1;
            if object(id, name, mesh, out)? {
                ids.push(id);
            }
        }
    }
    writeln!(out, "</resources>\n<build>")?;
    for id in ids {
        writeln!(out, r#"<item objectid="{id}"/>"#)?;
    }
    writeln!(out, "</build>\n</model>")
}

/// Writes `mesh` as object `id`, or nothing and `false` where too few triangles are left.
fn object(id: usize, name: &str, mesh: &Mesh, out: &mut impl Write) -> std::io::Result<bool> {
    // Core §4.1.4: a triangle's three indices MUST be distinct.
    let faces: Vec<&[u32; 3]> = (mesh.faces.iter())
        .filter(|[a, b, c]| a != b && b != c && a != c)
        .collect();
    if faces.len() < MIN_TRIANGLES {
        tracing::warn!(part = name, "left out of the 3MF: too few triangles");
        return Ok(false);
    }
    writeln!(
        out,
        r#"<object id="{id}" type="model" name="{}"><mesh><vertices>"#,
        escape(name)
    )?;
    for vertex in &mesh.vertices {
        // `Display` of an `f32` is the shortest text that reads back to it, never an exponent.
        writeln!(
            out,
            r#"<vertex x="{}" y="{}" z="{}"/>"#,
            vertex.x, vertex.y, vertex.z
        )?;
    }
    writeln!(out, "</vertices><triangles>")?;
    for [a, b, c] in faces {
        writeln!(out, r#"<triangle v1="{a}" v2="{b}" v3="{c}"/>"#)?;
    }
    writeln!(out, "</triangles></mesh></object>")?;
    Ok(true)
}
