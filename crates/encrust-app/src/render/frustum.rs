//! Whether a box can paint a pixel of the frame, which the viewport asks before drawing a
//! mesh and before spending the frame's faces on it.

use core_geometry::glam::Vec4;
use core_geometry::{Aabb, Mat4};

/// Share of the frame's half-width a box may stand past its edge and still count as seen:
/// a picture at rest is jittered and sheared through its lens, a little off the view asked.
const MARGIN: f32 = 0.02;

/// Whether `bounds`, in the frame `clip_from_local` maps to clip space, lies wholly past
/// one side of the view or wholly behind the eye. Conservative: a box that may show is kept.
pub fn out_of_view(clip_from_local: Mat4, bounds: &Aabb) -> bool {
    let (low, high) = (bounds.mins, bounds.maxs);
    let corners: [Vec4; 8] = std::array::from_fn(|corner| {
        let pick = |bit: usize, low: f32, high: f32| if corner & bit == 0 { low } else { high };
        clip_from_local
            * Vec4::new(
                pick(1, low.x, high.x),
                pick(2, low.y, high.y),
                pick(4, low.z, high.z),
                1.0,
            )
    });
    let reach = |clip: &Vec4| clip.w * (1.0 + MARGIN);
    let all = |outside: &dyn Fn(&Vec4) -> bool| corners.iter().all(outside);
    all(&|clip| clip.w <= 0.0)
        || all(&|clip| clip.x < -reach(clip))
        || all(&|clip| clip.x > reach(clip))
        || all(&|clip| clip.y < -reach(clip))
        || all(&|clip| clip.y > reach(clip))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::OrbitCamera;
    use core_geometry::{Vec3, cuboid};

    /// A camera 200 mm from the plate's middle, looking at it as the window opens.
    fn camera() -> OrbitCamera {
        OrbitCamera {
            target: Vec3::new(100.0, 60.0, 0.0),
            distance_mm: 200.0,
            ..OrbitCamera::default()
        }
    }

    fn cube_at(centre: Vec3) -> Aabb {
        cuboid(centre - Vec3::splat(5.0), centre + Vec3::splat(5.0))
            .aabb()
            .expect("a cube has a box")
    }

    fn seen(camera: &OrbitCamera, at: Vec3) -> bool {
        !out_of_view(camera.view_projection(1.0), &cube_at(at))
    }

    #[test]
    fn a_box_at_the_target_is_seen() {
        assert!(seen(&camera(), Vec3::new(100.0, 60.0, 0.0)));
    }

    #[test]
    fn a_box_far_beside_the_view_is_not_seen() {
        assert!(!seen(&camera(), Vec3::new(100.0 + 2000.0, 60.0, 0.0)));
    }

    #[test]
    fn a_box_behind_the_eye_is_not_seen() {
        let camera = camera();
        let behind = camera.eye() + (camera.eye() - camera.target).normalize() * 100.0;
        assert!(!seen(&camera, behind));
    }

    #[test]
    fn a_box_reaching_out_of_the_view_is_seen() {
        let from = Vec3::new(100.0, 60.0, 0.0);
        let reaching = cuboid(from, from + Vec3::new(2000.0, 1.0, 1.0))
            .aabb()
            .expect("a box has a box");
        assert!(!out_of_view(camera().view_projection(1.0), &reaching));
    }

    #[test]
    fn a_box_round_the_eye_is_seen() {
        let camera = camera();
        assert!(seen(&camera, camera.eye()));
    }

    #[test]
    fn without_perspective_a_box_beside_the_view_is_not_seen_and_one_behind_it_is() {
        let camera = OrbitCamera {
            orthographic: true,
            ..camera()
        };
        assert!(!seen(&camera, Vec3::new(100.0 + 2000.0, 60.0, 0.0)));
        let behind = camera.eye() + (camera.eye() - camera.target).normalize() * 100.0;
        assert!(
            seen(&camera, behind),
            "the near plane stands behind the eye"
        );
    }
}
