use super::*;

/// What f32 sums over a cube's cut faces drift by, mm³.
const VOLUME_MM3: Scalar = 1e-1;

#[test]
fn a_plane_tilted_45_degrees_cuts_the_cube_where_it_crosses_the_axis() {
    let (mut scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    let mut tool = at(Axis::Z, 2.5, Keep::Both);
    tool.state.tilt_deg = [0.0, 45.0];

    let status = cut_now(tool, &mut scene, id);

    assert!(!status.is_error(), "the plane crosses the cube: {status:?}");
    let mut volumes: Vec<Scalar> = (scene.objects().iter())
        .map(|object| signed_volume(&object.mesh))
        .collect();
    volumes.sort_by(Scalar::total_cmp);
    // x + z = 7.5 through (5, 5, 2.5): a prism of 7.5² / 2 by 10 mm under it.
    let expected = [281.25, 718.75];
    for (volume, expected) in volumes.iter().zip(expected) {
        assert!(
            (volume - expected).abs() < VOLUME_MM3,
            "the halves hold {expected:?} mm³, got {volumes:?}"
        );
    }
}

#[test]
fn three_points_picked_stand_the_plane_through_them() {
    let (scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    let object = scene.get(id).expect("the cube was just inserted");
    let mut tool = CutTool::default();
    tool.toggle_through();
    let points = [
        Vec3::new(5.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::new(5.0, 10.0, 0.0),
    ];

    for point in points {
        tool.pick_through(object, point).expect("off one line");
    }

    assert!(tool.through.is_none(), "the third point ends the picking");
    let plane = tool.plane(object);
    let expected = Vec3::new(1.0, 0.0, 1.0).normalize();
    assert!(
        (plane.normal - expected).length() < 1e-5,
        "square to {expected}, got {}",
        plane.normal
    );
    for point in points {
        let off = plane.normal.dot(point - plane.point);
        assert!(off.abs() < 1e-4, "{point} stands {off} mm off the plane");
    }
}

#[test]
fn three_points_on_one_line_are_refused_and_picked_again() {
    let (scene, id) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    let object = scene.get(id).expect("the cube was just inserted");
    let mut tool = CutTool::default();
    tool.centre_on(id, object);
    let before = tool.state.clone();
    tool.toggle_through();

    for point in [Vec3::ZERO, Vec3::splat(2.0)] {
        tool.pick_through(object, point)
            .expect("two points name no plane yet");
    }
    let refused = tool.pick_through(object, Vec3::splat(4.0));

    assert!(refused.is_err(), "three points on one line");
    assert_eq!(
        tool.through,
        Some(Vec::new()),
        "picked again from the first"
    );
    assert_eq!(tool.state, before, "the plane stays where it was");
}

#[test]
fn picking_starts_on_a_model_other_than_the_one_the_plane_was_on() {
    let (mut scene, first) = scene_with(cuboid(Vec3::splat(10.0)), Transform::default());
    let mesh = Arc::new(cuboid(Vec3::splat(10.0)));
    let other = scene.insert(Imported::new(
        "other".to_owned(),
        Arc::clone(&mesh),
        Transform::from_translation(Vec3::new(40.0, 0.0, 0.0)),
        ImportSummary::made(diagnose(&mesh)),
    ));
    let mut tool = CutTool::default();
    tool.centre_on(first, scene.get(first).expect("just inserted"));
    tool.toggle_through();
    let object = scene.get(other).expect("just inserted");

    tool.pick_through(object, Vec3::new(45.0, 0.0, 0.0))
        .expect("one point names no plane yet");
    tool.centre_on(other, object);

    assert_eq!(
        tool.through.as_ref().map(Vec::len),
        Some(1),
        "the point stays when the panel centres on the model clicked"
    );
}
