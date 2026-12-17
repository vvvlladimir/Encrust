//! Which draws of a frame can be seen: one wholly out of the view is left to the passes
//! drawn from a light, whose shadow may still fall into it.

use core_geometry::Aabb;

use super::FrameInput;
use crate::render::frustum::out_of_view;
use crate::render::vertex::ModelInstance;

/// Whether the mesh boxed by `bounds` can paint a pixel of `frame` once `instance` places
/// it. A mesh with no box has no face to paint.
pub(super) fn seen(
    bounds: Option<&Aabb>,
    instance: &ModelInstance,
    frame: &FrameInput<'_>,
) -> bool {
    bounds.is_some_and(|bounds| !out_of_view(frame.view_projection * instance.placement(), bounds))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::render::gpu::fixtures;
    use crate::render::vertex::NOT_MARKED;
    use crate::ui::theme;
    use core_geometry::{Transform, Vec3, cuboid};

    /// Whether a unit cube moved by `x` is seen in a frame whose clip space is the plate's.
    fn cube_moved_seen(x: f32) -> bool {
        let bounds = cuboid(Vec3::ZERO, Vec3::ONE).aabb();
        let instance = ModelInstance::new(
            Transform::from_translation(Vec3::new(x, 0.0, 0.0)),
            theme::scene().object,
            NOT_MARKED,
        );
        seen(bounds.as_ref(), &instance, &fixtures::frame(&[]))
    }

    #[test]
    fn a_model_placed_out_of_the_view_is_not_seen() {
        assert!(cube_moved_seen(-0.5), "one across the view's edge is seen");
        assert!(!cube_moved_seen(5.0), "one moved past the edge is not");
    }
}
