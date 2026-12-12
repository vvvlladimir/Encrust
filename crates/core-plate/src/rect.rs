use core_geometry::{Aabb, Scalar, Vec2};

/// A box across the plate, millimetres: what a model, its supports or its raft cover.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub min: Vec2,
    pub max: Vec2,
}

impl Rect {
    /// What `bounds`, plate millimetres, cover of the plate seen from above.
    pub fn under(bounds: &Aabb) -> Self {
        Self {
            min: bounds.mins.truncate(),
            max: bounds.maxs.truncate(),
        }
    }

    /// How much of the plate it covers, square millimetres.
    pub fn area_mm2(&self) -> Scalar {
        (self.max - self.min).element_product()
    }
}
