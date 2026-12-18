//! Supports' Pick driven through the window's own pointer path: a press on a standing
//! support, with and without a modifier held.

use core_geometry::Vec3;
use egui_kittest::Harness;

use super::SlicerApp;
use super::states::{SETTLE_FRAMES, app};
use crate::workspace::Tool;

const SIZE: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// The cube lifted 10 mm with two supports under its floor, in Supports' Pick, drawn until
/// both stand.
fn two_supports() -> Harness<'static, SlicerApp> {
    let mut app = app(true);
    app.view.options.started = true;
    app.tool = Tool::Supports;
    let object = &mut app.doc.scene.objects_mut()[0];
    object.transform.translation.z += 10.0;
    let floor = object.transform.translation.z;
    let middle = object.transform.translation;
    for x in [-5.0, 5.0] {
        let contact = Vec3::new(middle.x + x, middle.y, floor);
        object.supports.add(contact, object.transform, 0);
    }
    let mut dressed = false;
    let mut harness = Harness::builder().with_size(SIZE).build_ui_state(
        move |ui, app: &mut SlicerApp| {
            if dressed {
                app.poll_jobs(ui.ctx());
                app.refresh_supports(ui.ctx().input(|input| input.pointer.any_down()));
                app.window().show(ui);
                app.finish_frame(ui.ctx());
            } else {
                crate::ui::theme::apply(ui.ctx());
                dressed = true;
            }
        },
        app,
    );
    for _ in 0..400 {
        harness.run_steps(2);
        if harness.state().doc.scene.objects()[0]
            .supports
            .trees()
            .len()
            == 2
        {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    harness.run_steps(SETTLE_FRAMES);
    harness
}

/// Where the column of support `tree` stands on the screen, halfway down it.
fn on_screen(harness: &Harness<'_, SlicerApp>, tree: usize) -> egui::Pos2 {
    let app = harness.state();
    let trees = app.doc.scene.objects()[0].supports.trees();
    let nodes = trees.get(tree).expect("both supports stand").nodes();
    let top = nodes.first().expect("a support has a tip").position;
    let foot = nodes.last().expect("and a foot").position;
    projected(harness, (top + foot) / 2.0)
}

/// Where `point`, plate mm, stands on the screen.
fn projected(harness: &Harness<'_, SlicerApp>, point: Vec3) -> egui::Pos2 {
    let app = harness.state();
    let viewport = egui::Rect::from_min_max(
        egui::pos2(0.0, crate::ui::theme::TOP_BAR_H),
        egui::pos2(SIZE.x, SIZE.y),
    );
    let aspect = viewport.width() / viewport.height();
    let clip = app.view.camera.view_projection(aspect) * point.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    egui::pos2(
        viewport.left() + (ndc.x * 0.5 + 0.5) * viewport.width(),
        viewport.top() + (0.5 - ndc.y * 0.5) * viewport.height(),
    )
}

/// A press and release on `at` with `modifiers` held.
fn click(harness: &mut Harness<'_, SlicerApp>, at: egui::Pos2, modifiers: egui::Modifiers) {
    harness.hover_at(at);
    harness.event(egui::Event::ModifiersChanged(modifiers));
    harness.run_steps(2);
    for pressed in [true, false] {
        harness.event(egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers,
        });
        harness.run_steps(2);
    }
    harness.event(egui::Event::ModifiersChanged(egui::Modifiers::NONE));
    harness.run_steps(2);
}

fn picked(harness: &Harness<'_, SlicerApp>) -> usize {
    harness.state().tools.supports.picked.len()
}

#[test]
fn shift_adds_a_second_support_to_the_picked() {
    let mut harness = two_supports();
    let (first, second) = (on_screen(&harness, 0), on_screen(&harness, 1));
    click(&mut harness, first, egui::Modifiers::NONE);
    assert_eq!(picked(&harness), 1, "a click picks the support under it");
    click(&mut harness, second, egui::Modifiers::SHIFT);
    assert_eq!(picked(&harness), 2, "shift adds the second");
}

/// Moves the cursor to `at` with the primary button `pressed`, or let go.
fn button(harness: &mut Harness<'_, SlicerApp>, at: egui::Pos2, pressed: bool) {
    harness.hover_at(at);
    harness.run_steps(2);
    harness.event(egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    });
    harness.run_steps(2);
}

/// Presses the arrow along the plate's X of the handles standing at `at`, plate mm, carries it
/// 20 points out and lets go.
fn pull_x_arrow(harness: &mut Harness<'_, SlicerApp>, at: Vec3) {
    let pivot = projected(harness, at);
    // Along the screen's image of X: 55 points out is on the arrow at any zoom.
    let along = (projected(harness, at + Vec3::X) - pivot).normalized();
    button(harness, pivot + along * 55.0, true);
    assert!(
        harness.state().view.gizmo.drag().is_some(),
        "the press takes the arrow"
    );
    harness.hover_at(pivot + along * 75.0);
    harness.run_steps(2);
    button(harness, pivot + along * 75.0, false);
}

/// The tip and the foot of the support picked, plate mm.
fn tip_and_foot(harness: &Harness<'_, SlicerApp>) -> (Vec3, Vec3) {
    let app = harness.state();
    let object = &app.doc.scene.objects()[0];
    let tree = &object.supports.frozen()[app.tools.supports.picked[0].frozen];
    let tip = tree.nodes().iter().find(|node| node.is_leaf());
    let matrix = object.transform.to_matrix();
    (
        matrix.transform_point3(tip.expect("a support has a tip").position),
        matrix.transform_point3(tree.landing().base),
    )
}

#[test]
fn an_arrow_carries_the_picked_column_along_its_axis_and_leaves_the_camera() {
    let mut harness = two_supports();
    let trunk = &harness.state().doc.scene.objects()[0].supports.trees()[0];
    let middle = trunk.root().position.lerp(trunk.landing().base, 0.5);
    let at = projected(&harness, middle);
    click(&mut harness, at, egui::Modifiers::NONE);
    let (_, stood) = tip_and_foot(&harness);
    let camera = harness.state().view.camera;

    pull_x_arrow(&mut harness, middle);

    let gone = tip_and_foot(&harness).1 - stood;
    assert!(gone.x > 0.1, "expected the foot to follow, got {gone}");
    assert!(
        gone.y.abs() < 1e-3 && gone.z.abs() < 1e-3,
        "expected nothing off the arrow's axis, got {gone}"
    );
    let app = harness.state();
    assert!(app.tools.supports.carry.is_none(), "a release sets it down");
    assert_eq!(app.view.gizmo.drag(), None);
    assert_eq!(app.view.camera, camera, "a handle's drag turns no camera");
}

#[test]
fn an_arrow_carries_a_lone_tip_along_the_face_it_holds() {
    let mut harness = two_supports();
    let nodes = harness.state().doc.scene.objects()[0].supports.trees()[0].nodes();
    let leaf = (nodes.iter().position(|node| node.is_leaf())).expect("a support has a tip");
    let tip = nodes[leaf].position;
    let at = projected(&harness, tip);
    click(&mut harness, at, egui::Modifiers::NONE);
    // The click takes the neck under the tip, which its face hides; the tip itself is picked.
    harness.state_mut().tools.supports.picked[0].part = core_supports::Part::Node(leaf);
    harness.run_steps(2);
    let (held, _) = tip_and_foot(&harness);

    pull_x_arrow(&mut harness, tip);

    let gone = tip_and_foot(&harness).0 - held;
    assert!(gone.x > 0.1, "expected the tip to follow, got {gone}");
    assert!(
        gone.y.abs() < 1e-3 && gone.z.abs() < 1e-3,
        "expected it on the cube's level floor, got {gone}"
    );
}
