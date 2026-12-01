use core_geometry::Vec3;
use core_volume::Cancel;

use super::*;
use crate::cut::parts::fixtures::{paintable, two_cubes};
use crate::job::level_of;

fn level(paintable: &Paintable, precision: PartsPrecision) -> Level {
    let Paintable {
        id, segmentation, ..
    } = paintable;
    level_of(*id, segmentation, precision, Cancel::never()).expect("nothing gives it up")
}

/// Two cubes painted at the middle precision: a part each, since a part is never two shells.
fn two_parts() -> Painting {
    let paintable = paintable(&two_cubes());
    let level = level(&paintable, PartsPrecision::Middle);
    Painting::new(paintable, level)
}

fn faces_of(painting: &Painting, label: u32) -> usize {
    painting
        .parts()
        .find(|(at, _)| *at == label)
        .map_or(0, |(_, facts)| facts.faces)
}

#[test]
fn two_cubes_apart_are_painted_a_part_each_the_size_of_a_cube() {
    let painting = two_parts();

    assert_eq!(painting.count(), 2, "one part a cube");
    for (label, facts) in painting.parts() {
        let size = facts.size_mm();
        assert!(
            (size - Vec3::splat(10.0)).abs().max_element() < 1e-4,
            "part {label} spans 10 × 10 × 10 mm, got {size}"
        );
        assert!(painting.patch(label).is_some(), "part {label} is drawn");
    }
}

#[test]
fn merged_parts_are_one_spanning_both() {
    let mut painting = two_parts();

    assert!(painting.merge(&[0, 1]));
    painting.refresh();

    assert_eq!(painting.count(), 1);
    let (_, facts) = painting.parts().next().expect("one part is left");
    assert_eq!(facts.faces, 24, "both cubes' twelve faces");
    assert!(
        (facts.size_mm().x - 30.0).abs() < 1e-4,
        "from 0 to 30 mm along X, got {}",
        facts.size_mm().x
    );
    let (segments, labels) = painting.segments();
    assert_eq!(
        (segments.count, labels.len()),
        (1, 1),
        "numbered from 0 for the loops"
    );
    assert!(segments.part_of_face.iter().all(|part| *part == 0));
}

#[test]
fn merging_a_part_into_itself_changes_nothing() {
    let mut painting = two_parts();
    let before = painting.painted();

    assert!(!painting.merge(&[1, 1]));
    assert!(!painting.merge(&[]));
    assert_eq!(
        painting.painted(),
        before,
        "nothing to find the loops of again"
    );
}

#[test]
fn the_brush_paints_the_faces_it_reaches_and_alt_gives_them_back_beside() {
    let mut painting = two_parts();
    let first = painting
        .part_at(Vec3::new(5.0, 5.0, 10.0))
        .expect("the first cube is painted");
    let second = painting
        .part_at(Vec3::new(25.0, 5.0, 10.0))
        .expect("so is the second");
    let corner = Vec3::new(30.0, 10.0, 10.0);

    assert!(painting.brush(corner, 1.0, first, false));
    painting.refresh();
    assert!(
        faces_of(&painting, first) > 12,
        "the first takes faces of the second"
    );

    assert!(painting.brush(corner, 1.0, first, true));
    painting.refresh();
    assert_eq!(
        (faces_of(&painting, first), faces_of(&painting, second)),
        (12, 12),
        "taken off, each face goes back to the part beside it"
    );
}

#[test]
fn painting_again_at_another_precision_forgets_what_was_merged() {
    let mut painting = two_parts();
    painting.merge(&[0, 1]);

    let low = level(&painting.paintable, PartsPrecision::Low);
    painting.repaint(low);

    assert_eq!(painting.count(), 2, "a part a cube again");
    assert_eq!(painting.precision(), PartsPrecision::Low);
    assert!(
        painting.level(PartsPrecision::Middle).is_some(),
        "the middle is kept to go back to"
    );
}

#[test]
fn a_patch_lies_level_with_the_surface_it_paints() {
    let painting = two_parts();
    let corners = [[0.0, 10.0], [20.0, 30.0]].concat();
    for (label, _) in painting.parts() {
        let patch = painting.patch(label).expect("every part has faces");
        assert!(
            (patch.vertices.iter()).all(|at| corners.contains(&at.x)),
            "no corner is lifted off the cubes"
        );
    }
}

#[test]
fn a_parts_border_is_the_edges_another_part_lies_across() {
    let mut painting = two_parts();
    assert!(
        (painting.parts()).all(|(label, _)| painting.border(label).is_empty()),
        "cubes apart share no edge"
    );

    let label = (painting.part_at(Vec3::new(5.0, 5.0, 10.0))).expect("the first cube is painted");
    painting.brush(Vec3::new(30.0, 10.0, 10.0), 1.0, label, false);
    painting.refresh();

    let border = painting.border(label).to_vec();
    assert!(!border.is_empty(), "its faces on the second cube end there");
    assert!(
        (border.iter().flatten()).all(|at| at.x >= 20.0),
        "only on the second cube"
    );
    let other = 1 - label;
    assert!(
        (border.iter()).all(|[from, to]| painting.border(other).contains(&[*to, *from])),
        "the part across has the same edges, wound the other way"
    );
    painting.merge(&[label, other]);
    painting.refresh();
    assert!(painting.border(label).is_empty(), "one part has no border");
}
