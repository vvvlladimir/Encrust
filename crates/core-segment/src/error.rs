use thiserror::Error;

/// Why a model cannot be painted into parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum SegmentError {
    #[error("the model has no faces to paint into parts")]
    NoFaces,
}
