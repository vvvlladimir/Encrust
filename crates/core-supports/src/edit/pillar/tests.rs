use super::*;
use crate::edit::{carried_held, tip_carried};
use crate::fixtures::{box_mesh, profile, trees_on};
use crate::{Profiles, SupportPoint};
use core_geometry::{Bvh, Mesh, Transform};

/// A slab whose underside at z = 10 runs over x 0..20, and a block on the plate under its first
/// 8 mm whose top is at z = 6.5: a contact over the block is held by a small pillar.
fn slab_over_a_block() -> Mesh {
    let mut model = box_mesh(Vec3::new(0.0, -5.0, 10.0), Vec3::new(20.0, 5.0, 12.0));
    model.append(&box_mesh(
        Vec3::new(0.0, -5.0, 0.0),
        Vec3::new(8.0, 5.0, 6.5),
    ));
    model
}

/// [`slab_over_a_block`] with fins 0.7 mm apart hanging 1.5 mm round x = 4, so a contact there
/// has no room for a head and is held by a small pillar of its own search.
fn slot_over_a_block() -> Mesh {
    let mut model = slab_over_a_block();
    for x in [3.55, 4.35] {
        model.append(&box_mesh(
            Vec3::new(x, -5.0, 8.5),
            Vec3::new(x + 0.1, 5.0, 10.0),
        ));
    }
    model
}

fn grown_at(model: &Mesh, contact: Vec3) -> SupportTree {
    trees_on(
        &[SupportPoint::new(contact)],
        model,
        Transform::default(),
        Profiles::single(&profile()),
    )
    .pop()
    .expect("a contact under the slab is held")
}

fn tip_of(tree: &SupportTree) -> usize {
    tree.nodes()
        .iter()
        .position(crate::TreeNode::is_leaf)
        .expect("a support has a tip")
}

#[test]
fn a_small_pillar_tip_carried_over_open_plate_becomes_the_support_growing_builds_there() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let profiles = Profiles::single(&fixture);
    let pillar = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    assert!(is_small(&pillar, &fixture), "over the block it grows thin");

    let to = Vec3::new(14.0, 0.0, 10.0);
    let moved = tip_carried(
        std::slice::from_ref(&pillar),
        0,
        tip_of(&pillar),
        to,
        &placed,
        profiles,
    )
    .expect("a whole support stands on the plate under x = 14");

    assert_eq!(
        moved,
        grown_at(&model, to),
        "neither a small pillar nor half of one: the support grown from that contact"
    );
    assert!(!is_small(&moved, &fixture) && !moved.landing().on_model);
}

#[test]
fn a_headless_small_pillar_tip_carried_out_of_its_slot_becomes_a_whole_support() {
    let model = slot_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let pillar = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    assert!(is_small(&pillar, &fixture), "in the slot it grows thin");

    let to = Vec3::new(14.0, 0.0, 10.0);
    let moved = tip_carried(
        std::slice::from_ref(&pillar),
        0,
        tip_of(&pillar),
        to,
        &placed,
        Profiles::single(&fixture),
    )
    .expect("a whole support stands on the plate under x = 14");

    assert_eq!(moved, grown_at(&model, to));
}

#[test]
fn a_small_pillar_tip_carried_along_the_block_stays_a_small_pillar() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let pillar = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));

    let to = Vec3::new(2.0, 0.0, 10.0);
    let moved = tip_carried(
        std::slice::from_ref(&pillar),
        0,
        tip_of(&pillar),
        to,
        &placed,
        Profiles::single(&fixture),
    )
    .expect("a small pillar stands over the block at x = 2");

    assert!(is_small(&moved, &fixture), "still built thin");
    let base = moved.landing().base;
    assert!(
        (base.z - 6.5).abs() < 1e-3,
        "it stands on the block's top at z = 6.5, got {base}"
    );
}

/// The small pillar over the block at x = 4 with `part` carried by `step`, before and after.
fn carried_over_the_block(part: Part, step: Vec3) -> (SupportTree, Result<SupportTree, Refused>) {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let standing = [grown_at(&model, Vec3::new(4.0, 0.0, 10.0))];
    let profiles = Profiles::single(&fixture);
    let moved = pillar_carried((&standing, 0), &[part], step, &placed, profiles);
    let [stood] = standing;
    (stood, moved)
}

#[test]
fn a_small_pillar_foot_carried_along_the_block_leaves_its_tip() {
    for part in [Part::Foot, Part::Trunk] {
        let (stood, moved) = carried_over_the_block(part, Vec3::X * -1.5);
        let moved = moved.expect("the block is clear at x = 2.5");
        assert_eq!(
            moved.nodes()[tip_of(&moved)].position,
            stood.nodes()[tip_of(&stood)].position,
            "the tip stays"
        );
        let base = moved.landing().base;
        assert!(
            base.abs_diff_eq(Vec3::new(2.5, 0.0, 6.5), 1e-3),
            "the foot stands 1.5 mm along the block's top, got {base}"
        );
    }
}

#[test]
fn a_small_pillar_tip_carried_aside_leaves_its_foot() {
    let (stood, _) = carried_over_the_block(Part::Foot, Vec3::ZERO);
    let (_, moved) = carried_over_the_block(Part::Node(tip_of(&stood)), Vec3::X * 1.5);
    let moved = moved.expect("the slab is clear at x = 5.5");
    let contact = moved.nodes()[tip_of(&moved)].position;
    assert!(
        contact.abs_diff_eq(Vec3::new(5.5, 0.0, 10.0), 1e-3),
        "the tip holds the slab 1.5 mm along, got {contact}"
    );
    assert_eq!(moved.landing(), stood.landing(), "the foot stays");
}

#[test]
fn a_bend_made_by_hand_in_a_small_pillar_outlives_the_next_carry() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let profiles = Profiles::single(&fixture);
    let mut bent = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    let bend = Vec3::new(4.0, 0.8, 8.2);
    let (tip, root) = (tip_of(&bent), bent.root_index());
    if tip == root {
        bent.stand_on_knee(bend, 0.25);
    } else {
        bent.move_node(root, bend);
    }
    let moved = pillar_carried(
        (&[bent], 0),
        &[Part::Foot],
        Vec3::X * -0.5,
        &placed,
        profiles,
    )
    .expect("the block is clear at x = 3.5");
    assert!(
        moved
            .nodes()
            .iter()
            .any(|node| node.position.abs_diff_eq(bend, 1e-4)),
        "the bend stays at {bend}, got {:?}",
        moved.nodes()
    );
}

#[test]
fn a_small_pillar_foot_pulled_into_the_block_slides_along_its_top() {
    let (_, moved) = carried_over_the_block(Part::Foot, Vec3::new(-1.5, 0.0, -2.6));
    let base = moved.expect("a foot keeps its height").landing().base;
    assert!(
        base.abs_diff_eq(Vec3::new(2.5, 0.0, 6.5), 1e-3),
        "the foot stands 1.5 mm along the block's top, got {base}"
    );
}

#[test]
fn a_joint_carried_with_the_foot_of_a_small_pillar_stays_in_hand() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let stood = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    let joint = (stood.nodes().iter())
        .position(|node| !node.is_leaf())
        .expect("grown over the block it hangs from a neck");
    let step = Vec3::new(-0.5, 0.5, 0.0);
    let moved = pillar_carried(
        (std::slice::from_ref(&stood), 0),
        &[Part::Node(joint), Part::Foot],
        step,
        &placed,
        Profiles::single(&fixture),
    )
    .expect("the block is clear at x = 3.5");
    let to = stood.nodes()[joint].position + step;
    assert!(
        (moved.nodes().iter()).any(|node| node.position.abs_diff_eq(to, 1e-4)),
        "the joint goes to {to}, got {:?}",
        moved.nodes()
    );
}

#[test]
fn a_bend_a_small_pillar_cannot_keep_is_straightened() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let mut bent = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    let bend = Vec3::new(4.0, 0.8, 8.2);
    bent.move_node(bent.root_index(), bend);
    // 2.3 mm across under 1.7 mm of drop from the bend, 1.5 mm under 3.5 mm from the tip.
    let moved = pillar_carried(
        (&[bent], 0),
        &[Part::Foot],
        Vec3::Y * -1.5,
        &placed,
        Profiles::single(&fixture),
    )
    .expect("straight from end to end it leans within 45 degrees");
    assert!(
        (moved.nodes().iter()).all(|node| !node.position.abs_diff_eq(bend, 1e-4)),
        "the bend is gone, got {:?}",
        moved.nodes()
    );
    assert!(
        (moved.landing().base).abs_diff_eq(Vec3::new(4.0, -1.5, 6.5), 1e-3),
        "the foot stands where it was carried"
    );
}

#[test]
fn a_step_up_moves_a_small_pillar_but_by_its_foot_or_its_lowest_run() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let pillar = grown_at(&model, Vec3::new(4.0, 0.0, 10.0));
    let joint = Part::Node(pillar.root_index());
    for (part, expected) in [(joint, true), (Part::Trunk, false), (Part::Foot, false)] {
        let rises = crate::rises(&pillar, part, &placed, Profiles::single(&fixture));
        assert_eq!(rises, expected, "{part:?}");
    }
}

#[test]
fn a_small_pillar_foot_carried_out_of_45_degrees_leans() {
    let (_, moved) = carried_over_the_block(Part::Foot, Vec3::X * -3.8);
    assert_eq!(moved.err(), Some(Refused::Leans));
}

#[test]
fn a_small_pillar_bent_past_its_longest_run_is_too_long() {
    let (stood, _) = carried_over_the_block(Part::Foot, Vec3::ZERO);
    let joint = (stood.nodes().iter())
        .position(|node| !node.is_leaf())
        .expect("grown over the block it hangs from a neck");
    let (_, moved) = carried_over_the_block(Part::Node(joint), Vec3::Y * 12.0);
    assert_eq!(moved.err(), Some(Refused::TooLong));
}

#[test]
fn a_small_pillar_carried_out_from_under_everything_is_refused_where_it_stood() {
    let model = slab_over_a_block();
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let standing = [grown_at(&model, Vec3::new(4.0, 0.0, 10.0))];

    let held = [(0, vec![Part::Foot])];
    let step = Vec3::new(30.0, 0.0, 0.0);
    let carried = carried_held(
        &standing,
        &[],
        &held,
        step,
        &placed,
        Profiles::single(&fixture),
    )
    .expect("the carry is built");

    assert_eq!(carried.refused, Some(Refused::NoFooting));
    assert_eq!(carried.moved[0].1, standing[0], "it waits where it stood");
}

/// Growth keeps a small pillar out of the model and no further: a hand asks no more of it.
#[test]
fn a_small_pillar_is_carried_along_walls_nearer_than_a_column_keeps() {
    let mut model = box_mesh(Vec3::new(0.0, -5.0, 10.0), Vec3::new(20.0, 5.0, 12.0));
    model.append(&box_mesh(
        Vec3::new(0.0, -5.0, 0.0),
        Vec3::new(8.0, 5.0, 5.2),
    ));
    // Walls 0.4 mm either side of x = 4, nearer than the 0.5 mm a column keeps.
    for x in [3.5, 4.4] {
        model.append(&box_mesh(
            Vec3::new(x, -5.0, 5.2),
            Vec3::new(x + 0.1, 5.0, 9.0),
        ));
    }
    let bvh = Bvh::build(&model);
    let placed = Placed::new(&model, &bvh, Transform::default());
    let fixture = profile();
    let profiles = Profiles::single(&fixture);
    let standing = [grown_at(&model, Vec3::new(4.0, 0.0, 10.0))];
    assert!(
        is_small(&standing[0], &fixture),
        "between them it grows thin"
    );

    let held = [(0, vec![Part::Trunk])];
    let step = Vec3::Y * 2.0;
    let carried =
        carried_held(&standing, &[], &held, step, &placed, profiles).expect("the carry is built");

    assert_eq!(carried.refused, None);
    let (_, moved) = &carried.moved[0];
    assert!(is_small(moved, &fixture), "still built thin");
    let contact = moved.nodes()[tip_of(moved)].position;
    assert!(
        contact.abs_diff_eq(Vec3::new(4.0, 2.0, 10.0), 1e-3),
        "expected its tip 2 mm along the walls, got {contact}"
    );
}
