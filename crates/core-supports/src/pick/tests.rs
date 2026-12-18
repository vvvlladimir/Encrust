use super::*;
use crate::SupportPoint;
use crate::fixtures::{profile, trees_on};
use core_geometry::{Mesh, Transform};

/// Which support `ray` takes, as the index of its `SupportPoint`: what a click removes.
fn support_under(
    trees: &[SupportTree],
    ray: &Ray,
    profiles: Profiles,
    slack: Slack,
) -> Option<usize> {
    let hit = grab(trees, ray, profiles, slack)?;
    point_of(trees.get(hit.tree)?, hit.part)
}

/// Supports standing on the plate at each of `positions`, all 20 mm tall.
fn standing(positions: &[(Scalar, Scalar)], profile: &SupportProfile) -> Vec<SupportTree> {
    let points: Vec<SupportPoint> = positions
        .iter()
        .map(|(x, y)| SupportPoint::new(Vec3::new(*x, *y, 20.0)))
        .collect();
    trees_on(
        &points,
        &Mesh::default(),
        Transform::default(),
        Profiles::single(profile),
    )
}

#[test]
fn a_part_is_met_as_far_along_the_ray_as_it_stands() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 10.0), Vec3::X);

    let (_, along) =
        grab_along(&trees, &ray, Profiles::single(&profile), Slack::default()).expect("it is hit");
    assert!(
        (along - 60.0).abs() < 1e-3,
        "the pillar's axis is 60 mm from where the ray starts, got {along}"
    );
}

/// The whole of a ray.
const ANYWHERE: std::ops::RangeInclusive<Scalar> = 0.0..=Scalar::INFINITY;

/// Half a millimetre of aim at any depth.
const HALF_MM: Slack = Slack {
    mm: 0.5,
    per_mm: 0.0,
};

#[test]
fn a_ray_passing_just_beside_a_pillar_still_takes_hold_of_it() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let beside = 10.0 + profile.pillar_radius_mm() + 0.3;
    let ray = Ray::new(Vec3::new(-50.0, beside, 10.0), Vec3::X);

    assert_eq!(
        grab(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None,
        "0.3 mm outside the pillar is a miss when nothing is allowed for the aim"
    );
    assert_eq!(
        grab(&trees, &ray, Profiles::single(&profile), HALF_MM),
        Some(Grab {
            tree: 0,
            part: Part::Trunk
        }),
        "and a hit with half a millimetre allowed"
    );
}

#[test]
fn a_part_the_ray_passes_through_wins_over_a_nearer_one_it_only_passes_by() {
    let profile = profile();
    // The second pillar stands nearer the ray's origin and just off its line.
    let off = 10.0 + profile.pillar_radius_mm() + 0.3;
    let trees = standing(&[(30.0, 10.0), (10.0, off)], &profile);
    assert_eq!(trees.len(), 2, "20 mm apart is too far to share a trunk");
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 10.0), Vec3::X);

    let held = grab(&trees, &ray, Profiles::single(&profile), HALF_MM).expect("one is hit");
    let through = trees
        .iter()
        .position(|tree| (tree.landing().base.x - 30.0).abs() < 1.0)
        .expect("the far pillar stands");
    assert_eq!(
        held.tree, through,
        "what is under the cursor is what was meant"
    );
}

#[test]
fn a_ray_through_the_pillar_finds_its_support() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 10.0), Vec3::X);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(0)
    );
}

#[test]
fn a_ray_through_a_shared_trunk_takes_hold_of_the_trunk() {
    let profile = profile();
    // Close enough to merge, so the pair hangs off one trunk.
    let trees = standing(&[(10.0, 10.0), (13.0, 10.0)], &profile);
    assert_eq!(trees.len(), 1, "the two tips share a trunk");

    // Aimed along x halfway up: under both tips, over the foot, through the trunk
    // they meet on.
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 8.0), Vec3::X);
    assert_eq!(
        grab(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(Grab {
            tree: 0,
            part: Part::Trunk
        })
    );
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None,
        "a shared trunk belongs to no single support"
    );
}

#[test]
fn a_ray_through_the_strut_under_a_tip_takes_hold_of_that_strut() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0), (13.0, 10.0)], &profile);
    // Just under the tips, where each still hangs on a strut of its own.
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 19.0), Vec3::X);
    let held = grab(&trees, &ray, Profiles::single(&profile), Slack::default())
        .expect("the strut is there");

    assert_eq!(held.tree, 0);
    assert!(
        matches!(held.part, Part::Strut(_)),
        "a tip hangs on a strut of its own until the joint under it, got {:?}",
        held.part
    );
}

#[test]
fn a_ray_at_the_plate_takes_hold_of_the_foot() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 0.2), Vec3::X);
    assert_eq!(
        grab(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(Grab {
            tree: 0,
            part: Part::Foot
        })
    );
}

#[test]
fn a_ray_beside_the_pillar_finds_nothing() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    // Two millimetres to the side of a pillar one millimetre in radius.
    let ray = Ray::new(Vec3::new(-50.0, 12.0, 10.0), Vec3::X);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None
    );
}

#[test]
fn the_nearer_of_two_supports_in_line_wins() {
    let profile = profile();
    let trees = standing(&[(50.0, 10.0), (10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 10.0), Vec3::X);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(1),
        "the support at x = 10 is met first"
    );
}

#[test]
fn a_ray_pointing_away_from_the_support_finds_nothing() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 10.0), -Vec3::X);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None
    );
}

#[test]
fn a_ray_past_the_top_of_the_support_finds_nothing() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    // The contact is at z = 20; this passes 5 mm over it.
    let ray = Ray::new(Vec3::new(-50.0, 10.0, 25.0), Vec3::X);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None
    );
}

#[test]
fn a_ray_down_the_supports_own_axis_still_hits_it() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let ray = Ray::new(Vec3::new(10.0, 10.0, 60.0), -Vec3::Z);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(0)
    );
}

#[test]
fn a_branch_is_picked_by_the_tip_it_carries() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0), (14.0, 10.0)], &profile);
    assert_eq!(trees.len(), 1, "the pair merges into one tree");

    // Just under the second tip, where only its own branch runs.
    let ray = Ray::new(Vec3::new(14.0, -50.0, 19.5), Vec3::Y);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        Some(1)
    );
}

#[test]
fn a_ray_through_a_shared_trunk_takes_nothing_away() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0), (14.0, 10.0)], &profile);
    let trunk_z = trees[0].root().position.z;

    // A millimetre under the joint the two tips share, where no one tip owns the
    // material.
    let ray = Ray::new(Vec3::new(12.0, -50.0, trunk_z - 1.0), Vec3::Y);
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), Slack::default()),
        None
    );
}

#[test]
fn nothing_is_under_a_ray_when_there_are_no_supports() {
    let ray = Ray::new(Vec3::ZERO, Vec3::X);
    assert_eq!(
        support_under(&[], &ray, Profiles::single(&profile()), Slack::default()),
        None
    );
}

#[test]
fn the_aim_widens_with_depth_so_a_far_pillar_is_caught_as_far_off_on_screen() {
    let profile = profile();
    // One millimetre outside the pillar, which stands 60 mm along the ray, then 200 mm.
    let beside = 10.0 + profile.pillar_radius_mm() + 1.0;
    let ray = Ray::new(Vec3::new(-50.0, beside, 10.0), Vec3::X);
    // A hundredth of a millimetre for each one down the ray: 0.6 mm at 60, 2 mm at 200.
    let slack = Slack {
        mm: 0.0,
        per_mm: 0.01,
    };

    let near = standing(&[(10.0, 10.0)], &profile);
    assert_eq!(grab(&near, &ray, Profiles::single(&profile), slack), None);
    let far = standing(&[(150.0, 10.0)], &profile);
    assert!(
        grab(&far, &ray, Profiles::single(&profile), slack).is_some(),
        "the same millimetre off is fewer points of screen 200 mm away"
    );
}

#[test]
fn a_tip_is_aimed_at_its_contact_and_the_trunk_along_its_axis() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let tree = &trees[0];
    let tip = tree
        .nodes()
        .iter()
        .position(crate::tree::TreeNode::is_leaf)
        .expect("one support has one tip");

    let (from, to) = axis_of(tree, &profile, Part::Node(tip)).expect("the tip is a part");
    assert!(
        from.abs_diff_eq(Vec3::new(10.0, 10.0, 20.0), 1e-4) && from == to,
        "a tip is the one point where it touches, (10, 10, 20), got {from}..{to}"
    );
    let (top, bottom) = axis_of(tree, &profile, Part::Trunk).expect("the trunk is a part");
    assert!(
        (top.x - 10.0).abs() < 1e-4 && (bottom.x - 10.0).abs() < 1e-4 && top.z > bottom.z,
        "the trunk stands upright under (10, 10), got {top}..{bottom}"
    );
}

#[test]
fn a_ray_through_a_pillar_takes_nothing_when_only_tips_are_kept() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let profiles = Profiles::single(&profile);
    let keep_tips = |grab: Grab, aim| in_tips(&trees[grab.tree], profiles, grab.part, aim);
    let across_at = |z_mm: Scalar| Ray::new(Vec3::new(-50.0, 10.0, z_mm), Vec3::X);

    assert!(grab_along(&trees, &across_at(10.0), profiles, Slack::default()).is_some());
    assert_eq!(
        grab_along_where(
            &trees,
            &across_at(10.0),
            profiles,
            (HALF_MM, ANYWHERE),
            keep_tips
        ),
        None,
        "the pillar at 10 mm is not drawn, so it is not taken"
    );

    let (hit, _) = grab_along_where(
        &trees,
        &across_at(20.0),
        profiles,
        (HALF_MM, ANYWHERE),
        keep_tips,
    )
    .expect("the contact at 20 mm is drawn");
    assert!(
        matches!(hit.part, Part::Node(node) if trees[0].nodes()[node].is_leaf()),
        "the tip is taken, got {hit:?}"
    );
    assert_eq!(point_of(&trees[0], hit.part), Some(0));
}

#[test]
fn among_tips_a_head_is_taken_down_to_its_neck_and_not_past_it() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0)], &profile);
    let profiles = Profiles::single(&profile);
    let keep_tips = |grab: Grab, aim| in_tips(&trees[grab.tree], profiles, grab.part, aim);
    let across_at = |z_mm: Scalar| Ray::new(Vec3::new(-50.0, 10.0, z_mm), Vec3::X);
    let neck_z = 20.0 - profile.top.length_mm;
    let ball_mm = profile.pillar_radius_mm() * 1.6;
    let below_ball = 20.0 - ball_mm - 0.1;
    assert!(below_ball > neck_z, "the head reaches past the tip's ball");

    let hit = grab_along_where(
        &trees,
        &across_at(below_ball),
        profiles,
        (Slack::default(), ANYWHERE),
        keep_tips,
    );
    assert!(
        hit.is_some_and(|(hit, _)| point_of(&trees[0], hit.part) == Some(0)),
        "the head is drawn down to {neck_z} mm, so {below_ball} mm takes it, got {hit:?}"
    );
    let past_neck = neck_z - profile.pillar_radius_mm() - 0.1;
    assert_eq!(
        grab_along_where(
            &trees,
            &across_at(past_neck),
            profiles,
            (Slack::default(), ANYWHERE),
            keep_tips
        ),
        None,
        "nothing is drawn under the neck at {neck_z} mm"
    );
}

#[test]
fn a_head_of_another_group_is_hidden_with_its_own_group() {
    let profile = profile();
    let table = [profile.clone(), profile.clone()];
    let profiles = Profiles::new(&table).expect("two groups");
    let points = [
        SupportPoint::new(Vec3::new(10.0, 10.0, 20.0)),
        SupportPoint {
            group: 1,
            ..SupportPoint::new(Vec3::new(12.0, 10.0, 20.0))
        },
    ];
    let trees = trees_on(&points, &Mesh::default(), Transform::default(), profiles);
    let (tree, leaf) = (trees.iter())
        .find_map(|tree| {
            let leaf = (0..tree.nodes().len()).find(|leaf| tree.head_group(*leaf) != tree.group());
            leaf.map(|leaf| (tree, leaf))
        })
        .expect("the two tips meet on one trunk, one head of the other group");

    assert_eq!(group_of(tree, Part::Node(leaf)), tree.head_group(leaf));
    assert_eq!(group_of(tree, Part::Trunk), tree.group());
}

#[test]
fn a_small_pillar_is_taken_whole_among_tips_and_by_its_ends_among_contacts() {
    let profile = profile();
    let profiles = Profiles::single(&profile);
    let shelf = crate::fixtures::box_mesh(Vec3::ZERO, Vec3::splat(10.0));
    let contact = SupportPoint::new(Vec3::new(5.0, 5.0, 20.0));
    let trees = trees_on(&[contact], &shelf, Transform::default(), profiles);
    let pillar = &trees[0];
    assert!(
        is_small(pillar, &profile),
        "it runs from the shelf to the contact"
    );
    let aim_of = |part| {
        (parts_of(pillar, &profile).find(|(each, _)| *each == part))
            .map(|(_, aim)| aim)
            .expect("a part of the pillar")
    };

    assert!(
        in_tips(pillar, profiles, Part::Trunk, aim_of(Part::Trunk)).is_some(),
        "drawn whole among tips"
    );
    assert_eq!(
        in_contacts(pillar, profiles, Part::Trunk, aim_of(Part::Trunk)),
        None,
        "only its ends among contacts"
    );
    let foot = in_contacts(pillar, profiles, Part::Foot, aim_of(Part::Foot))
        .expect("its foot is one of its ends");
    let leaf = (pillar.nodes().iter().position(TreeNode::is_leaf)).expect("it has a tip");
    let tip = aim_of(Part::Node(leaf));
    let radius_mm = profile.small_pillar.radius_mm();
    for (end, aim) in [("tip", tip), ("foot", foot)] {
        assert!(
            (aim.drawn_mm.0 - radius_mm).abs() < 1e-6
                && (aim.radius_mm - radius_mm * JOINT_REACH).abs() < 1e-6,
            "its {end} is drawn {radius_mm} mm in radius and aimed at 1.6 times that, got {aim:?}"
        );
    }
}

#[test]
fn a_foot_is_aimed_at_where_its_pad_lies_and_not_in_the_air_over_it() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0), (40.0, 10.0)], &profile);
    assert_eq!(trees.len(), 2, "too far apart to share a trunk");
    // 2.5 mm beside the first pillar, over its 4 mm pad, and through the second one.
    let from = Vec3::new(-20.0, 15.0, 3.0);
    let ray = Ray::new(from, (Vec3::new(40.0, 10.0, 3.0) - from).normalize());
    assert_eq!(
        support_under(&trees, &ray, Profiles::single(&profile), HALF_MM),
        Some(1),
        "the pillar the ray runs into, not the one whose pad it passes over"
    );
}

#[test]
fn a_support_out_of_sight_is_not_in_the_way_of_one_the_ray_just_misses() {
    let profile = profile();
    let trees = standing(&[(10.0, 10.0), (40.0, 10.0)], &profile);
    let profiles = Profiles::single(&profile);
    let off = 10.0 + trees[0].root().radius_mm + 0.4;
    // Level with y = `off` where the first stands, down to the second's axis 30 mm on.
    let from = Vec3::new(-50.0, 3.0 * off - 20.0, 12.0);
    let ray = Ray::new(from, (Vec3::new(40.0, 10.0, 12.0) - from).normalize());
    let met = |seen: std::ops::RangeInclusive<Scalar>| {
        let (hit, _) =
            grab_along_where(&trees, &ray, profiles, (HALF_MM, seen), |_, aim| Some(aim))?;
        point_of(&trees[hit.tree], hit.part)
    };
    assert_eq!(met(ANYWHERE), Some(1), "the ray runs into the second");
    assert_eq!(met(0.0..=70.0), Some(0), "a wall 70 mm off hides it");
}
