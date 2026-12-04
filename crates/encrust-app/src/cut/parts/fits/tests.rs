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
fn what_was_read_stays_while_nothing_is_selected_or_the_parts_step_shows() {
    let (mut tool, mut scene, id) = at_joints();
    let before = seams(&tool.parts);
    assert!(
        before.iter().any(Option::is_some),
        "dowels stand in the balls' cuts"
    );

    scene.select(None);
    settle(&mut tool, &mut scene);
    scene.select(Some(id));
    tool.parts.step = PartsStep::Parts;
    settle(&mut tool, &mut scene);
    tool.parts.step = PartsStep::Joints;
    assert!(
        !tool.poll(&mut scene, &mut Status::default()),
        "nothing is cut or read again"
    );
    let same = |a: &Option<std::sync::Arc<_>>, b: &Option<std::sync::Arc<_>>| match (a, b) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        (a, b) => a.is_none() && b.is_none(),
    };
    let after = seams(&tool.parts);
    assert!(before.iter().zip(&after).all(|(a, b)| same(a, b)));
}

#[test]
fn a_joint_changed_and_changed_back_is_not_read_again() {
    let (mut tool, mut scene, _) = at_joints();
    tool.state.joints.pegs.diameter_mm += 0.5;
    settle(&mut tool, &mut scene);
    tool.state.joints.pegs.diameter_mm -= 0.5;
    assert!(
        !tool.poll(&mut scene, &mut Status::default()),
        "the first size's reads are kept"
    );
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

/// Each cut's seam as last read, none where the loop cut nothing or takes no joint.
fn seams(parts: &PartsTool) -> Vec<Option<std::sync::Arc<core_joint::Joinable>>> {
    (parts.fits())
        .map(|read| match read {
            FitRead::Fits(shown) => Some(std::sync::Arc::clone(&shown.held)),
            FitRead::Unjoined(_) | FitRead::Nothing => None,
        })
        .collect()
}

#[test]
fn a_moved_cut_is_cut_again_and_the_cuts_before_it_are_kept() {
    let (mut tool, mut scene, _) = at_joints();
    let before = seams(&tool.parts);
    let last = before.len() - 1;
    let point = tool
        .parts
        .cuts
        .get(last)
        .expect("the cuts are there")
        .points()[0];
    tool.parts
        .move_point((last, 0), point + core_geometry::Vec3::X * 0.5);
    settle(&mut tool, &mut scene);

    let after = seams(&tool.parts);
    let same = |a: &Option<_>, b: &Option<_>| match (a, b) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b),
        _ => false,
    };
    assert!(
        !same(&before[last], &after[last]),
        "the moved cut is cut again"
    );
    let kept = (before.iter().zip(&after).take(last)).filter(|(a, b)| same(a, b));
    assert!(kept.count() > 0, "a cut made before it is not");
}

#[test]
fn a_cut_asked_for_that_leaves_a_cut_plain_waits_for_cut_anyway() {
    let (mut tool, mut scene, id) = at_joints();
    // A 2 mm neck takes no magnet; the check reads it though the Joints step is not shown.
    tool.state.joints.kind = Some(JointKind::Magnets);
    tool.parts.step = PartsStep::Cuts;
    (tool.parts.ask_start(&scene, id, tool.joints())).expect("there are cuts to make");
    settle(&mut tool, &mut scene);
    let plain = tool
        .parts
        .plain_cuts()
        .expect("the neck's cut gets no magnet");
    assert!(!plain.is_empty());
    assert_eq!(scene.objects().len(), 1, "nothing is cut while it waits");

    tool.parts.cut_anyway(&scene).expect("the model is there");
    settle(&mut tool, &mut scene);
    assert!(scene.objects().len() >= 2, "cut anyway");
}

#[test]
fn a_cut_asked_for_whose_plain_joints_are_turned_off_is_made_at_once() {
    let (mut tool, mut scene, id) = at_joints();
    tool.state.joints.kind = Some(JointKind::Magnets);
    settle(&mut tool, &mut scene);
    let plain: Vec<usize> = (tool.parts.fits().enumerate())
        .filter_map(|(index, read)| read.is_plain().then_some(index))
        .collect();
    let off = core_joint::Joints {
        kind: None,
        ..tool.state.joints.clone()
    };
    for index in plain {
        tool.parts.set_joints(index, Some(off.clone()));
    }
    (tool.parts.ask_start(&scene, id, tool.joints())).expect("there are cuts to make");
    settle(&mut tool, &mut scene);
    assert!(tool.parts.plain_cuts().is_none(), "no cut is left plain");
    assert!(scene.objects().len() >= 2, "cut without asking");
}
