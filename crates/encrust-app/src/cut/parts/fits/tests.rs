use core_joint::JointKind;

use crate::cut::parts::fixtures::{necked, scene_of};
use crate::cut::parts::{PartsStep, PartsTool};
use crate::cut::{CutMode, CutTool};
use crate::job::FitRead;
use crate::scene::{ObjectId, Scene};
use crate::status::Status;

fn settle(tool: &mut CutTool, scene: &mut Scene) {
    while tool.poll(scene, &mut Status::default()) {
        std::thread::yield_now();
    }
}

/// The necked body painted into parts, at the Joints step with dowels asked.
fn at_joints() -> (CutTool, Scene, ObjectId) {
    let (mut scene, id) = scene_of(necked());
    let mut tool = CutTool {
        mode: CutMode::Parts,
        in_hand: true,
        ..CutTool::default()
    };
    let object = scene.get(id).expect("the body is on the plate");
    tool.parts.start_painting(object, tool.state.precision);
    tool.state.joints.kind = Some(JointKind::Dowels);
    tool.parts.step = PartsStep::Joints;
    settle(&mut tool, &mut scene);
    (tool, scene, id)
}

fn standing(parts: &PartsTool) -> usize {
    let stands = |read: &&FitRead| matches!(read, FitRead::Fits(shown) if shown.stands.is_some());
    parts.fits().filter(stands).count()
}

#[test]
fn every_cuts_joint_is_read_at_the_joints_step_alone() {
    let (mut tool, mut scene, _) = at_joints();
    assert_eq!(tool.parts.fits().count(), tool.parts.cuts.len());
    assert!(standing(&tool.parts) > 0, "dowels stand in the balls' cuts");

    tool.parts.step = PartsStep::Cuts;
    settle(&mut tool, &mut scene);
    assert_eq!(tool.parts.fits().count(), 0);
}

#[test]
fn a_cut_with_joints_of_its_own_is_read_for_them_and_the_others_are_not_read_again() {
    let (mut tool, mut scene, _) = at_joints();
    let count = tool.parts.cuts.len();
    assert!(count > 1, "a cut at the neck and one across a ball");
    let before: Vec<FitRead> = tool.parts.fits().cloned().collect();
    let mut own = tool.state.joints.clone();
    own.kind = None;
    tool.parts.set_joints(0, Some(own.clone()));
    settle(&mut tool, &mut scene);

    assert!(matches!(tool.parts.fit_of(0, &own), Some(FitRead::Nothing)));
    for (before, after) in before.iter().zip(tool.parts.fits()).skip(1) {
        if let (FitRead::Fits(before), FitRead::Fits(after)) = (before, after) {
            let same = |a: &Option<_>, b: &Option<_>| match (a, b) {
                (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
                (a, b) => a.is_none() && b.is_none(),
            };
            assert!(same(&before.stands, &after.stands));
        }
    }
}

#[test]
fn no_joint_asked_is_nothing_read() {
    let (mut tool, mut scene, _) = at_joints();
    tool.state.joints.kind = None;
    settle(&mut tool, &mut scene);
    let nothing = |read: &FitRead| matches!(read, FitRead::Nothing);
    assert!(tool.parts.fits().all(nothing), "no cut takes a joint");
}

#[test]
fn the_seams_cut_at_the_cuts_step_are_those_the_joints_step_asks() {
    let (mut tool, mut scene, _) = at_joints();
    tool.parts.step = PartsStep::Cuts;
    settle(&mut tool, &mut scene);
    let seams = |parts: &PartsTool| {
        let (_, read) = parts
            .fits
            .read
            .as_ref()
            .expect("the cuts are read at the Cuts step");
        std::sync::Arc::clone(&read.seams)
    };
    let cut = seams(&tool.parts);

    tool.parts.step = PartsStep::Joints;
    settle(&mut tool, &mut scene);
    assert!(
        std::sync::Arc::ptr_eq(&cut, &seams(&tool.parts)),
        "not cut again"
    );
    assert!(standing(&tool.parts) > 0, "dowels stand in the balls' cuts");
}

#[test]
fn a_read_given_up_is_not_read_again_until_the_joints_change() {
    let (mut tool, mut scene, _) = at_joints();
    tool.state.joints.pegs.diameter_mm += 0.5;
    tool.poll(&mut scene, &mut Status::default());
    assert!(tool.parts.reads_fits(), "a new size is read");
    tool.parts.give_up_fits();
    settle(&mut tool, &mut scene);
    assert!(!tool.parts.reads_fits());

    tool.state.joints.pegs.diameter_mm += 0.5;
    tool.poll(&mut scene, &mut Status::default());
    assert!(tool.parts.reads_fits(), "another size is read again");
}
