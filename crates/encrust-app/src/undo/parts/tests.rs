use core_edit::PartsPrecision;
use core_geometry::{Vec3, cuboid};

use crate::cut::parts::fixtures::{necked, scene_of, two_cubes};
use crate::cut::parts::{Painting, PartsStep};
use crate::cut::{CutMode, CutTool};
use crate::scene::{ObjectId, Scene};
use crate::slicing::Slicing;
use crate::state::Tools;
use crate::status::Status;
use crate::tool_settings::ToolSettings;
use crate::undo::{Frame, History};

/// The window's state the history watches, with a model painted into parts.
struct Bench {
    scene: Scene,
    id: ObjectId,
    tools: Tools,
    slicing: Slicing,
    history: History,
}

impl Bench {
    fn painted(mesh: core_geometry::Mesh) -> Self {
        let (scene, id) = scene_of(mesh);
        let mut bench = Self {
            scene,
            id,
            tools: Tools::default(),
            slicing: Slicing::default(),
            history: History::default(),
        };
        let cut = bench.cut();
        (cut.mode, cut.in_hand) = (CutMode::Parts, true);
        let (cut, scene) = (&mut bench.tools.cut, &bench.scene);
        let object = scene.get(id).expect("the body is on the plate");
        cut.parts.start_painting(object, cut.state.precision);
        bench.settle();
        bench
    }

    fn cut(&mut self) -> &mut CutTool {
        &mut self.tools.cut
    }

    fn frame(&mut self, settled: bool) -> bool {
        let going = (self.tools.cut).poll(&mut self.scene, &mut Status::default());
        let frame = Frame {
            settled,
            typing: false,
        };
        self.history.observe_parts(&mut self.tools.cut, frame);
        let tools = ToolSettings::of(&self.tools, &self.slicing);
        let chosen = self.slicing.chosen();
        self.history.observe(&self.scene, &tools, chosen, frame);
        going
    }

    /// Frames until nothing is going.
    fn settle(&mut self) {
        while self.frame(true) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }

    fn undo(&mut self) -> bool {
        let done = (self.history).undo(&mut self.scene, &mut self.tools, &mut self.slicing);
        self.settle();
        done
    }

    fn redo(&mut self) -> bool {
        let done = (self.history).redo(&mut self.scene, &mut self.tools, &mut self.slicing);
        self.settle();
        done
    }

    fn painting(&self) -> &Painting {
        let object = self.scene.get(self.id).expect("the body is on the plate");
        (self.tools.cut.parts.painting(object)).expect("it is painted")
    }

    fn faces(&self) -> Vec<u32> {
        self.painting().part_of_face().to_vec()
    }

    fn entries(&self) -> usize {
        self.history.past.len()
    }

    fn points(&self, cut: usize) -> Vec<Vec3> {
        (self.tools.cut.parts.cuts.get(cut)).map_or_else(Vec::new, |cut| cut.points().to_vec())
    }
}

#[test]
fn a_stroke_is_one_edit_to_undo_and_redo() {
    let mut bench = Bench::painted(two_cubes());
    let (before, entries) = (bench.faces(), bench.entries());
    bench.cut().parts.active = Some(0);
    for at in [
        Vec3::new(30.0, 10.0, 10.0),
        Vec3::new(30.0, 0.0, 0.0),
        Vec3::ZERO,
    ] {
        bench.cut().parts.brush(at, 1.0, false, false);
        bench.frame(false);
    }
    bench.settle();
    let after = bench.faces();
    assert_ne!(after, before);
    assert_eq!(bench.entries(), entries + 1, "one entry a stroke");

    assert!(bench.undo());
    assert_eq!(bench.faces(), before);
    assert!(bench.redo());
    assert_eq!(bench.faces(), after);
}

#[test]
fn parts_merged_come_apart_again() {
    let mut bench = Bench::painted(two_cubes());
    bench.cut().parts.checked = vec![0, 1];
    assert!(bench.cut().parts.merge_checked());
    bench.settle();
    assert_eq!(bench.painting().count(), 1);

    assert!(bench.undo());
    assert_eq!(bench.painting().count(), 2);
}

#[test]
fn a_cut_taken_away_comes_back_with_its_parts_and_joints() {
    let mut bench = Bench::painted(necked());
    let cuts = bench.cut().parts.cuts.len();
    let own = core_joint::Joints {
        kind: Some(core_joint::JointKind::Magnets),
        ..core_joint::Joints::default()
    };
    bench.cut().parts.set_joints(1, Some(own.clone()));
    bench.settle();
    let (before, points) = (bench.faces(), bench.points(0));
    bench.cut().parts.remove_cut(0);
    bench.settle();
    assert_eq!(bench.cut().parts.cuts.len(), cuts - 1);

    assert!(bench.undo());
    assert_eq!((bench.faces(), bench.points(0)), (before, points));
    assert_eq!(bench.cut().parts.cuts.len(), cuts);
    let joints = |bench: &mut Bench| bench.cut().parts.cuts.get(1).expect("a cut").joints.clone();
    assert_eq!(joints(&mut bench), Some(own));
    assert!(bench.undo());
    assert_eq!(joints(&mut bench), None, "those of every cut");
}

#[test]
fn a_cut_moved_goes_back_with_the_paint_that_followed_it() {
    let mut bench = Bench::painted(necked());
    let (faces, points) = (bench.faces(), bench.points(0));
    for (point, at) in points.iter().enumerate() {
        let moved = *at + Vec3::X * 0.75;
        bench.cut().parts.move_point((0, point), moved);
    }
    bench.settle();
    let (after, moved) = (bench.faces(), bench.points(0));
    assert_ne!(after, faces, "the paint followed");

    assert!(bench.undo());
    assert_eq!((bench.faces(), bench.points(0)), (faces, points));
    assert!(bench.redo());
    assert_eq!((bench.faces(), bench.points(0)), (after, moved));
}

#[test]
fn a_cut_drawn_is_undone_point_by_point() {
    let mut bench = Bench::painted(cuboid(Vec3::ZERO, Vec3::splat(10.0)));
    bench.cut().parts.step = PartsStep::Cuts;
    bench.cut().parts.cuts.drawing = true;
    for [x, y] in [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]] {
        let (cut, scene) = (&mut bench.tools.cut, &bench.scene);
        let object = scene.get(bench.id).expect("the cube is on the plate");
        (cut.edit_line()).add(object, Vec3::new(x, y, 7.0), Vec3::NEG_Z);
        bench.settle();
    }
    bench.cut().edit_line().close();
    bench.settle();
    assert_eq!(bench.cut().parts.cuts.drawn_count(), 1);

    assert!(bench.undo());
    assert_eq!(bench.cut().parts.cuts.drawn_count(), 0);
    assert_eq!(bench.cut().parts.line.len(), 4, "open again");
    assert!(bench.cut().parts.cuts.drawing);
    assert!(bench.undo());
    assert_eq!(bench.cut().parts.line.len(), 3);
    assert!(bench.redo() && bench.redo());
    assert_eq!(bench.cut().parts.cuts.drawn_count(), 1, "drawn again");
}

#[test]
fn another_precision_is_one_edit_that_takes_back_the_hand_painting_it_undid() {
    let mut bench = Bench::painted(necked());
    let was = bench.cut().state.precision;
    bench.cut().parts.remove_cut(0);
    bench.settle();
    let (faces, entries) = (bench.faces(), bench.entries());
    let (cut, scene) = (&mut bench.tools.cut, &bench.scene);
    let object = scene.get(bench.id).expect("the body is on the plate");
    cut.set_precision(object, PartsPrecision::High);
    bench.settle();
    assert_eq!(bench.cut().state.precision, PartsPrecision::High);
    assert_eq!(bench.entries(), entries + 1);

    assert!(bench.undo());
    assert_eq!((bench.faces(), bench.cut().state.precision), (faces, was));
    assert!(bench.redo());
    assert_eq!(bench.painting().precision(), PartsPrecision::High);
    assert_eq!(bench.cut().state.precision, PartsPrecision::High);
}

#[test]
fn an_edit_that_changes_nothing_is_no_entry() {
    let mut bench = Bench::painted(two_cubes());
    let entries = bench.entries();
    bench.cut().parts.checked = vec![0];
    assert!(!bench.cut().parts.merge_checked());
    bench.settle();
    assert_eq!(bench.entries(), entries);
}

#[test]
fn a_painting_comes_back_with_its_edits_when_the_move_or_the_cut_is_undone() {
    let mut bench = Bench::painted(necked());
    let first = bench.faces();
    bench.cut().parts.remove_cut(0);
    bench.settle();
    let edited = bench.faces();

    let object = bench.scene.get_mut(bench.id).expect("on the plate");
    object.transform.translation.x += 5.0;
    bench.settle();
    assert!(bench.undo());
    assert_eq!(bench.faces(), edited, "moved back, it is painted as it was");

    let joints = bench.cut().state.joints.clone();
    let (cut, scene) = (&mut bench.tools.cut, &bench.scene);
    (cut.parts.start(scene, bench.id, joints)).expect("there are cuts to make");
    bench.settle();
    assert!(bench.scene.get(bench.id).is_none(), "cut into parts");
    assert!(bench.undo());
    assert_eq!(bench.faces(), edited, "whole again, it is painted");
    assert!(bench.undo());
    assert_eq!(bench.faces(), first);
}

#[test]
fn the_edits_of_a_painting_that_is_gone_leave_the_history() {
    let mut bench = Bench::painted(necked());
    bench.cut().parts.remove_cut(0);
    bench.settle();
    let entries = bench.entries();
    for _ in 0..2 {
        // Painted anew twice, the first painting is not even the one put by.
        let (cut, scene) = (&mut bench.tools.cut, &bench.scene);
        let object = scene.get(bench.id).expect("the body is on the plate");
        cut.parts.start_painting(object, cut.state.precision);
        bench.settle();
    }
    assert_eq!(bench.entries(), entries - 1);
}
