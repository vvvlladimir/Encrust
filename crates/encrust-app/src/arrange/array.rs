//! The Array button: copies of a model in a grid over the middle of the plate (ADR 0488).

use core_document::array_cells;
use core_geometry::Scalar;

use super::{make_room_at, standing_of};
use crate::plate::BuildPlate;
use crate::scene::{ObjectId, Scene};

/// Lays `columns` by `rows` cells of model `id` with its supports, the model in the first,
/// `clearance_mm` apart at least, as `Edit::Array` does (ADR 0488, 0489).
pub fn lay_out_array(
    scene: &mut Scene,
    plate: &BuildPlate,
    id: ObjectId,
    (grid, clearance_mm): ((usize, usize), Scalar),
) -> Vec<ObjectId> {
    let alone = scene.printable(scene.active_plate()).count() == 1;
    let Some(cells) = (scene.get(id)).and_then(|object| {
        array_cells(
            &standing_of(object),
            grid,
            plate.plate_area(),
            clearance_mm,
            alone,
        )
    }) else {
        return Vec::new();
    };
    if let Some(object) = scene.get_mut(id) {
        object.transform.translation += cells.first_mm.extend(0.0);
    }
    let copies: Vec<ObjectId> = (cells.copies_mm.iter())
        .filter_map(|by_mm| scene.duplicate(id, *by_mm))
        .collect();
    let _ = make_room_at(scene, plate, (&copies, None), clearance_mm);
    copies
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::fixtures::scene_of_boxes;
    use core_geometry::{Aabb, Vec3};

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
        let copies = lay_out_array(&mut scene, &plate(), id, ((3, 1), 3.0));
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
        lay_out_array(&mut scene, &plate(), id, ((5, 1), 3.0));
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
        lay_out_array(&mut scene, &plate(), id, ((5, 2), 3.0));
        lay_out_array(&mut scene, &plate(), id, ((5, 2), 3.0));
        let all = bounds(&scene);
        assert_eq!(all.len(), 19, "ten cells, then nine more");
        none_meet(&all);
    }
}
