use core_geometry::{Transform, Vec3, cuboid};
use core_volume::{DrainHole, HoleKind};

use super::*;
use crate::scene::Scene;
use crate::scene::fixtures::hollow_cube;
use crate::supports::SupportTool;

const RAFT_MM: f32 = 2.0;

/// A hollowed 20 mm cube with a support under its floor and one up to the roof of its cavity.
fn supported_in_and_out() -> Scene {
    let mut scene = hollow_cube(20.0, 2.0, Transform::default());
    let object = &mut scene.objects_mut()[0];
    let middle = object.mesh.aabb().expect("a cube").center();
    for contact in [middle - Vec3::Z * 10.0, middle + Vec3::Z * 8.0] {
        object.supports.add(contact, Transform::default(), 0);
    }
    object.supports.set_raft_lift_mm(RAFT_MM);
    scene
}

#[test]
fn mending_a_hollow_model_keeps_the_supports_outside_and_removes_those_in_its_cavity() {
    let mut scene = supported_in_and_out();
    let object = &mut scene.objects_mut()[0];
    let before = object.supports.revision();
    let floor = object.supports.points()[0].contact;
    let shaped = Shaped::of(Arc::clone(&object.mesh));
    // The shell's hierarchy may not be built yet, as right after an undo.
    object.support_shell = None;

    let done = object.mend(shaped, &SupportTool::default().table());

    assert_eq!((done.removed, done.regrown), (1, 0));
    assert_eq!(object.supports.points()[0].contact, floor);
    assert!(object.hollow.shell().is_none(), "the cavity goes");
    assert!(object.support_shell.is_none());
    assert_eq!(object.supports.raft_lift_mm(), RAFT_MM);
    assert_ne!(object.supports.revision(), before);
}

#[test]
fn a_hole_in_the_raft_stays_with_the_supports_and_one_in_the_model_goes() {
    let mut scene = supported_in_and_out();
    let object = &mut scene.objects_mut()[0];
    let middle = object.mesh.aabb().expect("a cube").center();
    let size = core_volume::HoleSize::default();
    for (down_mm, kind) in [(12.0, HoleKind::Support), (10.0, HoleKind::AtDepth)] {
        let at = middle - Vec3::Z * down_mm;
        let hole = DrainHole::sized(at, Vec3::Z, size, 0.0);
        object.hollow.add_hole(DrainHole { kind, ..hole });
    }
    let shaped = Shaped::of(Arc::clone(&object.mesh));
    object.mend(shaped, &SupportTool::default().table());

    let kinds: Vec<HoleKind> = object
        .hollow
        .drains()
        .iter()
        .map(|hole| hole.kind)
        .collect();
    assert_eq!(kinds, [HoleKind::Support]);
}

#[test]
fn a_model_that_lost_its_every_support_comes_down_by_its_raft_at_once() {
    let mut scene = supported_in_and_out();
    let object = &mut scene.objects_mut()[0];
    let before = object.transform.translation.z;
    let elsewhere = Arc::new(cuboid(Vec3::splat(50.0), Vec3::splat(60.0)));
    object.mend(Shaped::of(elsewhere), &SupportTool::default().table());

    assert!(object.supports.is_empty());
    assert_eq!(object.supports.raft_lift_mm(), 0.0);
    assert_eq!(object.transform.translation.z, before - RAFT_MM);
}

#[test]
fn a_model_lowered_into_its_raft_comes_down_no_further_than_the_plate_when_left_bare() {
    let mut scene = supported_in_and_out();
    let object = &mut scene.objects_mut()[0];
    let elsewhere = Arc::new(cuboid(Vec3::new(50.0, 50.0, 0.5), Vec3::splat(60.0)));

    object.mend(Shaped::of(elsewhere), &SupportTool::default().table());

    let bottom_mm = object.world_bounds().expect("a cube has bounds").mins.z;
    assert!(
        bottom_mm.abs() < 1e-5,
        "half a millimetre up, it stands on the plate and not 1.5 mm under it, got {bottom_mm}"
    );
}

#[test]
fn supports_kept_through_a_mend_are_still_made_on_the_resin_they_were() {
    let mut scene = supported_in_and_out();
    let on = |resin: &str| (Some("printer".to_owned()), Some(resin.to_owned()));
    scene.set_plate_machine(0, on("grey"));
    scene.mark_supports_made_on();
    scene.set_plate_machine(0, on("clear"));
    let id = scene.objects()[0].id;
    let object = scene.get_mut(id).expect("the cube");
    let shaped = Shaped::of(Arc::clone(&object.mesh));
    object.mend(shaped, &SupportTool::default().table());

    scene.mark_supports_made_on();
    assert_eq!(scene.supports_on_other_resin(id), Some("grey"));
}
