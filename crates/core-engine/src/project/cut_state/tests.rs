use super::*;

/// What f32 sines and arcsines drift by, on a unit normal.
const UNIT: Scalar = 1e-5;

fn tilted(axis: Axis, tilt_deg: [Scalar; 2]) -> CutState {
    CutState {
        axis,
        tilt_deg,
        ..CutState::default()
    }
}

#[test]
fn an_untilted_plane_is_square_to_its_axis() {
    for axis in Axis::ALL {
        let normal = tilted(axis, [0.0; 2]).normal();
        assert!(
            (normal - axis.unit()).length() < UNIT,
            "square to {axis:?}, got {normal}"
        );
    }
}

#[test]
fn a_z_plane_tilted_45_degrees_about_y_leans_toward_x() {
    let normal = tilted(Axis::Z, [0.0, 45.0]).normal();
    let expected = Vec3::new(1.0, 0.0, 1.0).normalize();
    assert!(
        (normal - expected).length() < UNIT,
        "the normal is {expected}, got {normal}"
    );
}

#[test]
fn a_plane_turned_to_a_normal_stands_square_to_it() {
    let normals = [
        Vec3::new(0.2, -0.3, 1.0),
        Vec3::new(-1.0, 0.4, 0.1),
        Vec3::new(0.5, -1.0, -0.6),
        Vec3::new(0.0, 0.0, -1.0),
    ];
    for normal in normals {
        let mut state = CutState::default();
        state.turn_to(normal);
        let unit = normal.normalize();
        let turned = state.normal();
        assert!(
            turned.cross(unit).length() < UNIT,
            "turned to {unit}, got {turned} across {:?} by {:?}",
            state.axis,
            state.tilt_deg
        );
        assert!(
            turned.dot(state.axis.unit()) > 0.0,
            "the normal stays on the positive side of {:?}",
            state.axis
        );
    }
}

#[test]
fn a_plane_turned_to_no_direction_stays_as_it_was() {
    let mut state = tilted(Axis::X, [10.0, -5.0]);
    let before = state.clone();
    state.turn_to(Vec3::ZERO);
    assert_eq!(state, before);
}

#[test]
fn a_cut_written_before_the_tilt_reads_square() {
    let older: CutState =
        serde_json::from_str(r#"{ "axis": "x", "height_mm": 4.0, "keep": "both" }"#)
            .expect("a cut written before the tilt reads");
    assert_eq!(older.tilt_deg, [0.0; 2]);
    assert!((older.normal() - Vec3::X).length() < UNIT);
}

#[test]
fn a_tilt_turned_to_its_own_normal_comes_back_as_it_was() {
    for (axis, tilt_deg) in [
        (Axis::Z, [20.0, -30.0]),
        (Axis::X, [-10.0, 40.0]),
        (Axis::Y, [35.0, 5.0]),
    ] {
        let set = tilted(axis, tilt_deg);
        let mut turned = CutState::default();
        turned.turn_to(set.normal());
        assert_eq!(turned.axis, axis, "the normal stays nearest {axis:?}");
        for (got, expected) in turned.tilt_deg.iter().zip(tilt_deg) {
            assert!(
                (got - expected).abs() < 1e-3,
                "the tilt is {tilt_deg:?}°, got {:?}°",
                turned.tilt_deg
            );
        }
    }
}

#[test]
fn a_plane_stood_on_comes_back_as_the_same_plane() {
    let centre = Vec3::new(30.0, -12.0, 18.0);
    let asked = Plane::through([
        Vec3::new(35.0, -12.0, 0.0),
        Vec3::new(30.0, -12.0, 5.0),
        Vec3::new(35.0, 8.0, 0.0),
    ])
    .expect("three points off one line");
    let mut state = CutState::default();
    state.stand_on(asked, centre);
    let plane = state.plane(centre);
    assert!(
        plane.normal.cross(asked.normal).length() < UNIT,
        "square to {}, got {}",
        asked.normal,
        plane.normal
    );
    let off = plane.normal.dot(asked.point - plane.point);
    assert!(off.abs() < 1e-4, "the asked point stands {off} mm off");
}

#[test]
fn a_z_plane_is_measured_from_the_plate_and_an_x_plane_from_the_centre() {
    let centre = Vec3::new(30.0, -12.0, 18.0);
    let mut state = tilted(Axis::Z, [0.0; 2]);
    state.height_mm = 4.0;
    assert_eq!(state.pivot_mm(centre), Vec3::new(30.0, -12.0, 4.0));
    state.axis = Axis::X;
    assert_eq!(state.pivot_mm(centre), Vec3::new(34.0, -12.0, 18.0));
}
