use printer_profiles::{Catalogue, ContactShape, SupportProfile};

use super::super::tests::project;
use super::super::{Group, OwnSupportState};
use super::*;

/// The shipped catalogue over a directory of its own, which every write lands in.
fn writable(name: &str) -> Catalogue {
    let dir = std::env::temp_dir().join(format!("encrust-link-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Catalogue::with_root(&dir).expect("a missing directory reads as empty")
}

fn light() -> SupportProfile {
    SupportProfile::shipped("light").expect("the light preset ships")
}

/// Light saved again with a 2 mm ball for its tip.
fn ball_saved(catalogue: &mut Catalogue) -> SupportProfile {
    let mut ball = light();
    ball.tip.shape = ContactShape::Sphere;
    ball.tip.contact_diameter_mm = 2.0;
    catalogue
        .save_support("light", &ball)
        .expect("the directory takes it");
    ball
}

/// A project whose one group is built to Light as it ships.
fn on_light() -> Manifest {
    let mut manifest = project(2).manifest;
    manifest.supports.groups = vec![Group {
        name: "Light".to_owned(),
        profile: light(),
        link: Some(Link::to("light", &light())),
    }];
    manifest
}

#[test]
fn a_group_takes_up_the_profile_saved_since() {
    let mut catalogue = writable("follows");
    let ball = ball_saved(&mut catalogue);
    let mut manifest = on_light();
    let followed = follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    assert_eq!(followed, [0]);
    let group = &manifest.supports.groups[0];
    assert_eq!(group.profile, ball, "the group is built to the 2 mm ball");
    assert_eq!(group.link.as_ref().map(|link| &link.base), Some(&ball));
}

#[test]
fn an_edit_made_on_the_plate_outlives_the_profile_saved_since() {
    let mut catalogue = writable("keeps");
    ball_saved(&mut catalogue);
    let mut manifest = on_light();
    manifest.supports.groups[0].profile.density = 1.5;
    follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    let profile = &manifest.supports.groups[0].profile;
    assert_eq!(profile.density, 1.5, "the plate's density 1.5 stays");
    assert_eq!(
        profile.tip.contact_diameter_mm, 2.0,
        "the saved 2 mm contact comes"
    );
}

#[test]
fn a_models_own_numbers_follow_and_go_once_they_are_the_groups() {
    let mut catalogue = writable("own");
    ball_saved(&mut catalogue);
    let mut manifest = on_light();
    let mut edited = light();
    edited.clearance_mm = 0.9;
    manifest.objects[0].own_supports = vec![OwnSupportState {
        group: 0,
        profile: edited,
    }];
    manifest.objects[1].own_supports = vec![OwnSupportState {
        group: 0,
        profile: light(),
    }];
    follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    let own = &manifest.objects[0].own_supports;
    assert_eq!(own.len(), 1, "the first model keeps its clearance");
    assert_eq!(own[0].profile.clearance_mm, 0.9);
    assert_eq!(own[0].profile.tip.contact_diameter_mm, 2.0);
    assert!(
        manifest.objects[1].own_supports.is_empty(),
        "the second model's own numbers were the group's, so they go"
    );
}

#[test]
fn a_group_level_with_its_profile_is_left_alone() {
    let catalogue = writable("level");
    let mut manifest = on_light();
    manifest.supports.groups[0].profile.density = 1.5;
    let followed = follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    assert!(followed.is_empty());
    assert_eq!(manifest.supports.groups[0].profile.density, 1.5);
}

#[test]
fn an_older_group_links_by_its_numbers_else_by_its_name() {
    let catalogue = writable("older");
    let mut profile = light();
    let by_numbers = link_of(&profile, &catalogue).map(|link| link.id);
    assert_eq!(by_numbers.as_deref(), Some("light"));

    profile.density = 3.0;
    let by_name = link_of(&profile, &catalogue).expect("Light is named");
    assert_eq!(by_name.id, "light");
    assert!(
        by_name.is_behind(&light()),
        "its own numbers are the base, so the profile reads as moved on"
    );

    profile.name = "Nothing shipped".to_owned();
    assert!(link_of(&profile, &catalogue).is_none());
}

#[test]
fn a_group_named_for_its_profile_takes_up_the_profiles_new_name() {
    let mut catalogue = writable("renamed");
    let mut renamed = light();
    renamed.name = "Light ball".to_owned();
    catalogue
        .save_support("light", &renamed)
        .expect("the directory takes it");
    let mut manifest = on_light();
    follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    assert_eq!(manifest.supports.groups[0].name, "Light ball");
}

#[test]
fn a_group_named_on_the_plate_keeps_its_name() {
    let mut catalogue = writable("named");
    ball_saved(&mut catalogue);
    let mut manifest = on_light();
    manifest.supports.groups[0].name = "Feet".to_owned();
    follow_profiles(&mut manifest, &catalogue).expect("profiles merge");
    assert_eq!(manifest.supports.groups[0].name, "Feet");
}
