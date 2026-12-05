use core_geometry::{Vec2, revolve, turns};

use super::*;

/// A round bar along X, 40 mm long and 10 mm across, a ring every millimetre.
fn bar() -> Mesh {
    let rings: Vec<(f32, f32)> = (0..=40).map(|step| (step as f32, 5.0)).collect();
    let circle: Vec<Vec2> = turns(32).collect();
    revolve(Vec3::ZERO, Vec3::X, &rings, &circle)
}

fn middle(mesh: &Mesh, face: usize) -> Vec3 {
    let [a, b, c] = mesh.faces[face].map(|corner| mesh.vertices[corner as usize]);
    (a + b + c) / 3.0
}

fn drawn(mesh: &Mesh, part: impl Fn(usize) -> u32) -> (Vec<u32>, Vec<Outline>) {
    let parts: Vec<u32> = (0..mesh.faces.len()).map(part).collect();
    let count = parts.iter().max().map_or(0, |most| *most as usize + 1);
    let outlines = outlines((mesh, &Adjacency::of(mesh)), &parts, &vec![true; count]);
    (parts, outlines)
}

fn assert_covers(mesh: &Mesh, outlines: &[Outline]) {
    let area: f32 = outlines
        .iter()
        .map(|part| part.surface.surface_area())
        .sum();
    let whole = mesh.surface_area();
    assert!(
        (area - whole).abs() < 1e-3 * whole,
        "the parts cover {area} mm² of {whole}"
    );
}

/// How far along X a border reaches, from its nearest to its furthest end.
fn spread(outline: &Outline) -> f32 {
    let along = outline.border.iter().flatten().map(|at| at.x);
    let (least, most) = along.fold((f32::MAX, f32::MIN), |(least, most), x| {
        (least.min(x), most.max(x))
    });
    most - least
}

#[test]
fn one_part_is_drawn_whole_with_no_border() {
    let bar = bar();
    let (_, outlines) = drawn(&bar, |_| 0);
    assert_eq!(outlines[0].surface.faces.len(), bar.faces.len());
    assert!(outlines[0].border.is_empty());
}

#[test]
fn a_border_along_a_ring_stays_on_it() {
    let bar = bar();
    let (_, outlines) = drawn(&bar, |face| u32::from(middle(&bar, face).x > 20.0));
    assert_covers(&bar, &outlines);
    for end in outlines
        .iter()
        .flat_map(|part| part.border.iter().flatten())
    {
        assert!((end.x - 20.0).abs() < 0.3, "at 20 mm, got {}", end.x);
    }
}

#[test]
fn a_saw_of_faces_is_drawn_shallower_than_it_is_deep() {
    let bar = bar();
    // One face of every other quad of a ring goes to the part beside.
    let (_, outlines) = drawn(&bar, |face| {
        let at = middle(&bar, face);
        let tooth = (at.z.atan2(at.y) / std::f32::consts::TAU * 16.0).floor() as i32 % 2 == 0;
        u32::from(at.x > if tooth { 22.0 } else { 20.0 })
    });
    assert_covers(&bar, &outlines);
    let spread = spread(&outlines[0]);
    assert!(
        spread < 2.0 / 1.5,
        "the teeth are 2 mm deep, drawn {spread}"
    );
}

#[test]
fn a_border_is_the_same_line_seen_from_either_part() {
    let bar = bar();
    let (_, outlines) = drawn(&bar, |face| {
        let at = middle(&bar, face);
        u32::from(at.x + at.y > 20.0)
    });
    assert_covers(&bar, &outlines);
    assert!(!outlines[0].border.is_empty());
    for [from, to] in &outlines[0].border {
        assert!(
            outlines[1].border.contains(&[*to, *from]),
            "{from}–{to} is the other part's too"
        );
    }
}

#[test]
fn a_patch_too_small_to_smooth_is_drawn_as_its_faces() {
    let bar = bar();
    let near = |face: usize| middle(&bar, face).distance(Vec3::new(20.5, 5.0, 0.0));
    let tiny = (0..bar.faces.len())
        .min_by(|a, b| near(*a).total_cmp(&near(*b)))
        .expect("the bar has faces");
    let (_, outlines) = drawn(&bar, |face| u32::from(face == tiny));
    assert_eq!(outlines[1].surface.faces.len(), 1, "the one face painted");
    assert_eq!(outlines[1].border.len(), 3, "bordered all round");
    assert_covers(&bar, &outlines);
}

#[test]
fn three_parts_meeting_at_a_point_cover_the_surface_between_them() {
    let bar = bar();
    let (_, outlines) = drawn(&bar, |face| {
        let at = middle(&bar, face);
        if at.x < 20.0 {
            0
        } else {
            1 + u32::from(at.y > 0.0)
        }
    });
    assert_covers(&bar, &outlines);
}

#[test]
fn only_the_parts_asked_for_are_drawn() {
    let bar = bar();
    let parts: Vec<u32> = (0..bar.faces.len())
        .map(|face| u32::from(middle(&bar, face).x > 20.0))
        .collect();
    let drawn = outlines((&bar, &Adjacency::of(&bar)), &parts, &[false, true]);
    assert!(drawn[0].surface.is_empty() && drawn[0].border.is_empty());
    assert!(!drawn[1].surface.is_empty());
}
