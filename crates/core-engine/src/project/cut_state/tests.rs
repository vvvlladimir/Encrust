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
