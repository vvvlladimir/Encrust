use core_geometry::Scalar;

use crate::Contour;

/// Every contour found on one slicing plane.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Layer {
    /// Height of the sampling plane, the middle of the layer, millimetres above the
    /// build plate.
    pub z: Scalar,
    pub contours: Vec<Contour>,
    /// Contours of the other planes sampled inside this layer's band, lowest first, when more
    /// than one was asked for. Only a rasteriser reads them; see `docs/design/slicing.md`.
    pub extra: Vec<Vec<Contour>>,
    /// Thickness of the layer whose band the planes split, millimetres; `0` where one plane
    /// was cut.
    pub thickness_mm: Scalar,
    /// Which of the contours, on any plane of the band, are supports rather than models.
    pub supports: Vec<Contour>,
}

impl Layer {
    pub fn new(z: Scalar, contours: Vec<Contour>) -> Self {
        Self {
            z,
            contours,
            extra: Vec::new(),
            thickness_mm: 0.0,
            supports: Vec::new(),
        }
    }

    pub fn empty(z: Scalar) -> Self {
        Self::new(z, Vec::new())
    }

    /// Every plane sampled inside the band, lowest first, and where `contours` stands among
    /// them: the middle, or just under it for an even count, as `Windows` lays them out.
    pub fn planes_lowest_first(&self) -> (Vec<&[Contour]>, usize) {
        let lead = self.extra.len() / 2;
        let (below, above) = self.extra.split_at(lead);
        let planes = below
            .iter()
            .map(Vec::as_slice)
            .chain(std::iter::once(self.contours.as_slice()))
            .chain(above.iter().map(Vec::as_slice))
            .collect();
        (planes, lead)
    }

    /// Whether no plane sampled inside this layer's band found anything.
    pub fn is_empty(&self) -> bool {
        self.contours.is_empty() && self.extra.iter().all(Vec::is_empty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_layer_keeps_its_height() {
        let layer = Layer::empty(1.25);
        assert!(layer.is_empty());
        assert!((layer.z - 1.25).abs() < Scalar::EPSILON);
    }
}
