use core_engine::project::Link;
use printer_profiles::{Catalogue, ContactShape, SupportProfile};

use crate::scene::Scene;
use crate::settings::fixtures::writable;
use crate::supports::SupportTool;
use crate::supports::tests::one_supported_cube;

fn medium() -> SupportProfile {
    SupportProfile::shipped("medium").expect("the medium preset ships")
}

/// `profile` with a 2 mm ball for its tip.
fn balled(profile: &SupportProfile) -> SupportProfile {
    let mut ball = profile.clone();
    ball.tip.shape = ContactShape::Sphere;
    ball.tip.contact_diameter_mm = 2.0;
    ball
}

/// The default plate with one support in its group, the window's first look at `catalogue` taken.
fn looked_at(catalogue: &Catalogue) -> (SupportTool, Scene) {
    let mut tool = SupportTool::default();
    let mut scene = one_supported_cube();
    follow(&mut tool, catalogue, &mut scene);
    (tool, scene)
}

fn follow(tool: &mut SupportTool, catalogue: &Catalogue, scene: &mut Scene) {
    tool.follow_catalogue(catalogue, scene)
        .expect("profiles merge");
}

fn save(catalogue: &mut Catalogue, id: &str, profile: &SupportProfile) {
    catalogue
        .save_support(id, profile)
        .expect("the directory takes it");
}

/// BUG #270: a support profile saved in Settings never reached the plate's group built to it,
/// so a ball tip of 2 mm stood as the 0.3 mm one of before.
#[test]
fn a_profile_saved_in_settings_reaches_the_group_built_to_it() {
    let mut catalogue = writable("follow-saved");
    let (mut tool, mut scene) = looked_at(&catalogue);
    let ball = balled(&medium());
    save(&mut catalogue, "medium", &ball);

    follow(&mut tool, &catalogue, &mut scene);

    assert_eq!(
        tool.profile, ball,
        "the group in hand stands on the 2 mm ball"
    );
    assert_eq!(
        tool.table(),
        vec![ball],
        "and so does its entry in the table"
    );
}

#[test]
fn a_number_changed_on_the_plate_outlives_the_profile_saved_over_it() {
    let mut catalogue = writable("follow-kept");
    let (mut tool, mut scene) = looked_at(&catalogue);
    tool.profile.density = 1.5;
    save(&mut catalogue, "medium", &balled(&medium()));

    follow(&mut tool, &catalogue, &mut scene);

    assert_eq!(tool.profile.density, 1.5, "the plate's density 1.5 stays");
    assert_eq!(
        tool.profile.tip.contact_diameter_mm, 2.0,
        "the saved 2 mm comes"
    );
    assert!(!tool.is_behind(0, &catalogue));
}

#[test]
fn a_models_own_numbers_that_are_the_groups_again_are_let_go() {
    let mut catalogue = writable("follow-own");
    let (mut tool, mut scene) = looked_at(&catalogue);
    let ball = balled(&medium());
    scene.objects_mut()[0].own.supports.insert(0, ball.clone());
    save(&mut catalogue, "medium", &ball);

    follow(&mut tool, &catalogue, &mut scene);

    assert!(
        scene.objects()[0].own.supports.is_empty(),
        "the model's own ball is the group's now"
    );
}

#[test]
fn a_group_opened_on_an_older_profile_waits_to_be_updated() {
    let mut catalogue = writable("follow-opened");
    save(&mut catalogue, "medium", &balled(&medium()));
    let (mut tool, mut scene) = looked_at(&catalogue);
    tool.groups[0].link = Some(Link::to("medium", &medium()));
    let mut thicker = balled(&medium());
    thicker.middle.diameter_mm = 2.0;
    save(&mut catalogue, "medium", &thicker);

    follow(&mut tool, &catalogue, &mut scene);
    assert_eq!(
        tool.profile,
        medium(),
        "what stands is left as it was saved"
    );
    assert!(
        tool.is_behind(0, &catalogue),
        "and the picker offers the update"
    );

    tool.take_up_latest(0, &catalogue, &mut scene)
        .expect("profiles merge");
    assert_eq!(tool.profile, thicker);
    assert!(!tool.is_behind(0, &catalogue));
}

#[test]
fn a_group_nothing_stands_in_takes_up_its_profile_at_once() {
    let mut catalogue = writable("follow-empty");
    let ball = balled(&medium());
    save(&mut catalogue, "medium", &ball);
    let mut tool = SupportTool::default();
    let mut scene = Scene::default();

    follow(&mut tool, &catalogue, &mut scene);

    assert_eq!(
        tool.profile, ball,
        "an empty group has nothing to keep as it was"
    );
}

#[test]
fn a_run_places_into_the_group_linked_to_its_shape_whatever_it_is_called() {
    let mut catalogue = writable("follow-run");
    let (mut tool, mut scene) = looked_at(&catalogue);
    tool.groups[0].name = "Renamed".to_owned();
    let ball = balled(&medium());
    save(&mut catalogue, "medium", &ball);
    follow(&mut tool, &catalogue, &mut scene);

    let mut wanted: [Option<Link>; super::super::SHAPES] = Default::default();
    wanted[0] = Some(Link::to("medium", &ball));
    let groups = tool.groups_for(wanted, &mut scene);

    assert_eq!(groups[0], 0, "the run joins the group built to Medium");
    assert_eq!(tool.groups.len(), 1, "and makes no other");
    assert_eq!(tool.table()[0], ball);
}

#[test]
fn a_saved_automatic_profile_reaches_the_one_in_hand() {
    let mut catalogue = writable("follow-auto");
    let mut tool = SupportTool::default();
    tool.set_automatic(true, &catalogue);
    let mut scene = Scene::default();
    follow(&mut tool, &catalogue, &mut scene);
    let entry = catalogue
        .autos()
        .next()
        .expect("one automatic profile ships");
    let (id, mut auto) = (entry.id.clone(), entry.profile.clone());
    auto.density = 2.0;
    catalogue
        .save_auto(&id, &auto)
        .expect("the directory takes it");

    follow(&mut tool, &catalogue, &mut scene);

    assert_eq!(tool.auto.as_ref().map(|auto| auto.density), Some(2.0));
}
