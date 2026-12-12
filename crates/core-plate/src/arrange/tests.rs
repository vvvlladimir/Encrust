use super::*;
use core_geometry::{Mesh, Transform, Vec3};

/// Axis-aligned box, twelve triangles, spanning 0..size on every axis.
fn cuboid(size: Vec3) -> Mesh {
    core_geometry::cuboid(Vec3::ZERO, size)
}

/// `count` identical boxes, all stacked at the origin, which is the worst plate the
/// arranger can be handed.
fn heap(count: usize, size: Vec3, cell_mm: Scalar) -> Vec<Footprint> {
    let mesh = cuboid(size);
    (0..count)
        .map(|_| {
            Footprint::of(&mesh, Transform::default(), cell_mm).expect("a box has a footprint")
        })
        .collect()
}

/// Where a footprint ends up, as the rectangle it then covers in millimetres.
fn rect(footprint: &Footprint, offset: Vec2) -> (Vec2, Vec2) {
    let min = footprint.corner_mm + offset;
    let size = Vec2::new(
        footprint.mask.width() as Scalar * footprint.cell_mm,
        footprint.mask.height() as Scalar * footprint.cell_mm,
    );
    (min, min + size)
}

fn overlap(a: (Vec2, Vec2), b: (Vec2, Vec2)) -> bool {
    a.0.x < b.1.x && b.0.x < a.1.x && a.0.y < b.1.y && b.0.y < a.1.y
}

#[test]
fn six_copies_are_spread_over_the_plate_without_touching() {
    let footprints = heap(6, Vec3::new(20.0, 20.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &ArrangeSettings::default(),
    );

    assert_eq!(
        arranged.placed.len(),
        6,
        "six 20 mm boxes fit a 150 by 80 plate"
    );
    assert!(arranged.left_out.is_empty());

    for (first, placed) in arranged.placed.iter().enumerate() {
        let a = rect(&footprints[placed.index], placed.offset_mm);
        for other in &arranged.placed[first + 1..] {
            let b = rect(&footprints[other.index], other.offset_mm);
            assert!(!overlap(a, b), "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn everything_lands_inside_the_plate_and_its_margin() {
    let footprints = heap(4, Vec3::new(30.0, 25.0, 10.0), 1.0);
    let settings = ArrangeSettings::default();
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &settings,
    );

    for placed in &arranged.placed {
        let (min, max) = rect(&footprints[placed.index], placed.offset_mm);
        assert!(
            min.x >= settings.margin_mm - 1e-3 && min.y >= settings.margin_mm - 1e-3,
            "{min} is inside the margin"
        );
        assert!(
            max.x <= 150.0 - settings.margin_mm + 1.0 && max.y <= 80.0 - settings.margin_mm + 1.0,
            "{max} is inside the plate"
        );
    }
}

#[test]
fn the_clearance_is_kept_between_neighbours() {
    let settings = ArrangeSettings {
        clearance_mm: 5.0,
        ..ArrangeSettings::default()
    };
    let footprints = heap(2, Vec3::new(20.0, 20.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &settings,
    );
    assert_eq!(arranged.placed.len(), 2);

    let a = rect(&footprints[0], arranged.placed[0].offset_mm);
    let b = rect(&footprints[1], arranged.placed[1].offset_mm);
    let gap_x = (b.0.x - a.1.x).max(a.0.x - b.1.x);
    let gap_y = (b.0.y - a.1.y).max(a.0.y - b.1.y);
    assert!(
        gap_x.max(gap_y) >= settings.clearance_mm - 1e-3,
        "expected {} mm between them, got {}",
        settings.clearance_mm,
        gap_x.max(gap_y)
    );
}

#[test]
fn what_does_not_fit_is_named_rather_than_stacked() {
    let footprints = heap(3, Vec3::new(60.0, 60.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &ArrangeSettings::default(),
    );

    assert_eq!(
        arranged.placed.len(),
        2,
        "two 60 mm boxes fit across 150 mm"
    );
    assert_eq!(arranged.left_out.len(), 1);
}

#[test]
fn a_model_wider_than_the_plate_is_left_where_it_is() {
    let footprints = heap(1, Vec3::new(200.0, 20.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &ArrangeSettings::default(),
    );
    assert!(arranged.placed.is_empty());
    assert_eq!(arranged.left_out, vec![0]);
}

#[test]
fn a_part_wider_than_the_plate_is_left_out() {
    let footprints = heap(1, Vec3::splat(4.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(3.0, 3.0)),
        &ArrangeSettings::default(),
    );
    assert_eq!(arranged.left_out, vec![0]);
}

#[test]
fn a_single_model_lands_in_the_middle() {
    let footprints = heap(1, Vec3::new(20.0, 20.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(150.0, 80.0)),
        &ArrangeSettings::default(),
    );

    let (min, max) = rect(&footprints[0], arranged.placed[0].offset_mm);
    let centre = (min + max) / 2.0;
    assert!(
        (centre - Vec2::new(75.0, 40.0)).length() < 2.0,
        "expected the middle of the plate, got {centre}"
    );
}

#[test]
fn nothing_lands_in_a_printers_inset() {
    let footprints = heap(4, Vec3::new(20.0, 20.0, 10.0), 1.0);
    let settings = ArrangeSettings::default();
    let area = PlateArea {
        low_mm: Vec2::new(30.0, 5.0),
        high_mm: Vec2::new(150.0, 80.0),
    };
    let arranged = arrange(&footprints, area, &settings);

    assert_eq!(
        arranged.placed.len(),
        4,
        "four 20 mm boxes fit 120 by 75 mm"
    );
    for placed in &arranged.placed {
        let (min, _) = rect(&footprints[placed.index], placed.offset_mm);
        assert!(
            min.x >= 30.0 + settings.margin_mm - 1e-3 && min.y >= 5.0 + settings.margin_mm - 1e-3,
            "the area starts at (30, 5) mm and its margin is 2 mm, got {min}"
        );
    }
}

#[test]
fn a_part_too_wide_for_the_margin_is_packed_flush_rather_than_left_out() {
    let settings = ArrangeSettings::default();
    let footprints = heap(1, Vec3::new(40.0, 118.0, 10.0), settings.cell_mm);
    let area = PlateArea {
        low_mm: Vec2::ZERO,
        high_mm: Vec2::new(200.0, 120.0),
    };
    let arranged = arrange(&footprints, area, &settings);
    assert!(arranged.left_out.is_empty(), "118 mm goes across 120 mm");
}

#[test]
fn the_margin_is_kept_when_everything_fits_inside_it() {
    let settings = ArrangeSettings::default();
    let footprints = heap(1, Vec3::new(40.0, 40.0, 10.0), settings.cell_mm);
    let area = PlateArea {
        low_mm: Vec2::ZERO,
        high_mm: Vec2::new(200.0, 120.0),
    };
    let arranged = arrange(&footprints, area, &settings);
    let (min, _) = rect(&footprints[0], arranged.placed[0].offset_mm);
    assert!(
        min.min_element() >= settings.margin_mm - 1e-3,
        "stands at {min}"
    );
}

/// A 10 mm box standing in the middle of a 30 mm support pad, as a model on a wide raft.
fn on_raft(mesh: &Mesh, raft: &Mesh) -> Footprint {
    let middle = Transform::from_translation(Vec3::new(10.0, 10.0, 0.0));
    Footprint::standing((mesh, middle), &[(raft, Transform::default())], 1.0)
        .expect("a box on a raft has a footprint")
}

#[test]
fn supports_may_overlap_supports_but_never_a_model() {
    let (mesh, raft) = (
        cuboid(Vec3::new(10.0, 10.0, 10.0)),
        cuboid(Vec3::new(30.0, 30.0, 1.0)),
    );
    let footprints = [on_raft(&mesh, &raft), on_raft(&mesh, &raft)];
    let settings = ArrangeSettings {
        margin_mm: 0.0,
        ..ArrangeSettings::default()
    };

    // Rafts side by side take 63 mm; overlapping, each keeping 3 mm off the other's model,
    // they take 30 + 3 + 10 + 10 = 53 mm.
    let overlapping = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(54.0, 31.0)),
        &settings,
    );
    assert!(
        overlapping.left_out.is_empty(),
        "two rafts share a 54 mm plate"
    );
    let crowded = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(52.0, 31.0)),
        &settings,
    );
    assert_eq!(
        crowded.left_out.len(),
        1,
        "below 53 mm a raft would reach the other model"
    );
}

#[test]
fn a_block_that_fits_only_on_end_is_turned_a_quarter() {
    // 60 by 40 mm first; a 60 by 30 mm block beside it fits the 100 by 60 mm plate only
    // turned to 30 by 60.
    let footprints = [
        Footprint::of(
            &cuboid(Vec3::new(60.0, 40.0, 5.0)),
            Transform::default(),
            1.0,
        )
        .expect("a box has a footprint"),
        Footprint::of(
            &cuboid(Vec3::new(60.0, 30.0, 5.0)),
            Transform::default(),
            1.0,
        )
        .expect("a box has a footprint"),
    ];
    let settings = ArrangeSettings {
        clearance_mm: 0.0,
        margin_mm: 0.0,
        ..ArrangeSettings::default()
    };
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(100.0, 60.0)),
        &settings,
    );
    assert!(arranged.left_out.is_empty(), "both fit, one on end");
    let turned = arranged.placed[1].turn;
    let corner = turned
        .to_matrix()
        .transform_point3(Vec3::new(60.0, 0.0, 0.0))
        .truncate()
        + arranged.placed[1].offset_mm;
    assert!(
        (turned.rotation.angle_between(Quat::IDENTITY) - std::f32::consts::FRAC_PI_2).abs() < 1e-4,
        "turned a quarter, got {turned:?}"
    );
    assert!(
        corner.x >= -1e-3 && corner.x <= 100.0 + 1e-3 && corner.y >= -1e-3,
        "the turned block's corner lands on the plate, got {corner}"
    );
}

#[test]
fn eighteen_like_models_fill_a_plate_in_rows() {
    // 30 by 34.4 mm with 3 mm between and a 2 mm margin: six across 224 mm, three deep in 126.
    let footprints = heap(18, Vec3::new(30.0, 34.4, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(223.8, 126.4)),
        &ArrangeSettings::default(),
    );
    assert!(
        arranged.left_out.is_empty(),
        "all eighteen fit, left out {:?}",
        arranged.left_out
    );
}

#[test]
fn what_finds_no_room_is_set_aside_past_the_plate_clear_of_the_rest() {
    let footprints = heap(5, Vec3::new(40.0, 40.0, 10.0), 1.0);
    let arranged = arrange(
        &footprints,
        PlateArea::whole(Vec2::new(100.0, 50.0)),
        &ArrangeSettings::default(),
    );
    assert_eq!(arranged.placed.len(), 2, "two 40 mm boxes fit 100 by 50 mm");
    assert_eq!(arranged.aside.len(), 3, "the rest are set aside");
    let spots: Vec<_> = (arranged.placed.iter().chain(&arranged.aside))
        .map(|one| rect(&footprints[one.index], one.offset_mm))
        .collect();
    for one in &arranged.aside {
        let (min, _) = rect(&footprints[one.index], one.offset_mm);
        assert!(min.x >= 100.0, "past the right edge, got {min}");
    }
    for (index, a) in spots.iter().enumerate() {
        for b in &spots[index + 1..] {
            assert!(!overlap(*a, *b), "{a:?} overlaps {b:?}");
        }
    }
}

#[test]
fn a_plate_holds_its_models_as_they_stand_only_when_none_meets_or_leaves_it() {
    let mesh = cuboid(Vec3::new(30.0, 30.0, 5.0));
    let at = |x, y| {
        let placed = Transform::from_translation(Vec3::new(x, y, 0.0));
        Footprint::of(&mesh, placed, 1.0).expect("a box has a footprint")
    };
    let settings = ArrangeSettings::default();
    let plate = PlateArea::whole(Vec2::new(80.0, 40.0));
    let fits = |two: [Footprint; 2]| all_clear(&[&two[0], &two[1]], plate, &settings);
    assert!(fits([at(0.0, 0.0), at(40.0, 0.0)]));
    assert!(
        !fits([at(0.0, 0.0), at(31.0, 0.0)]),
        "1 mm apart is inside the 3 mm clearance"
    );
    assert!(
        !fits([at(0.0, 0.0), at(60.0, 0.0)]),
        "the second runs past the 80 mm plate"
    );
}

#[test]
fn a_part_square_across_is_still_tried_turned_where_only_that_fits() {
    let mut ell = cuboid(Vec3::new(30.0, 10.0, 5.0));
    ell.append(&cuboid(Vec3::new(10.0, 30.0, 5.0)));
    let ell = Footprint::of(&ell, Transform::default(), 1.0).expect("an L has a footprint");
    let mut plate = Occupied::empty(30, 30);
    for (x, y) in (0..8).flat_map(|x| (22..30).map(move |y| (x, y))) {
        plate.block(x, y);
    }
    let room = ((30, 30), 0);
    let (_, turns, at) =
        fit(&ell, &plate, room, ((0, 0), Packing::Pile)).expect("turned, the L clears the block");
    assert!(
        turns,
        "the L's upright arm meets the block, its notch turned to it does not"
    );
    assert_eq!(at, (0, 0));
    assert!(
        fit(&ell, &plate, room, ((0, 0), Packing::Rows)).is_none(),
        "rows never turn"
    );
}
