//! The Array button: copies of a model in a grid over the middle of the plate (ADR 0486).

use core_document::standing_rect;
use core_geometry::{Scalar, Vec2, Vec3};

use super::{clearance_mm, make_room_for, standing_of};
use crate::plate::BuildPlate;
use crate::scene::{ObjectId, Scene};

/// Lays `columns` by `rows` cells of model `id` with its supports, the model in the first: over
/// the middle of a plate it stands on alone, spread evenly where they fit, else from where it
/// stands. A copy with no room on the plate is set aside past it, never onto another model.
pub fn lay_out_array(
    scene: &mut Scene,
    plate: &BuildPlate,
    id: ObjectId,
    (columns, rows): (usize, usize),
) -> Vec<ObjectId> {
    let Some(rect) = scene
        .get(id)
        .and_then(|object| standing_rect(&standing_of(object)))
    else {
        return Vec::new();
    };
    let counts = Vec2::new(columns.max(1) as Scalar, rows.max(1) as Scalar);
    let size = rect.max - rect.min;
    let (low, high) = plate.usable_area();
    let room = high - low;
    let gap = ((room - counts * size) / (counts + 1.0)).max(Vec2::splat(clearance_mm()));
    let step = size + gap;
    let span = counts * size + (counts - 1.0) * gap;
    let alone = scene.printable(scene.active_plate()).count() == 1;
    if alone && let Some(object) = scene.get_mut(id) {
        // A grid wider than the plate starts at its near edge, so the cells past it are the last.
        let start = ((low + high) / 2.0 - span / 2.0).max(low);
        object.transform.translation += (start - rect.min).extend(0.0);
    }
    let mut copies = Vec::new();
    for row in 0..rows.max(1) {
        for column in (0..columns.max(1)).skip(usize::from(row == 0)) {
            let offset = Vec3::new(step.x * column as Scalar, step.y * row as Scalar, 0.0);
            copies.extend(scene.duplicate(id, offset));
        }
    }
    make_room_for(scene, plate, &copies, clearance_mm());
    copies
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::fixtures::scene_of_boxes;
    use core_geometry::Aabb;

    fn plate() -> BuildPlate {
        BuildPlate {
            x_mm: 150.0,
            y_mm: 80.0,
            ..BuildPlate::default()
        }
    }

    fn bounds(scene: &Scene) -> Vec<Aabb> {
        (scene.objects().iter())
            .filter_map(|object| object.world_bounds())
            .collect()
    }

    #[test]
    fn a_grid_that_fits_is_spread_evenly_over_the_middle_of_the_plate() {
        // Three 20 mm boxes across 150 mm leave 90 mm: four gaps of 22.5 mm.
        let mut scene =
            scene_of_boxes(&[(Vec3::new(100.0, 50.0, 0.0), Vec3::new(120.0, 70.0, 10.0))]);
        let id = scene.objects()[0].id;
        let copies = lay_out_array(&mut scene, &plate(), id, (3, 1));
        assert_eq!(copies.len(), 2, "three cells, one of them the model");
        let xs: Vec<Scalar> = bounds(&scene).iter().map(|one| one.mins.x).collect();
        for (got, want) in xs.iter().zip([22.5, 65.0, 107.5]) {
            assert!(
                (got - want).abs() < 1e-3,
                "cells at 22.5, 65 and 107.5 mm, got {xs:?}"
            );
        }
        let y = bounds(&scene)[0].mins.y;
        assert!(
            (y - 30.0).abs() < 1e-3,
            "one row in the middle of 80 mm, got {y}"
        );
    }

    fn overlap(a: &Aabb, b: &Aabb) -> bool {
        a.mins.x < b.maxs.x && b.mins.x < a.maxs.x && a.mins.y < b.maxs.y && b.mins.y < a.maxs.y
    }

    fn on_the_plate(one: &Aabb) -> bool {
        one.mins.x >= -1e-3 && one.maxs.x <= 150.0 + 1e-3 && one.maxs.y <= 80.0 + 1e-3
    }

    fn none_meet(all: &[Aabb]) {
        for (index, one) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert!(!overlap(one, other), "{one:?} meets {other:?}");
            }
        }
    }

    #[test]
    fn cells_with_no_room_on_the_plate_are_set_aside_past_it() {
        // Five 40 mm boxes 3 mm apart need 212 mm of a 150 mm plate: three fit.
        let mut scene = scene_of_boxes(&[(Vec3::new(0.0, 0.0, 0.0), Vec3::new(40.0, 40.0, 10.0))]);
        let id = scene.objects()[0].id;
        lay_out_array(&mut scene, &plate(), id, (5, 1));
        let all = bounds(&scene);
        assert_eq!(all.len(), 5, "every cell is made");
        let on = all.iter().filter(|one| on_the_plate(one)).count();
        assert_eq!(on, 3, "three fit, got {all:?}");
        for one in &all {
            assert!(
                one.mins.x >= 150.0 || on_the_plate(one),
                "each is on the plate or past its right edge, got {one:?}"
            );
        }
        none_meet(&all);
    }

    #[test]
    fn a_second_grid_never_lands_on_the_first() {
        let mut scene = scene_of_boxes(&[(Vec3::new(0.0, 0.0, 0.0), Vec3::new(20.0, 20.0, 10.0))]);
        let id = scene.objects()[0].id;
        lay_out_array(&mut scene, &plate(), id, (5, 2));
        lay_out_array(&mut scene, &plate(), id, (5, 2));
        let all = bounds(&scene);
        assert_eq!(all.len(), 19, "ten cells, then nine more");
        none_meet(&all);
    }
}
