//! Loading meshes from a file or its bytes into [`core_geometry::Mesh`], and writing them back.

mod error;
mod export;
mod loaded;
mod loader;
mod obj;
mod picture;
mod stl;
mod three_mf;

pub use error::MeshIoError;
pub use export::{ExportPart, MeshFormat, mesh_bytes, write_mesh, write_mesh_until};
pub use loaded::{Loaded, Texture};
pub use loader::{MESH_EXTENSIONS, MeshLoader, ModelFile, ReadSeek, loader_for_extension};
pub use obj::ObjLoader;
pub use picture::{MAX_PICTURE_PX, Picture, decode_picture};
pub use stl::StlLoader;
pub use three_mf::ThreeMfLoader;
