use crate::mask::{Footprint, Mask};

/// What packing has laid on the plate, in cells: where models stand, and where anything does.
/// A model keeps clear of everything, supports only of models (ADR 0488).
#[derive(Debug, Clone)]
pub(crate) struct Occupied {
    models: Mask,
    anything: Mask,
}

impl Occupied {
    pub(crate) fn empty(width: usize, height: usize) -> Self {
        let models = Mask::empty(width, height);
        Self {
            anything: models.clone(),
            models,
        }
    }

    /// Marks a cell no part may cover, model or support.
    pub(crate) fn block(&mut self, x: usize, y: usize) {
        self.models.set(x, y);
        self.anything.set(x, y);
    }

    /// Whether `footprint`, its corner at cell `(x, y)`, meets what is laid or leaves the plate.
    pub(crate) fn hits(&self, footprint: &Footprint, x: isize, y: isize) -> bool {
        let (Ok(x), Ok(y)) = (usize::try_from(x), usize::try_from(y)) else {
            return true;
        };
        footprint.mask.hits(&self.anything, x, y)
            || (footprint.supports.as_ref())
                .is_some_and(|supports| supports.hits(&self.models, x, y))
    }

    /// Lays `footprint` grown by `gap` cells, the corner of the grown masks at cell `(x, y)`;
    /// what falls outside the cells is left off.
    pub(crate) fn paint(&mut self, footprint: &Footprint, gap: usize, x: isize, y: isize) {
        let before = (x.min(0).unsigned_abs(), y.min(0).unsigned_abs());
        let (x, y) = (x.max(0).unsigned_abs(), y.max(0).unsigned_abs());
        let laid = |mask: &Mask| mask.grown(gap).without_corner(before);
        let model = laid(&footprint.mask);
        model.paint(&mut self.models, x, y);
        model.paint(&mut self.anything, x, y);
        if let Some(supports) = &footprint.supports {
            laid(supports).paint(&mut self.anything, x, y);
        }
    }
}
