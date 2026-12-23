use super::*;
use core_geometry::{Transform, Vec3, cuboid};

/// Where `moving` go among `standing`, indices counted in `moving`.
fn place_among(
    standing: &[Footprint],
    moving: &[Footprint],
    settings: &ArrangeSettings,
) -> Arranged {
    let all: Vec<Footprint> = standing.iter().chain(moving).cloned().collect();
    let first = standing.len();
    let mut placed = place(
        &all,
        &(first..all.len()).collect::<Vec<_>>(),
        plate(),
        settings,
    );
    for one in &mut placed.placed {
        one.index -= first;
    }
    for index in &mut placed.left_out {
        *index -= first;
    }
    for one in &mut placed.aside {
        one.index -= first;
    }
    placed
}

/// A box `size` mm across with its near low corner at `(x, y)` on the plate.
fn box_at(x: Scalar, y: Scalar, size: Scalar) -> Footprint {
    let mesh = cuboid(Vec3::ZERO, Vec3::new(size, size, 10.0));
    let placed = Transform::from_translation(Vec3::new(x, y, 0.0));
    Footprint::of(&mesh, placed, 1.0).expect("a box has a footprint")
}

fn plate() -> PlateArea {
    PlateArea::whole(Vec2::new(150.0, 80.0))
}

#[test]
fn a_model_clear_where_it_stands_stays() {
    let placed = place_among(
        &[box_at(10.0, 10.0, 20.0)],
        &[box_at(100.0, 40.0, 10.0)],
        &ArrangeSettings::default(),
    );
    assert_eq!(placed.placed.len(), 1);
    assert_eq!(
        placed.placed[0].offset_mm,
        Vec2::ZERO,
        "nothing is in its way"
    );
}

#[test]
fn a_model_on_another_moves_to_the_nearest_free_place() {
    let placed = place_among(
        &[box_at(40.0, 40.0, 20.0)],
        &[box_at(45.0, 45.0, 10.0)],
        &ArrangeSettings::default(),
    );
    let offset = placed.placed[0].offset_mm;
    let (min, max) = (Vec2::splat(45.0) + offset, Vec2::splat(55.0) + offset);
    let clear = min.x >= 63.0 || max.x <= 37.0 || min.y >= 63.0 || max.y <= 37.0;
    assert!(clear, "3 mm off the 40..60 mm box, got {min}..{max}");
    // Out past either side is 18 mm, the nearest way out; a cell more for rounding.
    assert!(
        offset.length() <= 19.0,
        "the nearest free place, moved {offset}"
    );
}

#[test]
fn a_model_past_the_plate_comes_back_inside_its_margin() {
    let placed = place_among(
        &[],
        &[box_at(145.0, 30.0, 20.0)],
        &ArrangeSettings::default(),
    );
    let max_x = 165.0 + placed.placed[0].offset_mm.x;
    assert!(
        (max_x - 148.0).abs() <= 1.0,
        "the 150 mm plate less its 2 mm margin, got {max_x}"
    );
}

#[test]
fn a_model_with_no_room_is_left_out_and_nothing_moves_for_it() {
    let standing = [box_at(2.0, 2.0, 76.0), box_at(80.0, 2.0, 68.0)];
    let placed = place_among(
        &standing,
        &[box_at(10.0, 10.0, 30.0)],
        &ArrangeSettings::default(),
    );
    assert_eq!(placed.left_out, vec![0], "the plate is full");
    assert!(placed.placed.is_empty());
}

#[test]
fn models_placed_together_keep_clear_of_one_another() {
    let heap = [box_at(60.0, 30.0, 20.0), box_at(60.0, 30.0, 20.0)];
    let placed = place_among(&[], &heap, &ArrangeSettings::default());
    let [a, b] = [placed.placed[0].offset_mm, placed.placed[1].offset_mm];
    let apart = (a - b).abs();
    assert!(
        apart.x >= 23.0 - 1e-3 || apart.y >= 23.0 - 1e-3,
        "20 mm boxes 3 mm apart, got {apart}"
    );
}

#[test]
fn of_a_meeting_the_smaller_moves_and_whatever_is_astray() {
    let covers = [400.0, 100.0, 900.0, 50.0];
    assert_eq!(in_the_way(&covers, &[2], &[[0, 1], [2, 3]]), vec![1, 2]);
}

#[test]
fn a_model_too_wide_for_the_margin_stands_flush() {
    let placed = place_among(&[], &[box_at(0.0, 0.0, 78.0)], &ArrangeSettings::default());
    assert!(
        placed.left_out.is_empty(),
        "78 mm fits the 80 mm plate with no margin"
    );
}

#[test]
fn a_model_clear_in_the_margin_stays_there() {
    let placed = place_among(&[], &[box_at(0.5, 0.5, 10.0)], &ArrangeSettings::default());
    assert_eq!(
        placed.placed[0].offset_mm,
        Vec2::ZERO,
        "it is on the plate and in nobody's way"
    );
}

#[test]
fn one_with_no_room_is_set_aside_clear_of_what_was_set_aside_before() {
    let standing = [
        box_at(2.0, 2.0, 76.0),
        box_at(80.0, 2.0, 68.0),
        box_at(153.0, 2.0, 20.0),
    ];
    let placed = place_among(
        &standing,
        &[box_at(10.0, 10.0, 30.0)],
        &ArrangeSettings::default(),
    );
    assert_eq!(placed.left_out, vec![0], "the plate is full");
    let aside = placed.aside.first().expect("set aside past the plate");
    let min = Vec2::splat(10.0) + aside.offset_mm;
    let clear = min.x >= 176.0 || min.y >= 25.0;
    assert!(
        min.x >= 153.0 && clear,
        "past the plate, clear of the box aside, got {min}"
    );
}

#[test]
fn copies_past_what_the_plate_holds_are_left_out_whatever_their_number() {
    let one = box_at(0.0, 0.0, 30.0);
    let copies = vec![one; 400];
    let placed = place_among(&[], &copies, &ArrangeSettings::default());
    // 150 x 80 mm holds 4 x 2 boxes of 30 mm with the clearance and the margin round them.
    assert_eq!(placed.placed.len(), 8, "{:?}", placed.placed);
    assert_eq!(placed.left_out.len(), 392);
}

#[test]
fn a_smaller_model_still_finds_room_where_a_larger_one_found_none() {
    let placed = place_among(
        &[box_at(0.0, 0.0, 75.0)],
        &[box_at(0.0, 0.0, 78.0), box_at(0.0, 0.0, 10.0)],
        &ArrangeSettings::default(),
    );
    assert_eq!(placed.left_out, [0]);
    assert_eq!(placed.placed.len(), 1);
}

/// The search as it is meant, every ring whole and nothing remembered.
fn nearest_by_every_cell(
    plate: &Occupied,
    part: &Footprint,
    grid: &Grid,
    wanted: (isize, isize),
) -> Option<isize> {
    let (low, high) = grid.corners_for(part, 0)?;
    let start = (wanted.0.clamp(low.0, high.0), wanted.1.clamp(low.1, high.1));
    (low.0..=high.0)
        .flat_map(|x| (low.1..=high.1).map(move |y| (x, y)))
        .filter(|at| !plate.hits(part, at.0, at.1))
        .map(|at| (at.0 - start.0).pow(2) + (at.1 - start.1).pow(2))
        .min()
}

#[test]
fn what_is_remembered_between_copies_never_hides_a_nearer_place() {
    for area in [plate(), PlateArea::whole(Vec2::new(300.0, 26.0))] {
        copies_go_nearest(area);
    }
}

fn copies_go_nearest(area: PlateArea) {
    let settings = ArrangeSettings::default();
    let grid = Grid::over(area, &settings).expect("the plate has cells");
    let mut laid = grid.occupied();
    let mut searched = Searched::default();
    let shape = box_at(0.0, 0.0, 9.0);
    for turn in 0..60 {
        let wanted = [(20, 20), (90, 40), (149, 5)][turn % 3];
        let nearest = nearest_by_every_cell(&laid, &shape, &grid, wanted);
        let found = nearest_free(&laid, &shape, &grid, (wanted, 0), &mut searched);
        let (low, high) = grid.corners_for(&shape, 0).expect("it fits the plate");
        let start = (wanted.0.clamp(low.0, high.0), wanted.1.clamp(low.1, high.1));
        let away = found.map(|at| (at.0 - start.0).pow(2) + (at.1 - start.1).pow(2));
        assert_eq!(away, nearest, "copy {turn} from {wanted:?}");
        if let Some(at) = found {
            grid.paint(&mut laid, &shape, at);
        }
    }
}

#[test]
fn a_model_far_off_the_plate_does_not_widen_the_cells_worked_in() {
    let grid = Grid::over(plate(), &ArrangeSettings::default()).expect("a plate has cells");
    assert!(
        grid.size.0 < 200 && grid.size.1 < 200,
        "a 150 by 80 mm plate and its border are not {:?} cells",
        grid.size
    );
    let placed = place_among(
        &[box_at(99_000.0, 99_000.0, 20.0), box_at(40.0, 40.0, 20.0)],
        &[box_at(45.0, 45.0, 10.0)],
        &ArrangeSettings::default(),
    );
    let near = place_among(
        &[box_at(40.0, 40.0, 20.0)],
        &[box_at(45.0, 45.0, 10.0)],
        &ArrangeSettings::default(),
    );
    assert_eq!(placed.placed, near.placed, "it is in nobody's way");
}

#[test]
fn a_model_hanging_off_the_low_corner_still_takes_the_cells_it_covers() {
    let settings = ArrangeSettings::default();
    let hanging = box_at(-70.0, -70.0, 100.0);
    let placed = place_among(&[hanging], &[box_at(5.0, 5.0, 10.0)], &settings);
    let to = Vec2::splat(5.0) + placed.placed[0].offset_mm;
    let clear_mm = (to.x - 30.0).max(to.y - 30.0);
    assert!(
        clear_mm >= settings.clearance_mm - 1e-3,
        "it went to {to}, {clear_mm} mm clear of a box reaching 30 mm in"
    );
}
