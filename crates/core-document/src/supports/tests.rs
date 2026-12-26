use core_edit::Edit;
use core_engine::project::HollowState;
use core_engine::project::{Group, Link, ObjectSupportState, Project, load};
use core_geometry::{Region, Vec3};
use core_supports::SupportTree;
use core_volume::{HollowMode, InfillSettings};

use printer_profiles::{Catalogue, ProfileError, SupportProfile};

use super::groups::sized_plan;
use super::*;
use crate::apply::apply;
use crate::fixtures::{cube, cube_of};

const CUBE: ObjectId = ObjectId(1);

fn supports(profile: Option<&str>, at_mm: Vec<Vec3>, only_at: bool) -> Edit {
    Edit::Supports {
        object: CUBE,
        profile: profile.map(str::to_owned),
        at_mm,
        only_at,
        cavity: false,
        shown_at: Vec::new(),
        clean_surface: false,
        anew: false,
    }
}

fn bare_cube() -> Project {
    let mut project = cube();
    project.manifest.objects[0].supports = ObjectSupportState::default();
    project
}

fn lifted_cube(lift_mm: f32) -> Document {
    let mut project = bare_cube();
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, lift_mm);
    Document::from_project(project)
}

fn tip_contacts(document: &Document) -> Vec<Vec3> {
    let (state, _) = document.object(CUBE).expect("the cube stays");
    let matrix = state.transform.to_matrix();
    state
        .supports
        .grown
        .iter()
        .flat_map(SupportTree::contacts)
        .map(|contact| matrix.transform_point3(contact))
        .collect()
}

#[test]
fn a_cube_lifted_off_the_plate_gets_trees_on_its_underside() {
    let mut document = lifted_cube(5.0);

    let applied = apply(
        &mut document,
        &supports(Some("medium"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("a lifted cube is supported");

    let tips = tip_contacts(&document);
    assert!(!tips.is_empty(), "grown trees stand: {applied:?}");
    for tip in &tips {
        assert!(
            (tip.z - 5.0).abs() < 1e-3,
            "every tip's contact is on the underside at z 5, got {tip}"
        );
    }
}

#[test]
fn a_cube_standing_on_the_plate_needs_no_supports() {
    let mut document = Document::from_project(bare_cube());

    apply(
        &mut document,
        &supports(Some("medium"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("a standing cube is supported with nothing");

    assert!(tip_contacts(&document).is_empty(), "nothing needs holding");
}

#[test]
fn a_point_alone_gets_one_contact_on_the_nearest_surface() {
    let mut document = lifted_cube(5.0);

    apply(
        &mut document,
        &supports(Some("medium"), vec![Vec3::new(5.0, 5.0, 4.0)], true),
        Cancel::never(),
    )
    .expect("a point under the cube is supported");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    let [point] = &state.supports.points[..] else {
        panic!("one point placed, got {:?}", state.supports.points);
    };
    let at = point.contact + Vec3::new(0.0, 0.0, 5.0);
    assert!(
        at.abs_diff_eq(Vec3::new(5.0, 5.0, 5.0), 1e-3),
        "the contact is at (5, 5, 5) within 1e-3, got {at}"
    );
}

fn points_within(document: &Document, at: Vec3, radius_mm: f32) -> usize {
    let (state, _) = document.object(CUBE).expect("the cube stays");
    let lift = Vec3::new(0.0, 0.0, 5.0);
    let near =
        |point: &&core_supports::SupportPoint| (point.contact + lift).distance(at) <= radius_mm;
    state.supports.points.iter().filter(near).count()
}

#[test]
fn a_point_asked_stands_before_the_run_as_a_seed() {
    let mut document = lifted_cube(5.0);
    let at = Vec3::new(5.0, 5.0, 5.0);

    apply(
        &mut document,
        &supports(Some("medium"), vec![at], false),
        Cancel::never(),
    )
    .expect("a point under the cube is supported");

    assert_eq!(
        points_within(&document, at, 2.0),
        1,
        "one contact within 2 mm of (5, 5, 5): the run keeps off the point asked, not a second beside it"
    );
}

fn underside_painted_shown(lift_mm: f32) -> Document {
    let mut project = bare_cube();
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, lift_mm);
    let source = &project.models[0].source;
    let mut shown = Region::default();
    for (at, face) in source.faces.iter().enumerate() {
        if face
            .iter()
            .all(|vertex| source.vertices[*vertex as usize].z == 0.0)
        {
            shown.set(at, true);
        }
    }
    project.manifest.objects[0].shown_painted = shown;
    Document::from_project(project)
}

fn contacts_with(mut document: Document, clean_surface: bool) -> usize {
    let mut edit = supports(Some("medium"), Vec::new(), false);
    if let Edit::Supports {
        clean_surface: flag,
        ..
    } = &mut edit
    {
        *flag = clean_surface;
    }
    apply(&mut document, &edit, Cancel::never()).expect("a lifted cube is supported");
    let (state, _) = document.object(CUBE).expect("the cube stays");
    state.supports.points.len()
}

#[test]
fn a_painted_shown_side_is_read_only_for_a_clean_surface() {
    let unpainted = contacts_with(lifted_cube(5.0), false);
    let ignored = contacts_with(underside_painted_shown(5.0), false);
    let read = contacts_with(underside_painted_shown(5.0), true);

    assert_eq!(
        ignored, unpainted,
        "painted side unread: {unpainted} contacts"
    );
    assert!(
        read < unpainted,
        "painted side read: {read} contacts, fewer than {unpainted}"
    );
}

#[test]
fn auto_sizes_the_trees_of_a_lifted_cube_by_what_each_holds() {
    let mut document = lifted_cube(5.0);

    let applied = apply(
        &mut document,
        &supports(Some("auto"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("the shipped automatic profile sizes the run");

    let tips = tip_contacts(&document);
    assert!(!tips.is_empty(), "grown trees stand: {applied:?}");
    for tip in &tips {
        assert!(
            (tip.z - 5.0).abs() < 1e-3,
            "every tip's contact is on the underside at z 5, got {tip}"
        );
    }
}

#[test]
fn a_profile_that_is_neither_shipped_nor_auto_names_itself() {
    let mut document = lifted_cube(5.0);

    let error = apply(
        &mut document,
        &supports(Some("no-such-preset"), Vec::new(), false),
        Cancel::never(),
    )
    .expect_err("an unknown preset is refused");

    assert_eq!(error, ApplyError::NoProfile("no-such-preset".to_owned()));
}

fn hollow_lifted_cube() -> Document {
    let mut project = cube_of(20.0);
    project.manifest.objects[0].supports = ObjectSupportState::default();
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, 5.0);
    let mut document = Document::from_project(project);
    let hollow = Edit::Hollow {
        object: CUBE,
        settings: HollowState {
            thickness_mm: 2.0,
            mode: HollowMode::Internal,
            precision: 1.0,
            infill_on: false,
            infill: InfillSettings::default(),
            open_floor: false,
            solid_under_mm: None,
        },
        keep_solid: Vec::new(),
        keep_solid_reach_mm: None,
    };
    apply(&mut document, &hollow, Cancel::never()).expect("a 20 mm cube has room for a 2 mm wall");
    document
}

fn auto(cavity: bool, shown_at: Vec<ShownAt>) -> Edit {
    Edit::Supports {
        object: CUBE,
        profile: Some("auto".to_owned()),
        at_mm: Vec::new(),
        only_at: false,
        cavity,
        shown_at,
        clean_surface: false,
        anew: false,
    }
}

#[test]
fn a_hollow_cube_gets_contacts_in_its_cavity_only_when_asked() {
    let inside = |document: &Document| {
        tip_contacts(document)
            .iter()
            .filter(|tip| tip.z > 7.0 + 1e-3)
            .count()
    };
    let mut outside_only = hollow_lifted_cube();
    let mut with_inside = hollow_lifted_cube();

    apply(&mut outside_only, &auto(false, Vec::new()), Cancel::never())
        .expect("the outside is held");
    apply(&mut with_inside, &auto(true, Vec::new()), Cancel::never()).expect("the cavity is held");

    assert_eq!(
        inside(&outside_only),
        0,
        "without `cavity` nothing stands above the wall's floor at z 7"
    );
    assert!(
        inside(&with_inside) > 0,
        "the cavity's ceiling at z 5 + 18 = 23 is held up"
    );
}

#[test]
fn a_stroke_over_the_underside_leaves_fewer_contacts_within_its_radius() {
    let (centre, radius_mm) = (Vec3::new(5.0, 5.0, 5.0), 3.0);
    let within = |document: &Document| {
        tip_contacts(document)
            .iter()
            .filter(|tip| tip.distance(centre) <= radius_mm)
            .count()
    };
    let mut plain = lifted_cube(5.0);
    let mut shown = lifted_cube(5.0);
    let stroke = auto(
        false,
        vec![ShownAt {
            at_mm: centre,
            radius_mm,
        }],
    );

    apply(&mut plain, &auto(false, Vec::new()), Cancel::never()).expect("the cube is supported");
    apply(&mut shown, &stroke, Cancel::never()).expect("the cube is supported");

    let (before, after) = (within(&plain), within(&shown));
    assert_eq!(
        (before, after),
        (3, 2),
        "a stroke at {centre} of radius {radius_mm} takes the contacts within it from 3 to 2"
    );
}

#[test]
fn supports_written_and_read_back_keep_their_trees() {
    let mut document = lifted_cube(5.0);
    apply(
        &mut document,
        &supports(Some("medium"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("a lifted cube is supported");
    let tips = tip_contacts(&document).len();
    assert!(tips > 0, "the lifted cube has grown trees to keep");
    let path = std::env::temp_dir().join(format!("{}-supported.encrust", std::process::id()));

    core_engine::project::save(&path, &document.into_project()).expect("the plate is written");
    let read = load(&path).expect("the plate reads back");
    std::fs::remove_file(&path).expect("the file is there to remove");

    let kept: usize = read.manifest.objects[0]
        .supports
        .grown
        .iter()
        .map(|tree| tree.contacts().count())
        .sum();
    assert_eq!(kept, tips, "the trees come back with every tip");
}

#[test]
fn a_run_already_stopped_is_cancelled_and_leaves_the_plate() {
    let mut document = lifted_cube(5.0);
    let stopped = || true;

    let error = apply(
        &mut document,
        &supports(Some("medium"), Vec::new(), false),
        Cancel::when(&stopped),
    )
    .expect_err("a stopped run lands nothing");

    assert_eq!(error, ApplyError::Cancelled);
    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert!(state.supports.points.is_empty(), "no point was kept");
}

#[test]
fn supports_for_an_object_not_on_the_plate_name_it() {
    let mut document = lifted_cube(5.0);
    let edit = Edit::Supports {
        object: ObjectId(99),
        profile: None,
        at_mm: Vec::new(),
        only_at: false,
        cavity: false,
        shown_at: Vec::new(),
        clean_surface: false,
        anew: false,
    };

    let error = apply(&mut document, &edit, Cancel::never()).expect_err("no such object");

    assert_eq!(error, ApplyError::NoObject(ObjectId(99)));
}

#[test]
fn an_active_group_missing_from_the_table_falls_back_to_the_first() {
    let mut project = bare_cube();
    project.manifest.supports.active = 99;
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, 5.0);
    let mut document = Document::from_project(project);

    apply(
        &mut document,
        &supports(None, vec![Vec3::new(5.0, 5.0, 4.0)], true),
        Cancel::never(),
    )
    .expect("the first group takes the point");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert_eq!(state.supports.points[0].group, 0);
}

fn mine() -> Group {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    "mine".clone_into(&mut profile.name);
    profile.middle.diameter_mm = 0.6;
    Group {
        name: "mine".to_owned(),
        profile,
        link: None,
    }
}

#[test]
fn a_name_the_plate_has_a_group_for_builds_to_it_and_leaves_it_active() {
    let mut project = bare_cube();
    project.manifest.supports.groups.push(mine());
    project.manifest.objects[0].transform.translation = Vec3::new(0.0, 0.0, 5.0);
    let mut document = Document::from_project(project);

    apply(
        &mut document,
        &supports(Some("mine"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("the plate's own group builds the run");

    let plate = document.support_state();
    assert_eq!(plate.groups[usize::from(plate.active)].name, "mine");
    let (state, _) = document.object(CUBE).expect("the cube stays");
    let tips: Vec<f32> = state
        .supports
        .grown
        .iter()
        .flat_map(|tree| tree.nodes().iter().filter(|node| node.point.is_some()))
        .map(|node| node.radius_mm)
        .collect();
    assert!(!tips.is_empty(), "the lifted cube is held up");
    for radius in tips {
        assert!(
            (radius - 0.3).abs() < 1e-6,
            "every tip's neck is the group's 0.6 mm pillar, radius 0.3, got {radius}"
        );
    }
}

#[test]
fn auto_sizes_into_the_plates_group_of_a_shape_name_where_it_has_one() {
    let catalogue = Catalogue::bundled().expect("the shipped catalogue reads");
    let auto = catalogue
        .autos()
        .next()
        .expect("one automatic profile ships");
    let [lightest, medium, ..] = auto.profile.shapes_in(&catalogue).expect("its shapes ship");
    let mut own = lightest.clone();
    own.middle.diameter_mm = 0.6;
    let groups = [Group {
        name: own.name.clone(),
        profile: own,
        link: None,
    }];

    let plan =
        sized_plan(Ok(catalogue.clone()), (None, &groups), &lightest).expect("the plan sizes");

    let table = plan.table();
    assert!(
        (table[0].pillar_radius_mm() - 0.3).abs() < 1e-6,
        "the lightest shape is the plate's group, pillar radius 0.3, got {}",
        table[0].pillar_radius_mm()
    );
    assert_eq!(
        table[1], medium,
        "a shape the plate has no group for stays the shipped one"
    );
}

#[test]
fn auto_sizes_into_the_group_linked_to_a_shape_whatever_its_name() {
    let catalogue = Catalogue::bundled().expect("the shipped catalogue reads");
    let auto = catalogue
        .autos()
        .next()
        .expect("one automatic profile ships");
    let [lightest, ..] = auto.profile.shapes_in(&catalogue).expect("its shapes ship");
    let mut own = lightest.clone();
    own.middle.diameter_mm = 0.6;
    own.name = "Renamed".to_owned();
    let stale = Group {
        name: lightest.name.clone(),
        profile: SupportProfile::shipped("heavy").expect("the heavy preset ships"),
        link: Some(Link::to("heavy", &lightest)),
    };
    let linked = Group {
        name: own.name.clone(),
        link: Some(Link::to(&auto.profile.shapes[0], &lightest)),
        profile: own,
    };

    let plan = sized_plan(Ok(catalogue.clone()), (None, &[stale, linked]), &lightest)
        .expect("the plan sizes");

    assert!(
        (plan.table()[0].pillar_radius_mm() - 0.3).abs() < 1e-6,
        "the lightest shape is the group linked to it, pillar radius 0.3, not the one of its name"
    );
}

#[test]
fn a_name_neither_on_the_plate_nor_shipped_is_refused_with_groups_present() {
    let mut project = bare_cube();
    project.manifest.supports.groups.push(mine());
    let mut document = Document::from_project(project);

    let error = apply(
        &mut document,
        &supports(Some("yours"), Vec::new(), false),
        Cancel::never(),
    )
    .expect_err("no group and no preset by that name");

    assert_eq!(error, ApplyError::NoProfile("yours".to_owned()));
}

/// The lifted cube on a plate whose raft is `raft_mm` thick.
fn cube_over_a_raft(raft_mm: f32) -> Document {
    let mut project = lifted_cube(5.0).into_project();
    project.manifest.supports.raft = Some(printer_profiles::Raft {
        enabled: true,
        thickness_mm: raft_mm,
        ..Default::default()
    });
    Document::from_project(project)
}

fn stands_at_mm(document: &Document) -> (f32, f32) {
    let (state, _) = document.object(CUBE).expect("the cube stays");
    (state.transform.translation.z, state.supports.raft_lift_mm)
}

#[test]
fn supports_over_a_raft_stand_the_model_up_by_it_once() {
    let mut document = cube_over_a_raft(1.5);
    let medium = supports(Some("medium"), Vec::new(), false);
    let applied = apply(&mut document, &medium, Cancel::never()).expect("a cube is supported");
    let (z, raft_mm) = stands_at_mm(&document);
    assert!((z - 6.5).abs() < 1e-4, "5 mm and the 1.5 mm raft, not {z}");
    assert!((raft_mm - 1.5).abs() < 1e-6);

    let Report::Supported { contacts_mm, .. } = applied.report else {
        panic!("a supports run answers its supports");
    };
    assert!(!tip_contacts(&document).is_empty(), "the trees grew again");
    let lowest_mm = contacts_mm
        .iter()
        .map(|at| at.z)
        .fold(f32::INFINITY, f32::min);
    // An automatic contact is found at the middle of its analysis layer, half of one away.
    assert!(
        (lowest_mm - 6.5).abs() < core_engine::ANALYSIS_LAYER_MM,
        "the report counts them where the cube stands now, not at {lowest_mm}"
    );

    let side = supports(None, vec![Vec3::new(5.0, 5.0, z)], true);
    apply(&mut document, &side, Cancel::never()).expect("a point is added");
    assert!(
        (stands_at_mm(&document).0 - 6.5).abs() < 1e-4,
        "lifted once"
    );
}

#[test]
fn a_supported_cube_scaled_keeps_its_points_and_grows_its_trees_again() {
    let mut document = lifted_cube(5.0);
    apply(
        &mut document,
        &supports(Some("medium"), Vec::new(), false),
        Cancel::never(),
    )
    .expect("a lifted cube is supported");

    let scale = Edit::Scale {
        object: CUBE,
        factors: Vec3::splat(2.0),
    };
    apply(&mut document, &scale, Cancel::never()).expect("the cube scales");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert!(
        state.supports.grown.is_empty(),
        "trees grown at scale 1 are dropped to grow again at scale 2"
    );
    assert!(
        !state.supports.points.is_empty(),
        "the contact points stay, to grow from"
    );
}

/// `asked`, a supports edit, standing its supports in place of the ones there.
fn stood_anew(mut asked: Edit) -> Edit {
    if let Edit::Supports { anew, .. } = &mut asked {
        *anew = true;
    }
    asked
}

/// The lifted cube on frozen trees alone, and how many.
fn frozen_cube() -> (Document, usize) {
    let mut document = lifted_cube(5.0);
    let medium = supports(Some("medium"), Vec::new(), false);
    apply(&mut document, &medium, Cancel::never()).expect("a lifted cube is supported");
    let mut project = document.into_project();
    let held = &mut project.manifest.objects[0].supports;
    held.frozen = std::mem::take(&mut held.grown);
    held.points.clear();
    let frozen = held.frozen.len();
    (Document::from_project(project), frozen)
}

#[test]
fn frozen_trees_on_a_cube_tipped_over_thaw_to_grow_again() {
    let (mut document, _) = frozen_cube();

    let tip = Edit::Rotate {
        object: CUBE,
        degrees: Vec3::new(90.0, 0.0, 0.0),
    };
    apply(&mut document, &tip, Cancel::never()).expect("the cube turns");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert!(
        state.supports.frozen.is_empty(),
        "a tilt thaws every frozen tree, {} left",
        state.supports.frozen.len()
    );
    assert!(
        !state.supports.points.is_empty(),
        "the thawed trees' tips are points to grow from"
    );
}

fn plate_points(document: &Document) -> Vec<Vec3> {
    let (state, _) = document.object(CUBE).expect("the cube stays");
    let matrix = state.transform.to_matrix();
    (state.supports.points.iter())
        .map(|point| matrix.transform_point3(point.contact))
        .collect()
}

#[test]
fn supports_asked_anew_after_a_turn_keep_no_contact_from_the_old_pose() {
    let mut document = lifted_cube(5.0);
    let medium = supports(Some("medium"), Vec::new(), false);
    apply(&mut document, &medium, Cancel::never()).expect("a lifted cube is supported");
    let turn = Edit::Rotate {
        object: CUBE,
        degrees: Vec3::new(90.0, 0.0, 0.0),
    };
    let lift = Edit::Move {
        object: CUBE,
        by_mm: Vec3::new(0.0, 0.0, 5.0),
    };
    for edit in [&turn, &lift] {
        apply(&mut document, edit, Cancel::never()).expect("the cube turns and lifts");
    }
    let again = stood_anew(medium);
    apply(&mut document, &again, Cancel::never()).expect("the turned cube is supported");

    let points = plate_points(&document);
    let lowest = points.iter().map(|at| at.z).fold(f32::INFINITY, f32::min);
    assert!(!points.is_empty(), "the turned cube stands on supports");
    for at in &points {
        assert!(
            (at.z - lowest).abs() < 1e-3,
            "every contact is on the new underside at z {lowest}, got {at}"
        );
    }
}

#[test]
fn a_catalogue_that_cannot_be_read_is_its_own_error_not_a_missing_automatic_profile() {
    let broken = Err(ProfileError::BadId { id: "x".to_owned() });

    let error = sized_plan(broken, (None, &[]), &SupportProfile::default())
        .expect_err("no catalogue, no sizes");

    assert!(matches!(error, ApplyError::BadCatalogue(_)), "{error:?}");
}

#[test]
fn supports_asked_anew_replace_the_frozen_trees() {
    let (mut document, _) = frozen_cube();
    let again = stood_anew(supports(Some("medium"), Vec::new(), false));
    apply(&mut document, &again, Cancel::never()).expect("the cube is supported anew");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    let frozen = state.supports.frozen.len();
    assert_eq!(
        frozen, 0,
        "no frozen tree outlives a stand anew, {frozen} left"
    );
    assert!(
        !state.supports.grown.is_empty(),
        "the cube stands on new trees"
    );
}

#[test]
fn supports_added_beside_keep_the_frozen_trees() {
    let (mut document, frozen) = frozen_cube();
    let side = supports(None, vec![Vec3::new(5.0, 5.0, 4.0)], true);
    apply(&mut document, &side, Cancel::never()).expect("a point is added");

    let (state, _) = document.object(CUBE).expect("the cube stays");
    assert_eq!(state.supports.frozen.len(), frozen, "the frozen trees stay");
    assert_eq!(state.supports.points.len(), 1, "the point asked stands");
}
