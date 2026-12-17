use core_geometry::{Vec3, cuboid};
use core_volume::{DrainHole, HoleSize};

use super::*;
use crate::project::tests::{project, round_trip};
use crate::project::{Project, digest, hollow_of};

fn hole_at(x: f32) -> DrainHole {
    DrainHole::sized(
        Vec3::new(x, 0.5, 1.0),
        Vec3::NEG_Z,
        HoleSize::round(0.4, 0.5, 1.0),
        0.0,
    )
}

/// A one-model project with a hole, saved with `stand_in` as the model drilled.
fn saved_with(stand_in: &Mesh) -> Project {
    let mut saved = project(1);
    saved.manifest.objects[0].hollow.drains = vec![hole_at(0.5)];
    let printed = Arc::clone(saved.models[0].printed());
    let mut hollow = hollow_of(&saved.manifest.objects[0].hollow, &saved.models[0]);
    let cuts = Arc::clone(hollow.cut_bodies().expect("a hole is a cut"));
    let drilled = Drilled {
        mesh: Arc::new(stand_in.clone()),
        cavity: None,
    };
    hollow.keep_drilled(&printed, &cuts, Some(drilled));
    saved.manifest.objects[0].hollow.drilled = saved_drilled(&hollow, &printed);
    saved.models[0].drilled = Some(Arc::new(stand_in.clone()));
    saved
}

fn drilled_back(back: &Project) -> Option<Arc<Mesh>> {
    let hollow = hollow_of(&back.manifest.objects[0].hollow, &back.models[0]);
    let printed = back.models[0].printed();
    hollow
        .drilled(printed)
        .map(|drilled| Arc::clone(&drilled.mesh))
}

#[test]
fn a_model_saved_drilled_opens_drilled_with_nothing_to_cut() {
    let stand_in = cuboid(Vec3::ZERO, Vec3::splat(0.25));
    let back = round_trip(&saved_with(&stand_in));
    let drilled = drilled_back(&back).expect("the saved drilled model is taken");
    assert_eq!(
        *drilled, stand_in,
        "the model as it was saved, not cut again"
    );
}

#[test]
fn a_model_saved_drilled_for_other_holes_is_cut_again() {
    let stand_in = cuboid(Vec3::ZERO, Vec3::splat(0.25));
    let mut back = round_trip(&saved_with(&stand_in));
    back.manifest.objects[0].hollow.drains.push(hole_at(0.2));
    assert!(
        drilled_back(&back).is_none(),
        "made for one hole, not for two"
    );
}

#[test]
fn a_project_missing_its_drilled_model_opens_and_cuts_again() {
    let mut saved = saved_with(&cuboid(Vec3::ZERO, Vec3::splat(0.25)));
    saved.models[0].drilled = None;
    let back = round_trip(&saved);
    assert!(back.models[0].drilled.is_none());
    assert!(drilled_back(&back).is_none(), "nothing kept, so cut again");
}

#[test]
fn a_drilled_model_kept_is_no_edit_to_the_plate() {
    let saved = saved_with(&cuboid(Vec3::ZERO, Vec3::splat(0.25)));
    let mut without = saved.manifest.clone();
    without.objects[0].hollow.drilled = None;
    assert_eq!(digest(&saved.manifest), digest(&without));
}

#[test]
fn a_saved_cavity_past_the_drilled_models_faces_is_cut_again() {
    let stand_in = cuboid(Vec3::ZERO, Vec3::splat(0.25));
    let mut saved = saved_with(&stand_in);
    let drilled = saved.manifest.objects[0].hollow.drilled.as_mut();
    drilled.expect("kept").cavity = Some(0..stand_in.faces.len() + 1);
    assert!(
        drilled_back(&round_trip(&saved)).is_none(),
        "a damaged file, not a model to slice"
    );
}

#[test]
fn a_damaged_drilled_mesh_opens_and_cuts_again() {
    let mut saved = saved_with(&cuboid(Vec3::ZERO, Vec3::splat(0.25)));
    saved.models[0].drilled = Some(Arc::new(Mesh::new(Vec::new(), vec![[0, 1, 2]])));
    let back = round_trip(&saved);
    assert!(back.models[0].drilled.is_none(), "its blob is refused");
    assert!(drilled_back(&back).is_none(), "so the holes are cut again");
}
