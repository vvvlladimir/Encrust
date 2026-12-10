use thiserror::Error;

/// Why a model cannot be painted into parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SegmentError {
    /// The mesh has no faces.
    #[error("the model has no faces to paint into parts")]
    NoFaces,
    /// The watch asked the reading or the painting to stop.
    #[error("painting the model into parts was given up on")]
    GivenUp,
    /// A painting of another mesh, `labelled` faces against the mesh's `faces`.
    #[error("the painting holds {labelled} faces and the mesh {faces}")]
    OtherMesh { faces: usize, labelled: usize },
}
