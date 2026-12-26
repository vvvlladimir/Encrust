/// Why a mesh could not be sliced.
#[derive(Debug, thiserror::Error)]
pub enum SliceError {
    /// A layer height that is not above zero, or is no number.
    #[error("layer height must be greater than zero, got {0}")]
    NonPositiveLayerHeight(f32),

    #[error(
        "{height_mm} mm in layers of {layer_height_mm} mm is a stack of over {max} layers, which no printer prints"
    )]
    TooManyLayers {
        height_mm: f32,
        layer_height_mm: f32,
        max: u32,
    },

    #[error("the cusp target must be greater than zero, got {0}")]
    NonPositiveCusp(f32),

    #[error("the layer range runs from {min_mm} mm down to {max_mm} mm")]
    UpsideDownRange { min_mm: f32, max_mm: f32 },

    #[error("mesh has no triangles")]
    EmptyMesh,

    #[error("the model is flat: it has no height to cut into layers")]
    Flat,

    #[error("the model stands wholly under the plate, its top at {top_mm} mm")]
    UnderThePlate { top_mm: f32 },
}
