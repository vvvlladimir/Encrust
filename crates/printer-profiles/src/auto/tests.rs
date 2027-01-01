use super::*;

const SHIPPED: &str = include_str!("../../../../assets/profiles/auto/default.toml");

fn shipped() -> AutoProfile {
    AutoProfile::from_toml_str(SHIPPED, Path::new("auto/default.toml"))
        .expect("the shipped profile reads")
}

fn with(edit: &str) -> Result<AutoProfile, ProfileError> {
    let source = SHIPPED.replace("island_area_mm2 = [2.4, 3.2]", edit);
    AutoProfile::from_toml_str(&source, Path::new("auto/odd.toml"))
}

#[test]
fn the_shipped_profile_is_read_by_its_id() {
    assert_eq!(AutoProfile::shipped("default").ok(), Some(shipped()));
}

#[test]
fn an_id_nothing_ships_is_unknown() {
    assert!(matches!(
        AutoProfile::shipped("nobodys"),
        Err(ProfileError::Unknown { .. })
    ));
}

#[test]
fn a_share_is_held_by_the_last_shape_it_reaches() {
    let auto = shipped();
    let sizes: Vec<usize> = [0.0, 99.0, 100.0, 499.0, 500.0, 5000.0]
        .into_iter()
        .map(|share| auto.share_size(share))
        .collect();
    assert_eq!(
        sizes,
        [0, 0, 1, 1, 2, 2],
        "thresholds 100 and 500 mm³ as shipped"
    );
}

#[test]
fn a_profile_saved_before_shares_reads_the_shipped_ones() {
    let source = SHIPPED.replace("share_mm3 = [100.0, 500.0]", "");
    let auto = AutoProfile::from_toml_str(&source, Path::new("auto/old.toml"))
        .expect("a field it lacks is read as shipped");
    assert_eq!(auto.share_mm3, shipped().share_mm3);
}

#[test]
fn placing_numbers_go_onto_a_shape_and_come_back() {
    let mut auto = shipped();
    let mut placing =
        auto.placing_with(&SupportProfile::shipped("heavy").expect("the heavy preset ships"));
    assert_eq!(placing.contact_spacing_mm, 3.0);
    assert_eq!(
        placing.middle,
        SupportProfile::shipped("heavy")
            .expect("the heavy preset ships")
            .middle,
        "the shape is kept"
    );
    placing.density = 2.0;
    auto.take_placing(&placing);
    assert_eq!(auto.density, 2.0);
}

#[test]
fn a_step_too_small_is_no_step_and_a_larger_one_takes_a_heavier_shape() {
    let auto = shipped();
    let sizes: Vec<Option<usize>> = [0.05, 0.1, 6.9, 7.0, 12.0, 50.0]
        .into_iter()
        .map(|mm3| auto.step_size(mm3))
        .collect();
    assert_eq!(
        sizes,
        [None, Some(0), Some(0), Some(1), Some(2), Some(2)],
        "thresholds 0.1, 7 and 12 mm³ as shipped"
    );
}

#[test]
fn thresholds_that_fall_are_out_of_order() {
    assert!(matches!(
        with("island_area_mm2 = [3.2, 2.4]"),
        Err(ProfileError::OutOfOrder { .. })
    ));
}

#[test]
fn a_negative_threshold_is_refused() {
    assert!(matches!(
        with("island_area_mm2 = [-1.0, 2.4]"),
        Err(ProfileError::Negative { .. })
    ));
}

#[test]
fn a_threshold_past_the_most_its_field_takes_is_refused() {
    assert!(matches!(
        with("island_area_mm2 = [2.4, 1e30]"),
        Err(ProfileError::OutOfRange {
            field: "island_area_mm2",
            ..
        })
    ));
}

#[test]
fn an_overhang_past_a_right_angle_is_refused() {
    let source = SHIPPED.replace("max_overhang_deg = 45.0", "max_overhang_deg = 120.0");
    assert!(matches!(
        AutoProfile::from_toml_str(&source, Path::new("auto/odd.toml")),
        Err(ProfileError::OutOfRange { .. })
    ));
}

#[test]
fn the_shipped_profile_sizes_into_shapes_that_ship() {
    let catalogue = Catalogue::bundled().expect("the shipped catalogue loads");
    let shapes = shipped()
        .shapes_in(&catalogue)
        .expect("every shape it names ships");
    let auto = shipped();
    let found: Vec<String> = auto
        .every_shape()
        .map(|id| catalogue.support(id).expect("ships").profile.name.clone())
        .collect();
    assert_eq!(shapes.map(|shape| shape.name).to_vec(), found);
}

#[test]
fn a_shape_the_catalogue_lacks_is_unknown() {
    let catalogue = Catalogue::bundled().expect("the shipped catalogue loads");
    let mut auto = shipped();
    auto.steady_shape = "no-such-shape".to_owned();
    assert!(matches!(
        auto.shapes_in(&catalogue),
        Err(ProfileError::Unknown { .. })
    ));
}

#[test]
fn a_spacing_of_zero_is_refused() {
    let source = SHIPPED.replace("contact_spacing_mm = 3.0", "contact_spacing_mm = 0.0");
    assert!(matches!(
        AutoProfile::from_toml_str(&source, Path::new("auto/odd.toml")),
        Err(ProfileError::OutOfRange { .. })
    ));
}

#[test]
fn an_edge_offset_is_none_unstated_and_refused_past_half_the_spacing() {
    let mut auto = shipped();
    assert_eq!(auto.edge_offset_mm, 0.0);
    auto.edge_offset_mm = 1.6;
    let source = toml::to_string(&auto).expect("a profile serialises");
    assert!(matches!(
        AutoProfile::from_toml_str(&source, Path::new("auto/odd.toml")),
        Err(ProfileError::OutOfRange {
            field: "edge_offset_mm",
            ..
        })
    ));
}

#[test]
fn an_edge_offset_goes_onto_a_shape_and_comes_back() {
    let mut auto = shipped();
    let shape = SupportProfile::shipped("heavy").expect("the heavy preset ships");
    let mut placing = auto.placing_with(&shape);
    placing.edge_offset_mm = 0.7;
    auto.take_placing(&placing);
    assert_eq!(auto.placing_with(&shape).edge_offset_mm, 0.7);
}
