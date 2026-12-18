use core_engine::project::{read_from, write_to};

use super::*;

/// A 30 mm cube with a hole drilled at each of `(x, y)` on its top, far enough apart that no
/// plug reaches another's hole.
fn drained_at(points: &[(f32, f32)]) -> Document {
    let mut document = Document::from_project(cube_of(30.0));
    drill(&mut document, points);
    document
}

fn drill(document: &mut Document, points: &[(f32, f32)]) {
    let edit = Edit::Drain {
        object: CUBE,
        at_mm: (points.iter())
            .map(|&(x, y)| Vec3::new(x, y, 30.5))
            .collect(),
        size: HoleSize::default(),
        kind: HoleKind::default(),
        auto: false,
        vent: false,
    };
    apply(document, &edit, Cancel::never()).expect("the holes drill");
}

fn plugged(document: &mut Document, gap_mm: f32) -> Applied {
    let edit = Edit::Plugs {
        object: CUBE,
        gap_mm,
        plate_mm: None,
        low_mm: [0.0, 0.0],
    };
    apply(document, &edit, Cancel::never()).expect("the plugs are cut")
}

fn plug_roles(document: &Document) -> Vec<Vec<PieceRole>> {
    let mut roles: Vec<Vec<PieceRole>> = (document.ids().into_iter())
        .filter_map(|id| document.object(id))
        .filter(|(state, _)| state.plug_of.is_some())
        .map(|(state, _)| state.roles.clone())
        .collect();
    roles.sort_by_key(|roles| format!("{roles:?}"));
    roles
}

#[test]
fn plugs_asked_again_for_the_same_holes_are_all_kept() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    let first = plugged(&mut document, 0.1);

    let again = plugged(&mut document, 0.1);

    assert!(again.added.is_empty(), "nothing is cut again");
    assert!(again.removed.is_empty(), "nothing is taken off");
    assert!(matches!(again.report, Report::Plugged { plugs: 2, .. }));
    for (plug, _) in &first.added {
        assert!(
            document.object(*plug).is_some(),
            "plug {plug:?} still stands"
        );
    }
}

#[test]
fn a_hole_drilled_far_off_gets_its_plug_and_keeps_the_others() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    let first = plugged(&mut document, 0.1);
    drill(&mut document, &[(15.0, 25.0)]);

    let again = plugged(&mut document, 0.1);

    let roles: Vec<Role> = again.added.iter().map(|(_, role)| *role).collect();
    assert_eq!(
        roles,
        [Role::Made(PieceRole::Plug(3))],
        "only the new hole's"
    );
    assert!(again.removed.is_empty(), "the plugs laid before stay");
    assert!(
        first
            .added
            .iter()
            .all(|(id, _)| document.object(*id).is_some())
    );
}

#[test]
fn a_new_gap_cuts_every_plug_again() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    let first = plugged(&mut document, 0.1);

    let again = plugged(&mut document, 0.2);

    let before: Vec<ObjectId> = first.added.iter().map(|(id, _)| *id).collect();
    assert_eq!(again.removed, before, "both plugs laid before go");
    assert_eq!(again.added.len(), 2, "both are cut again");
}

#[test]
fn a_kept_plug_answers_the_hole_it_now_closes() {
    let mut document = drained_at(&[(5.0, 15.0)]);
    plugged(&mut document, 0.1);
    // No edit puts a new hole before the others, so the file is changed to.
    let index = document.ids().iter().position(|id| *id == CUBE);
    let mut project = document.into_project();
    let state = &mut project.manifest.objects[index.expect("the cube stands")];
    let first = state.hollow.drains[0];
    let far = DrainHole {
        at: Vec3::new(25.0, 15.0, 30.0),
        ..first
    };
    state.hollow.drains = vec![far, first];
    let mut document = Document::from_project(project);

    let again = plugged(&mut document, 0.1);

    let roles: Vec<Role> = again.added.iter().map(|(_, role)| *role).collect();
    assert_eq!(
        roles,
        [Role::Made(PieceRole::Plug(1))],
        "the new first hole's"
    );
    let standing = plug_roles(&document);
    assert!(
        standing
            .iter()
            .any(|roles| roles.last() == Some(&PieceRole::Plug(2))),
        "the kept plug is named after hole 2 now, got {standing:?}"
    );
}

#[test]
fn what_plugs_were_cut_for_is_saved_and_keeps_them_after_reading() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    plugged(&mut document, 0.1);
    let mut bytes = std::io::Cursor::new(Vec::new());
    write_to(&mut bytes, &document.into_project()).expect("the project writes");
    bytes.set_position(0);
    let mut read = Document::from_project(read_from(bytes).expect("the project reads"));

    let again = plugged(&mut read, 0.1);

    assert!(
        again.added.is_empty() && again.removed.is_empty(),
        "all kept"
    );
}

#[test]
fn a_file_saying_nothing_of_its_plugs_cuts_them_all_again() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    plugged(&mut document, 0.1);
    let mut project = document.into_project();
    for object in &mut project.manifest.objects {
        object.plugs_laid = None;
    }
    let mut document = Document::from_project(project);

    let again = plugged(&mut document, 0.1);

    assert_eq!((again.removed.len(), again.added.len()), (2, 2));
}

#[test]
fn a_copy_leaves_bare_the_holes_its_original_left_bare() {
    let mut document = drained_at(&[(5.0, 15.0)]);
    plugged(&mut document, 0.1);
    drill(&mut document, &[(25.0, 15.0)]);
    let mut project = document.into_project();
    let cube = (project.manifest.objects.iter_mut())
        .find(|object| object.id == CUBE)
        .expect("the cube");
    let laid = cube.plugs_laid.as_mut().expect("its plugs were laid");
    let bare = *cube.hollow.drains.last().expect("the hole drilled last");
    laid.unplugged.push(bare);
    let mut document = Document::from_project(project);
    let duplicate = Edit::Duplicate {
        object: CUBE,
        offset_mm: Vec3::new(40.0, 0.0, 0.0),
    };
    let copy = apply(&mut document, &duplicate, Cancel::never()).expect("the cube copies");
    let (copy, _) = copy.added[0];

    let edit = Edit::Plugs {
        object: copy,
        gap_mm: 0.1,
        plate_mm: None,
        low_mm: [0.0, 0.0],
    };
    let made = apply(&mut document, &edit, Cancel::never()).expect("the copy's plugs are cut");

    assert_eq!(made.added.len(), 1, "only the hole its original plugged");
}

/// Where the plugs of the cube, on plate 1, are laid on a 200 mm area while plate 0 is active
/// and holds a cube at `other_at_mm` across.
fn plugs_laid_off_the_active_plate(other_at_mm: f32) -> Vec<Aabb> {
    let mut project = crate::fixtures::cubes_on(&[(1, 0.0), (0, other_at_mm)], 30.0).into_project();
    project.manifest.active_plate = 0;
    let mut document = Document::from_project(project);
    drill(&mut document, &[(5.0, 15.0), (25.0, 15.0)]);
    let edit = Edit::Plugs {
        object: CUBE,
        gap_mm: 0.1,
        plate_mm: Some([200.0, 200.0]),
        low_mm: [0.0, 0.0],
    };
    let applied = apply(&mut document, &edit, Cancel::never()).expect("the plugs are cut");
    (applied.added.iter())
        .filter_map(|(plug, _)| document.object(*plug))
        .filter_map(|(state, meshes)| transform_mesh(meshes.printed(), state.transform).aabb())
        .collect()
}

#[test]
fn plugs_are_laid_clear_of_their_own_plate_not_the_active_one() {
    let alone = plugs_laid_off_the_active_plate(-500.0);
    let other_plate_in_the_way = plugs_laid_off_the_active_plate(30.0);

    assert_eq!(alone.len(), 2);
    assert_eq!(
        alone, other_plate_in_the_way,
        "plate 0 is not where they stand"
    );
}

#[test]
fn plugs_are_laid_beside_a_model_with_no_footprint() {
    let mut project = cube_of(30.0);
    let mut empty = project.manifest.objects[0].clone();
    empty.id = ObjectId(2);
    empty.supports = core_engine::project::ObjectSupportState::default();
    project.manifest.objects.push(empty);
    let mut meshes = project.models[0].clone();
    meshes.source = Arc::new(Mesh::default());
    project.models.push(meshes);
    let mut document = Document::from_project(project);
    drill(&mut document, &[(5.0, 15.0), (25.0, 15.0)]);
    let edit = Edit::Plugs {
        object: CUBE,
        gap_mm: 0.1,
        plate_mm: Some([200.0, 200.0]),
        low_mm: [0.0, 0.0],
    };

    let applied =
        apply(&mut document, &edit, Cancel::never()).expect("the faceless model is passed by");

    assert_eq!(applied.added.len(), 2);
}

#[test]
fn a_new_surface_cuts_every_plug_again() {
    let mut document = drained_at(&[(5.0, 15.0), (25.0, 15.0)]);
    plugged(&mut document, 0.1);
    document.reshape(CUBE, core_geometry::cuboid(Vec3::ZERO, Vec3::splat(30.0)));
    drill(&mut document, &[(5.0, 15.0), (25.0, 15.0)]);

    let again = plugged(&mut document, 0.1);

    assert_eq!((again.removed.len(), again.added.len()), (2, 2));
}
