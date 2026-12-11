use std::sync::Arc;

use core_geometry::{Mesh, Plane, Transform, Vec2, Vec3, cut, placed_aabb, transform_mesh};
use core_thumbnail::{Part, Thumbnail, ThumbnailSettings, render};

use crate::bake::parts;
use crate::plate::Model;

/// The picture of the plate the file carries: only what stands over the panel, `panel_mm`
/// from the plate's origin, cut at its edge as the layers are; `None` when nothing does.
pub(crate) fn thumbnail(models: &[Model], panel_mm: Vec2) -> Option<Thumbnail> {
    let printed: Vec<_> = parts(models)
        .into_iter()
        .filter_map(|(mesh, transform, look)| {
            let (mesh, transform) = over_panel(mesh, transform, panel_mm)?;
            Some((mesh, transform, look))
        })
        .collect();
    let parts: Vec<Part<'_>> = printed
        .iter()
        .map(|(mesh, transform, look)| Part {
            mesh,
            transform: *transform,
            look: *look,
        })
        .collect();
    (!parts.is_empty()).then(|| render(&parts, &ThumbnailSettings::default()))
}

/// What of `mesh` placed by `transform` stands over the panel: itself when wholly over it,
/// cut at the edges it crosses and placed already, or `None` when wholly past them.
fn over_panel(
    mesh: Arc<Mesh>,
    transform: Transform,
    panel_mm: Vec2,
) -> Option<(Arc<Mesh>, Transform)> {
    let bounds = placed_aabb(&mesh, transform)?;
    let (low, high) = (bounds.mins.truncate(), bounds.maxs.truncate());
    if high.x <= 0.0 || high.y <= 0.0 || low.x >= panel_mm.x || low.y >= panel_mm.y {
        return None;
    }
    let crossed = crossed_edges(low, high, panel_mm);
    if crossed.is_empty() {
        return Some((mesh, transform));
    }
    let mut placed = transform_mesh(&mesh, transform);
    for (plane, keep_above) in crossed {
        let halves = cut(&placed, plane);
        placed = if keep_above {
            halves.above
        } else {
            halves.below
        };
    }
    (!placed.faces.is_empty()).then(|| (Arc::new(placed), Transform::default()))
}

/// The panel's edges a part spanning `low` to `high` crosses, each with whether the part
/// keeps the side its normal points to.
fn crossed_edges(low: Vec2, high: Vec2, panel_mm: Vec2) -> Vec<(Plane, bool)> {
    [
        (Vec3::X, 0.0, low.x < 0.0, true),
        (Vec3::Y, 0.0, low.y < 0.0, true),
        (Vec3::X, panel_mm.x, high.x > panel_mm.x, false),
        (Vec3::Y, panel_mm.y, high.y > panel_mm.y, false),
    ]
    .into_iter()
    .filter(|&(_, _, crosses, _)| crosses)
    .map(|(normal, at_mm, _, keep_above)| {
        let plane = Plane {
            point: normal * at_mm,
            normal,
        };
        (plane, keep_above)
    })
    .collect()
}

#[cfg(test)]
mod tests {
    use core_geometry::cuboid;

    use super::*;

    const PANEL_MM: Vec2 = Vec2::new(20.0, 10.0);

    fn model(low: Vec3, high: Vec3) -> Model {
        Model::placed(Arc::new(cuboid(low, high)), Transform::default())
    }

    fn picture(models: &[Model]) -> Thumbnail {
        thumbnail(models, PANEL_MM).expect("a model stands over the panel")
    }

    #[test]
    fn a_model_past_the_panel_is_left_out_of_the_picture() {
        let inside = model(Vec3::new(2.0, 2.0, 0.0), Vec3::new(6.0, 6.0, 4.0));
        let past = model(Vec3::new(25.0, 2.0, 0.0), Vec3::new(29.0, 6.0, 4.0));

        assert_eq!(
            picture(&[inside.clone(), past]),
            picture(&[inside]),
            "a model wholly past the panel's 20 mm edge prints nothing, so draws nothing"
        );
    }

    #[test]
    fn a_plate_with_every_model_past_the_panel_has_no_picture() {
        let past = model(Vec3::new(-9.0, 2.0, 0.0), Vec3::new(-5.0, 6.0, 4.0));

        assert!(thumbnail(&[past], PANEL_MM).is_none());
    }

    #[test]
    fn a_model_across_the_edge_is_drawn_cut_at_it() {
        let across = model(Vec3::new(14.0, 2.0, 0.0), Vec3::new(26.0, 6.0, 4.0));
        let printed = model(Vec3::new(14.0, 2.0, 0.0), Vec3::new(20.0, 6.0, 4.0));

        assert_eq!(
            picture(&[across]),
            picture(&[printed]),
            "a 12 mm box over the 20 mm edge prints as the 6 mm inside it"
        );
    }

    #[test]
    fn a_model_over_the_panel_is_kept_as_it_stands() {
        let mesh = Arc::new(cuboid(Vec3::ZERO, Vec3::ONE));
        let transform = Transform::from_translation(Vec3::new(3.0, 3.0, 0.0));

        let (kept, placed) =
            over_panel(Arc::clone(&mesh), transform, PANEL_MM).expect("it stands over the panel");

        assert!(
            Arc::ptr_eq(&kept, &mesh),
            "a part wholly over the panel is not copied"
        );
        assert_eq!(placed, transform);
    }
}
