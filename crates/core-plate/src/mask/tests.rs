use super::*;
use core_geometry::Vec3;

/// Axis-aligned box, twelve triangles, spanning 0..size on every axis.
fn cuboid(size: Vec3) -> Mesh {
    core_geometry::cuboid(Vec3::ZERO, size)
}

#[test]
fn a_box_covers_every_cell_of_its_own_footprint() {
    let footprint = Footprint::of(
        &cuboid(Vec3::new(10.0, 6.0, 4.0)),
        Transform::default(),
        1.0,
    )
    .expect("a box has a footprint");

    assert_eq!((footprint.mask.width(), footprint.mask.height()), (10, 6));
    assert_eq!(footprint.area_cells(), 60, "the whole 10 by 6 rectangle");
    assert_eq!(footprint.corner_mm, Vec2::ZERO);
}

#[test]
fn a_standing_footprint_keeps_the_model_and_its_supports_apart() {
    let model = cuboid(Vec3::splat(4.0));
    let pad = Transform::from_translation(Vec3::new(-6.0, 0.0, 0.0));
    let footprint = Footprint::standing(
        (&model, Transform::default()),
        &[(&cuboid(Vec3::splat(2.0)), pad)],
        1.0,
    )
    .expect("two boxes have a footprint");
    let supports = footprint.supports.as_ref().expect("the pad is a support");

    assert_eq!(
        footprint.corner_mm,
        Vec2::new(-6.0, 0.0),
        "from the pad's corner"
    );
    assert_eq!(footprint.mask.width(), 10, "-6 mm to 4 mm");
    assert!(
        supports.get(1, 1) && !footprint.mask.get(1, 1),
        "the pad is a support"
    );
    assert!(
        footprint.mask.get(8, 3) && !supports.get(8, 3),
        "the model is the body"
    );
    assert!(
        !footprint.mask.get(4, 3) && !supports.get(4, 3),
        "the gap between them, -2 to -1 mm and over the pad's height, is left free"
    );
    assert_eq!(
        footprint.area_cells(),
        footprint.mask.count() + supports.count(),
        "both, apart, each counted once"
    );
}

#[test]
fn a_footprint_follows_the_placement() {
    let placed = Transform::from_translation(Vec3::new(20.0, 5.0, 0.0));
    let footprint =
        Footprint::of(&cuboid(Vec3::splat(4.0)), placed, 1.0).expect("a box has a footprint");
    assert_eq!(footprint.corner_mm, Vec2::new(20.0, 5.0));
}

#[test]
fn a_sliver_thinner_than_a_cell_still_marks_cells() {
    // A triangle 20 mm long and 0.05 mm wide: no cell centre falls inside it.
    let mesh = Mesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(20.0, 0.05, 0.0),
            Vec3::new(20.0, 0.0, 0.0),
        ],
        vec![[0, 1, 2]],
    );
    let footprint =
        Footprint::of(&mesh, Transform::default(), 1.0).expect("a sliver has a footprint");
    assert!(
        footprint.area_cells() >= 20,
        "the edges are walked, got {} cells",
        footprint.area_cells()
    );
}

#[test]
fn a_quarter_turn_stands_a_wide_footprint_on_end_about_its_middle() {
    let footprint = Footprint::of(
        &cuboid(Vec3::new(10.0, 4.0, 2.0)),
        Transform::default(),
        1.0,
    )
    .expect("a box has a footprint");
    let turned = footprint.quarter_turned();
    assert_eq!((turned.mask.width(), turned.mask.height()), (4, 10));
    assert_eq!(
        turned.middle_mm(),
        footprint.middle_mm(),
        "turned about its middle"
    );
    assert_eq!(
        turned.corner_mm,
        Vec2::new(3.0, -3.0),
        "middle (5, 2) less (2, 5)"
    );
    assert_eq!(turned.area_cells(), footprint.area_cells());
}

#[test]
fn growing_a_mask_reaches_out_by_the_cells_asked_for() {
    let mut mask = Mask::empty(1, 1);
    mask.set(0, 0);
    let grown = mask.grown(2);

    // The gap reaches outside the part: a single cell grown by two is a 5 by 5 block,
    // and the corner it is painted at moves back by the same two.
    assert_eq!((grown.width(), grown.height()), (5, 5));
    assert_eq!(grown.count(), 25);
}

#[test]
fn a_mask_grown_over_word_boundaries_covers_the_cells_near_one_set() {
    const CELLS: usize = 5;
    let set = [(0, 0), (62, 1), (63, 3), (64, 3), (129, 6)];
    let mut mask = Mask::empty(130, 7);
    for (x, y) in set {
        mask.set(x, y);
    }
    let grown = mask.grown(CELLS);

    for y in 0..grown.height() {
        for x in 0..grown.width() {
            let near = (set.iter()).any(|(at_x, at_y)| {
                (x.abs_diff(at_x + CELLS)).max(y.abs_diff(at_y + CELLS)) <= CELLS
            });
            assert_eq!(grown.get(x, y), near, "cell ({x}, {y})");
        }
    }
}

#[test]
fn a_mask_hits_what_was_painted_where_it_would_go() {
    let mut plate = Mask::empty(200, 4);
    let mut part = Mask::empty(2, 2);
    part.set(0, 0);
    part.set(1, 1);

    // Painted across a word boundary, to catch a shift that loses the carry.
    part.paint(&mut plate, 63, 0);
    assert!(plate.get(63, 0) && plate.get(64, 1));

    assert!(part.hits(&plate, 63, 0));
    assert!(!part.hits(&plate, 100, 0), "nothing is painted out there");
    assert!(
        part.hits(&plate, 199, 0),
        "a part hanging off the edge does not fit"
    );
}

#[test]
fn a_model_wider_than_any_plate_covers_the_most_cells_there_are() {
    let huge = cuboid(Vec3::new(1e9, 100.0, 1.0));
    let footprint = Footprint::of(&huge, Transform::default(), 1.0).expect("a box has a footprint");
    assert_eq!(
        (footprint.mask.width(), footprint.mask.height()),
        (MOST_ACROSS, 100)
    );
    assert_eq!(
        footprint.area_cells(),
        MOST_ACROSS * 100,
        "every one of them"
    );
}

#[test]
fn a_full_mask_sets_its_own_cells_and_no_more() {
    for width in [1, 63, 64, 65, 130] {
        assert_eq!(Mask::full(width, 3).count(), width * 3, "{width} wide");
    }
}

#[test]
fn a_mask_less_its_corner_keeps_every_other_cell_where_it_was() {
    let mut mask = Mask::empty(200, 5);
    for (x, y) in [(0, 0), (69, 3), (70, 3), (133, 4), (134, 4), (199, 4)] {
        mask.set(x, y);
    }
    for (cut_x, cut_y) in [(0, 0), (64, 2), (70, 3), (199, 4), (300, 9)] {
        let left = mask.clone().without_corner((cut_x, cut_y));
        for (x, y) in (0..5).flat_map(|y| (0..200).map(move |x| (x, y))) {
            assert_eq!(
                left.get(x, y),
                mask.get(x + cut_x, y + cut_y),
                "cell ({x}, {y}) less ({cut_x}, {cut_y})"
            );
        }
    }
}
