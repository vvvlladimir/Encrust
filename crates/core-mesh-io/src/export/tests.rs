use std::io::{Cursor, Read};
use std::path::Path;

use core_geometry::{Mesh, Scalar, Vec3, ball, cuboid, signed_volume};

use super::*;
use crate::{MeshLoader, ModelFile, StlLoader, ThreeMfLoader};

const TOLERANCE: Scalar = 1e-3;

fn written(format: MeshFormat, parts: &[ExportPart<'_>]) -> Vec<u8> {
    let mut bytes = Cursor::new(Vec::new());
    write_mesh(format, parts, &mut bytes).expect("a cursor takes every byte");
    bytes.into_inner()
}

fn read_back(loader: &dyn MeshLoader, name: &str, bytes: Vec<u8>) -> Mesh {
    let mut source = Cursor::new(bytes);
    let file = ModelFile {
        path: Path::new(name),
        source: &mut source,
        beside: &|_| None,
    };
    loader
        .read(file)
        .expect("a file just written reads back")
        .mesh
}

fn ten_mm_cube() -> Mesh {
    cuboid(Vec3::ZERO, Vec3::splat(10.0))
}

#[test]
fn a_cube_comes_back_from_stl_with_its_volume() {
    let cube = ten_mm_cube();
    let parts = [ExportPart::bare("cube", &cube)];
    let mesh = read_back(&StlLoader, "cube.stl", written(MeshFormat::Stl, &parts));
    assert_eq!(mesh.faces.len(), cube.faces.len());
    let volume = signed_volume(&mesh);
    assert!(
        (volume - 1000.0).abs() < TOLERANCE,
        "a 10 mm cube holds 1000 mm³, read back {volume}"
    );
}

#[test]
fn a_binary_stl_never_opens_like_an_ascii_one() {
    let cube = ten_mm_cube();
    let parts = [ExportPart::bare("cube", &cube)];
    let bytes = written(MeshFormat::Stl, &parts);
    assert!(!bytes.starts_with(b"solid"));
    assert_eq!(bytes.len(), 84 + 50 * cube.faces.len());
}

#[test]
fn every_stl_normal_points_out_of_the_cube() {
    let cube = ten_mm_cube();
    let parts = [ExportPart::bare("cube", &cube)];
    let bytes = written(MeshFormat::Stl, &parts);
    let centre = Vec3::splat(5.0);
    for record in bytes[84..].as_chunks::<50>().0 {
        let value = |at: usize| {
            let field: [u8; 4] = record[at..at + 4].try_into().expect("a field is 4 bytes");
            Scalar::from_le_bytes(field)
        };
        let normal = Vec3::new(value(0), value(4), value(8));
        let corner = Vec3::new(value(12), value(16), value(20));
        assert!(
            (normal.length() - 1.0).abs() < TOLERANCE,
            "unit normal, got {normal}"
        );
        assert!(
            normal.dot(corner - centre) > 0.0,
            "{normal} points into the cube"
        );
    }
}

#[test]
fn a_3mf_keeps_every_part_and_its_volume() {
    let cube = ten_mm_cube();
    let sphere = ball(Vec3::new(30.0, 0.0, 5.0), 5.0, 16, 32);
    let parts = [
        ExportPart::bare("cube", &cube),
        ExportPart::bare("sphere", &sphere),
    ];
    let mesh = read_back(
        &ThreeMfLoader,
        "plate.3mf",
        written(MeshFormat::ThreeMf, &parts),
    );
    assert_eq!(mesh.faces.len(), cube.faces.len() + sphere.faces.len());
    let expected = signed_volume(&cube) + signed_volume(&sphere);
    let volume = signed_volume(&mesh);
    assert!(
        (volume - expected).abs() < TOLERANCE * expected,
        "the cube and the sphere hold {expected} mm³, read back {volume}"
    );
}

fn model_part(bytes: Vec<u8>) -> String {
    let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("a package just written");
    let mut text = String::new();
    archive
        .by_name("3D/3dmodel.model")
        .expect("the root model part is written")
        .read_to_string(&mut text)
        .expect("the model part is UTF-8");
    text
}

#[test]
fn a_part_name_is_escaped_in_the_3mf() {
    let cube = ten_mm_cube();
    let parts = [ExportPart::bare("a & <b>", &cube)];
    let text = model_part(written(MeshFormat::ThreeMf, &parts));
    assert!(text.contains(r#"name="a &amp; &lt;b&gt;""#), "{text}");
    assert!(text.contains(r#"unit="millimeter""#));
}

#[test]
fn a_3mf_drops_a_triangle_naming_one_corner_twice() {
    let mut cube = ten_mm_cube();
    cube.faces.push([0, 0, 1]);
    let parts = [ExportPart::bare("cube", &cube)];
    let mesh = read_back(
        &ThreeMfLoader,
        "cube.3mf",
        written(MeshFormat::ThreeMf, &parts),
    );
    assert_eq!(mesh.faces.len(), cube.faces.len() - 1);
}

#[test]
fn a_part_with_too_few_triangles_is_left_out_of_the_3mf() {
    let cube = ten_mm_cube();
    let sliver = Mesh::new(vec![Vec3::ZERO, Vec3::X, Vec3::Y], vec![[0, 1, 2]]);
    let parts = [
        ExportPart::bare("sliver", &sliver),
        ExportPart::bare("cube", &cube),
    ];
    let text = model_part(written(MeshFormat::ThreeMf, &parts));
    assert!(!text.contains("sliver"), "{text}");
    assert_eq!(text.matches("<item ").count(), 1);
}

#[test]
fn the_extension_picks_the_format_in_any_case() {
    assert_eq!(
        MeshFormat::for_path(Path::new("a.STL")).ok(),
        Some(MeshFormat::Stl)
    );
    assert_eq!(
        MeshFormat::for_path(Path::new("a.3mf")).ok(),
        Some(MeshFormat::ThreeMf)
    );
}

#[test]
fn an_unknown_extension_is_refused() {
    let error = MeshFormat::for_path(Path::new("plate.obj"));
    assert!(
        matches!(error, Err(MeshIoError::UnsupportedExtension(extension)) if extension == "obj")
    );
}

#[test]
fn a_plate_past_the_stl_count_is_refused() {
    let faces = u32::MAX as usize + 1;
    assert!(matches!(
        stl::face_count(faces),
        Err(MeshIoError::TooManyFaces { faces: refused }) if refused == faces
    ));
}

/// A sink that takes nothing, as a full disk does.
struct Full;

impl std::io::Write for Full {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        Err(std::io::Error::other("disk full"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

impl std::io::Seek for Full {
    fn seek(&mut self, _: std::io::SeekFrom) -> std::io::Result<u64> {
        Ok(0)
    }
}

#[test]
fn a_sink_that_refuses_bytes_fails_the_write() {
    let cube = ten_mm_cube();
    let parts = [ExportPart::bare("cube", &cube)];
    for format in [MeshFormat::Stl, MeshFormat::ThreeMf] {
        let error = write_mesh(format, &parts, Full);
        assert!(
            matches!(error, Err(MeshIoError::Write { .. })),
            "{format:?}"
        );
    }
}

#[test]
fn a_write_stopped_at_any_point_fails() {
    let ball = ball(Vec3::ZERO, 5.0, 16, 32);
    let parts = [ExportPart::bare("ball", &ball)];
    for format in [MeshFormat::Stl, MeshFormat::ThreeMf] {
        let whole = written(format, &parts).len();
        let mut stopped_at = 0;
        loop {
            let asked = std::cell::Cell::new(0);
            let stopped = || asked.replace(asked.get() + 1) >= stopped_at;
            let mut bytes = Cursor::new(Vec::new());
            let error = write_mesh_until(format, &parts, &mut bytes, &stopped);
            if asked.get() <= stopped_at {
                assert!(error.is_ok(), "{format:?} never stopped");
                assert_eq!(bytes.into_inner().len(), whole, "{format:?}");
                break;
            }
            assert!(
                matches!(error, Err(MeshIoError::Write { .. })),
                "{format:?} stopped at {stopped_at}"
            );
            stopped_at += 1;
        }
        assert!(stopped_at > 1, "{format:?} asks as it goes, not once");
    }
}

#[test]
fn supports_are_an_object_of_their_own_named_after_their_model() {
    let cube = ten_mm_cube();
    let post = cuboid(Vec3::new(4.0, 4.0, -5.0), Vec3::new(6.0, 6.0, 0.0));
    let parts = [ExportPart {
        name: "cube",
        body: &cube,
        supports: Some(&post),
    }];
    let text = model_part(written(MeshFormat::ThreeMf, &parts));
    assert!(text.contains(r#"name="cube supports""#), "{text}");
    assert_eq!(text.matches("<item ").count(), 2);
    let mesh = read_back(&StlLoader, "cube.stl", written(MeshFormat::Stl, &parts));
    assert_eq!(mesh.faces.len(), cube.faces.len() + post.faces.len());
}
