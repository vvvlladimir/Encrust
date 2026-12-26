use core_geometry::Vec3;
use core_volume::Cancel;

use super::*;
use crate::cut::parts::fixtures::{paintable, two_cubes};
use crate::job::level_of;

/// Reads what `painting` is drawn as here and now.
fn refresh(painting: &mut Painting) {
    while painting.poll_drawn(false) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// The surface of part `label`, plate mm.
fn patch(painting: &Painting, label: u32) -> Option<&std::sync::Arc<core_geometry::Mesh>> {
    let parts = painting
        .drawn()
        .patches()
        .take_while(|(at, _)| *at <= label);
    parts
        .filter(|(at, _)| *at == label)
        .map(|(_, mesh)| mesh)
        .next()
}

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
    let mut painting = Painting::new(paintable, level);
    refresh(&mut painting);
    painting
}

/// Daubs a brush of 1 mm down at `at`.
fn brushed(painting: &mut Painting, at: Vec3, label: u32, erase: bool) -> bool {
    let changes = painting.reached(at, 1.0, label, erase);
    painting.daub(&changes)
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
        assert!(patch(&painting, label).is_some(), "part {label} is drawn");
    }
}

#[test]
fn merged_parts_are_one_spanning_both() {
    let mut painting = two_parts();

    assert!(painting.merge(&[0, 1]));
    refresh(&mut painting);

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
        (segments.count(), labels.len()),
        (1, 1),
        "numbered from 0 for the loops"
    );
    assert!(segments.part_of_face().iter().all(|part| *part == 0));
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

    assert!(brushed(&mut painting, corner, first, false));
    refresh(&mut painting);
    assert!(
        faces_of(&painting, first) > 12,
        "the first takes faces of the second"
    );

    assert!(brushed(&mut painting, corner, first, true));
    refresh(&mut painting);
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
        let patch = patch(&painting, label).expect("every part has faces");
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
        (painting.parts()).all(|(label, _)| painting.drawn().border(label).is_empty()),
        "cubes apart share no edge"
    );

    let label = (painting.part_at(Vec3::new(5.0, 5.0, 10.0))).expect("the first cube is painted");
    brushed(&mut painting, Vec3::new(30.0, 10.0, 10.0), label, false);
    refresh(&mut painting);

    let border = painting.drawn().border(label).to_vec();
    assert!(!border.is_empty(), "its faces on the second cube end there");
    assert!(
        (border.iter().flatten()).all(|at| at.x >= 20.0),
        "only on the second cube"
    );
    let other = 1 - label;
    assert!(
        (border.iter()).all(|[from, to]| painting.drawn().border(other).contains(&[*to, *from])),
        "the part across has the same edges, wound the other way"
    );
    painting.merge(&[label, other]);
    refresh(&mut painting);
    assert!(
        painting.drawn().border(label).is_empty(),
        "one part has no border"
    );
}

#[test]
fn a_stroke_draws_its_own_faces_alone_until_it_is_over() {
    let mut painting = two_parts();
    let before: Vec<Arc<core_geometry::Mesh>> = (painting.drawn().patches())
        .map(|(_, patch)| Arc::clone(patch))
        .collect();

    brushed(&mut painting, Vec3::new(30.0, 10.0, 10.0), 0, false);
    painting.draw_daubs();
    assert!(
        !painting.poll_drawn(true),
        "nothing is read while it is held"
    );
    let during: Vec<_> = painting.drawn().patches().collect();
    assert_eq!(during.len(), before.len() + 1, "the parts and one daub");
    for (was, (_, now)) in before.iter().zip(&during) {
        assert!(Arc::ptr_eq(was, now), "a part is not built again");
    }

    refresh(&mut painting);
    let after = painting.drawn().patches().count();
    assert_eq!(after, before.len(), "the daub is part of its part");
}

#[test]
fn faces_put_back_are_the_painting_they_were() {
    let mut painting = two_parts();
    let (kept, faces) = (painting.keep(), painting.part_of_face().to_vec());
    let before = painting.painted();

    painting.merge(&[0, 1]);
    assert_ne!(painting.painted(), before);
    painting.put_back(&kept);
    refresh(&mut painting);

    assert_eq!(painting.part_of_face(), faces);
    assert_eq!(painting.painted(), before, "the loops found for it stand");
    assert_eq!((faces_of(&painting, 0), faces_of(&painting, 1)), (12, 12));
}
