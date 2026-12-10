use std::path::PathBuf;

/// Why a mesh could not be loaded or written.
#[derive(Debug, thiserror::Error)]
pub enum MeshIoError {
    #[error("cannot read {path}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("{path} is not valid {format}: {reason}")]
    Malformed {
        path: PathBuf,
        format: &'static str,
        reason: String,
    },

    #[error("texture {name} cannot be decoded: {reason}")]
    UndecodableTexture { name: String, reason: String },

    #[error("no loader registered for extension {0:?}")]
    UnsupportedExtension(String),

    #[error("cannot write {path}")]
    WriteFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("cannot write the model file")]
    Write {
        #[source]
        source: std::io::Error,
    },

    #[error("{faces} triangles do not fit a binary STL, which counts at most 4294967295")]
    TooManyFaces { faces: usize },

    #[error("{0} import is not implemented yet")]
    Unimplemented(&'static str),
}
