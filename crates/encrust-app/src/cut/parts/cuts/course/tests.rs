use super::*;

fn at(x: f32, y: f32) -> Vec3 {
    Vec3::new(x, y, 0.0)
}

/// A square 4 mm a side from the origin, a point every 1 mm, moved by its corners.
fn square() -> Course {
    let corners = [at(0.0, 0.0), at(4.0, 0.0), at(4.0, 4.0), at(0.0, 4.0)];
    let line: Vec<Vec3> = (0..16)
        .map(|step| {
            let (from, to) = (corners[step / 4], corners[(step / 4 + 1) % 4]);
            from.lerp(to, (step % 4) as f32 / 4.0)
        })
        .collect();
    Course::along(&line, &[0, 4, 8, 12], true)
}

/// `course` with every run walked as it passes through.
fn walked(mut course: Course) -> Course {
    for through in course.unwalked().collect::<Vec<_>>() {
        course.take_walk(&through, &through);
    }
    course
}

#[test]
fn a_found_line_runs_through_every_point_of_it_and_is_moved_by_its_handles() {
    let course = square();
    assert_eq!(
        course.points(),
        [at(0.0, 0.0), at(4.0, 0.0), at(4.0, 4.0), at(0.0, 4.0)]
    );
    assert_eq!(
        course.line().len(),
        16,
        "every point of the border before it is walked"
    );
    assert_eq!(
        course.pieces().count(),
        16,
        "closed round to its first point"
    );
    let through: Vec<Vec<Vec3>> = course.unwalked().collect();
    assert_eq!(through.len(), 4, "a walk a side");
    assert_eq!(
        through[3],
        [
            at(0.0, 4.0),
            at(0.0, 3.0),
            at(0.0, 2.0),
            at(0.0, 1.0),
            at(0.0, 0.0)
        ],
        "the last side round to the first point"
    );
    assert!(walked(course).is_walked());
}

#[test]
fn a_moved_point_walks_only_the_two_runs_beside_it_again_straight() {
    let mut course = walked(square());
    course.move_point(0, at(-1.0, -1.0));

    let unwalked: Vec<Vec<Vec3>> = course.unwalked().collect();
    assert_eq!(
        unwalked,
        [
            vec![at(-1.0, -1.0), at(4.0, 0.0)],
            vec![at(0.0, 4.0), at(-1.0, -1.0)]
        ],
        "the first run, and the closing one"
    );
    assert_eq!(
        course.line().len(),
        2 + 8,
        "straight beside the moved point, as found elsewhere"
    );

    let way = [at(-1.0, -1.0), at(1.5, -0.5), at(4.0, 0.0)];
    course.take_walk(&unwalked[0], &way);
    assert_eq!(
        course.line()[..2],
        way[..2],
        "walked, its end the next run's start"
    );
    assert!(!course.is_walked(), "the closing run waits");
}

#[test]
fn a_point_put_down_splits_the_run_it_lands_on_and_the_line_stays() {
    for course in [square(), walked(square())] {
        let mut course = course;
        let line = course.line().to_vec();
        let was_walked = course.is_walked();
        course.insert_point(5, at(4.0, 1.5));

        assert_eq!(course.points()[2], at(4.0, 1.5));
        assert_eq!(course.is_walked(), was_walked, "nothing more to walk");
        let mut expected = line.clone();
        expected.insert(6, at(4.0, 1.5));
        assert_eq!(course.line(), expected);
    }
}

#[test]
fn a_point_taken_away_walks_its_neighbours_together_again() {
    let mut course = walked(square());
    course.remove_point(0);

    assert_eq!(course.points().len(), 3);
    let unwalked: Vec<Vec<Vec3>> = course.unwalked().collect();
    assert_eq!(unwalked, [vec![at(0.0, 4.0), at(4.0, 0.0)]]);
}

#[test]
fn an_open_line_neither_closes_nor_runs_past_its_ends() {
    let mut course = Course::new(vec![at(0.0, 0.0), at(2.0, 0.0), at(4.0, 0.0)], false);
    assert_eq!(course.pieces().count(), 2);
    course.remove_point(2);
    assert_eq!(course.line(), [at(0.0, 0.0), at(2.0, 0.0)]);
    course = walked(course);
    course.move_point(0, at(0.0, 1.0));
    assert_eq!(course.unwalked().count(), 1);
}

#[test]
fn handles_out_of_order_move_it_by_every_point_and_keep_the_line() {
    let line = [at(0.0, 0.0), at(1.0, 0.0), at(1.0, 1.0)];
    let course = Course::along(&line, &[2, 0], true);
    assert_eq!(course.points(), line);
    assert_eq!(course.line(), line);
}

/// `course` with every run walked by a way twice as dense as it passes through.
fn walked_densely(mut course: Course) -> Course {
    for through in course.unwalked().collect::<Vec<_>>() {
        let way: Vec<Vec3> = (through.windows(2))
            .flat_map(|pair| [pair[0], pair[0].lerp(pair[1], 0.5)])
            .chain(through.last().copied())
            .collect();
        course.take_walk(&through, &way);
    }
    course
}

#[test]
fn a_cut_runs_through_the_found_points_not_the_walk_drawn() {
    let found = square();
    let course = walked_densely(found.clone());
    assert_eq!(course.line().len(), 32, "the walk drawn is twice as dense");
    assert_eq!(
        course.cut_through(),
        found.line(),
        "the cut walks the border it was found on itself"
    );

    let mut open = walked_densely(Course::new(vec![at(0.0, 0.0), at(2.0, 0.0)], false));
    assert_eq!(open.cut_through(), [at(0.0, 0.0), at(2.0, 0.0)]);
    open.move_point(1, at(3.0, 0.0));
    assert_eq!(open.cut_through(), [at(0.0, 0.0), at(3.0, 0.0)]);
}

#[test]
fn a_point_put_down_on_a_walked_run_splits_what_the_cut_runs_through() {
    let mut course = walked_densely(square());
    let piece = (course.pieces())
        .position(|[from, _]| from == at(4.0, 1.0))
        .expect("the walk passes 1 mm along the second side");
    course.insert_point(piece, at(4.0, 1.25));

    let mut expected = square().line().to_vec();
    expected.insert(6, at(4.0, 1.25));
    assert_eq!(course.cut_through(), expected);
}
