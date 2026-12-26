//! Pictures of each tool's panel on a picked model.

use core_volume::InfillPattern;
use egui_kittest::kittest::Queryable as _;
use egui_kittest::{Harness, SnapshotResults};
use printer_profiles::{Bracing, BracingPreset};

use super::super::states::{SETTLE_FRAMES, cut, drawn};
use super::{WINDOW, picture, pictured};
use crate::workspace::{Mode, Tool};

#[test]
fn every_tool_on_a_picked_model() {
    let mut results = SnapshotResults::new();
    for tool in Tool::ALL.into_iter().filter(|tool| *tool != Tool::Check) {
        let mut app = pictured();
        app.tool = tool;
        if tool == Tool::Measure {
            across_the_top(&mut app.tools.measure);
        }
        results.extend(picture(&format!("tool_{tool:?}").to_lowercase(), app));
    }
}

/// A span across the top of the pictured cube, corner to opposite corner: 28.28 mm.
fn across_the_top(measure: &mut crate::measure::Measure) {
    use crate::measure::Snapped;
    use core_geometry::Vec3;

    measure.pick(Vec3::new(99.44, 51.44, 20.0), Snapped::Corner, None);
    measure.pick(Vec3::new(119.44, 71.44, 20.0), Snapped::Corner, None);
}

/// Check over a cube with a block beside it 10 mm up on nothing: that block an island.
#[test]
fn the_check_finding_an_island() {
    use core_geometry::{Vec3, cuboid};

    let mut app = pictured();
    app.tool = Tool::Check;
    let mut two = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    two.append(&cuboid(
        Vec3::new(22.0, 0.0, 10.0),
        Vec3::new(26.0, 4.0, 12.0),
    ));
    let shaped = crate::scene::Shaped::of(std::sync::Arc::new(two));
    app.doc.scene.objects_mut()[0].reshape(shaped);
    picture("tool_check", cut(app));
}

#[test]
fn the_supports_tool_sizing_automatically() {
    let mut app = pictured();
    app.tool = Tool::Supports;
    let catalogue = app.machine.slicing.catalogue.clone();
    app.tools.supports.set_automatic(true, &catalogue);
    let mut results = SnapshotResults::new();
    results.extend(picture("tool_supports_auto", app));
}

/// Two tips under the raised cube sharing a trunk, the joint they meet at picked: arrows and
/// squares stand on it.
#[test]
fn the_supports_tool_with_its_handles_on_a_joint() {
    use core_geometry::Vec3;
    use core_supports::Part;

    let mut app = pictured();
    app.tool = Tool::Supports;
    let object = &mut app.doc.scene.objects_mut()[0];
    object.transform.translation.z += 30.0;
    let middle = object.transform.translation;
    for x in [-1.5, 1.5] {
        let contact = middle + Vec3::X * x;
        object.supports.add(contact, object.transform, 0);
    }
    let table = app.tools.supports.table_for(object);
    object.refresh_supports(&table);
    let frozen = (object.supports.freeze(0, object.transform)).expect("the two tips stand");
    let part = Part::Node(object.supports.frozen()[frozen].root_index());
    app.tools.supports.picked = vec![crate::supports::Picked {
        id: object.id,
        frozen,
        part,
    }];
    picture("tool_supports_handles", app);
}

#[test]
fn the_supports_tool_opening_its_groups() {
    let mut app = pictured();
    app.tool = Tool::Supports;
    let catalogue = app.machine.slicing.catalogue.clone();
    app.tools.supports.set_automatic(true, &catalogue);
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    let pickers = harness.query_all_by_role(egui::accesskit::Role::ComboBox);
    let left = pickers
        .min_by(|a, b| a.rect().left().total_cmp(&b.rect().left()))
        .expect("the supports card holds the group picker");
    left.click();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("tool_supports_groups");
}

/// Tall enough for the Shape tool to show the bracing's drawing and every number under it.
const TALL_WINDOW: egui::Vec2 = egui::vec2(1280.0, 1200.0);

#[test]
fn the_shape_tool_on_bracing_from_a_preset_and_by_the_numbers() {
    let mut results = SnapshotResults::new();
    let own = Bracing {
        rise_mm: 6.0,
        ..BracingPreset::Tall.bracing()
    };
    for (name, bracing) in [
        ("tool_shape_brace_preset", BracingPreset::Standard.bracing()),
        ("tool_shape_brace_numbers", own),
    ] {
        let mut app = pictured();
        app.tool = Tool::Shape;
        app.tools.supports.profile.bracing = bracing;
        let mut harness = drawn(Harness::builder().with_size(TALL_WINDOW).wgpu(), app);
        harness.get_by_label("Brace").click();
        harness.run_steps(SETTLE_FRAMES);
        harness.snapshot(name);
        results.extend(harness.take_snapshot_results());
    }
}

#[test]
fn the_hollow_tool_with_each_kind_of_infill() {
    let mut results = SnapshotResults::new();
    for (name, pattern) in [
        ("tool_hollow_hive", InfillPattern::Hive),
        ("tool_hollow_scaffold", InfillPattern::Scaffold),
    ] {
        let mut app = pictured();
        app.tool = Tool::Hollow;
        app.tools.hollow.state.infill_on = true;
        app.tools.hollow.state.infill.pattern = pattern;
        results.extend(picture(name, app));
    }
}

#[test]
fn the_repair_tool_wrapping() {
    let mut app = pictured();
    app.tool = Tool::Repair;
    app.tools.repair.state.method = core_volume::RepairMethod::Wrap;
    let mut results = SnapshotResults::new();
    results.extend(picture("tool_repair_wrap", app));
}

#[test]
fn the_repair_tool_picking_faces_and_edges_by_hand() {
    let mut results = SnapshotResults::new();
    for (name, picking) in [
        ("tool_repair_faces", crate::repair::Picking::Faces),
        ("tool_repair_edges", crate::repair::Picking::Edges),
    ] {
        let mut app = pictured();
        app.tool = Tool::Repair;
        app.tools.repair.mode = crate::repair::RepairMode::Faces;
        app.tools.repair.picking = picking;
        results.extend(picture(name, app));
    }
}

#[test]
fn the_repair_tool_listing_two_shells_one_picked() {
    let mut app = pictured();
    app.tool = Tool::Repair;
    let mut two =
        core_geometry::cuboid(core_geometry::Vec3::ZERO, core_geometry::Vec3::splat(20.0));
    let crumb = (
        core_geometry::Vec3::splat(25.0),
        core_geometry::Vec3::splat(26.0),
    );
    two.append(&core_geometry::cuboid(crumb.0, crumb.1));
    let shaped = crate::scene::Shaped::of(std::sync::Arc::new(two));
    app.doc.scene.objects_mut()[0].reshape(shaped);
    let object = &app.doc.scene.objects()[0];
    let shells = &mut app.doc.repairs.shells;
    shells.list(object);
    while shells.poll(&app.doc.scene) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    shells.toggle(object, 1);
    let mut results = SnapshotResults::new();
    results.extend(picture("tool_repair_shells", app));
}

#[test]
fn the_repair_tool_marking_what_it_found() {
    let mut app = pictured();
    app.tool = Tool::Repair;
    let found = &mut app.doc.scene.objects_mut()[0].summary.diagnostics;
    (found.holes, found.boundary_edges, found.duplicate_faces) = (2, 12, 4);
    let scene = &app.doc.scene;
    app.doc
        .repairs
        .found
        .press(scene, crate::repair::Finding::OpenEdges);
    let mut results = SnapshotResults::new();
    results.extend(picture("tool_repair_found", app));
}

#[test]
fn the_relief_tool_in_each_mode() {
    let mut results = SnapshotResults::new();
    for (name, mode) in [
        ("tool_relief_text", crate::relief::ReliefMode::Text),
        ("tool_relief_combine", crate::relief::ReliefMode::Combine),
    ] {
        let mut app = pictured();
        app.tool = Tool::Relief;
        app.tools.relief.mode = mode;
        results.extend(picture(name, app));
    }
    let mut app = pictured();
    app.tool = Tool::Relief;
    crate::relief::choose_builtin(&mut app.tools.relief, &mut app.machine.status, 2);
    results.extend(picture("tool_relief_picture", app));
}

#[test]
fn the_cut_tool_joining_its_halves() {
    let mut results = SnapshotResults::new();
    for (name, kind) in [
        ("tool_cut_dowels", core_joint::JointKind::Dowels),
        ("tool_cut_key", core_joint::JointKind::Key),
        ("tool_cut_cones", core_joint::JointKind::Frustum),
        ("tool_cut_rod", core_joint::JointKind::Rod),
        ("tool_cut_dovetail", core_joint::JointKind::Dovetail),
        ("tool_cut_ball", core_joint::JointKind::Ball),
    ] {
        let mut app = pictured();
        app.tool = Tool::Cut;
        app.tools.cut.state.joints.kind = Some(kind);
        fits_read(&mut app);
        results.extend(picture(name, app));
    }
}

/// Reads what the joint set comes to on the cut the Cut tool opens on.
fn fits_read(app: &mut crate::app::SlicerApp) {
    let cut = &mut app.tools.cut;
    if let Some(object) = app
        .doc
        .scene
        .selected()
        .and_then(|id| app.doc.scene.get(id))
    {
        cut.centre_on(object.id, object);
    }
    cut.in_hand = true;
    let mut status = crate::status::Status::default();
    while cut.poll(&mut app.doc.scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}

/// Pins put down by hand, one of them at the cube's edge, where it does not fit.
#[test]
fn the_cut_tool_with_fixings_placed_by_hand() {
    use core_geometry::Vec3;

    let mut app = pictured();
    app.tool = Tool::Cut;
    app.tools.cut.state.joints.kind = Some(core_joint::JointKind::Pins);
    fits_read(&mut app);
    let fit = match app.tools.cut.fit() {
        Some(crate::job::FitRead::Fits(shown)) => Some(shown.fit.clone()),
        _ => None,
    };
    if let Some(cube) = app.doc.scene.objects().first() {
        app.tools.cut.placing.start(cube, fit.as_ref());
        let edge = cube.world_bounds().map_or(Vec3::ZERO, |bounds| bounds.maxs);
        app.tools.cut.placing.add(cube, edge - Vec3::splat(0.5));
    }
    fits_read(&mut app);
    let mut results = SnapshotResults::new();
    results.extend(picture("tool_cut_placed_by_hand", app));
}

/// A magnet wider than the cube and pins longer than it is deep: what does not fit and what
/// is built smaller, each with what would fit under its size.
#[test]
fn the_cut_tool_with_a_joint_that_does_not_fit() {
    use core_joint::JointKind;

    let mut results = SnapshotResults::new();
    for (name, kind) in [
        ("tool_cut_magnet_too_wide", JointKind::Magnets),
        ("tool_cut_pins_too_long", JointKind::Pins),
    ] {
        let mut app = pictured();
        app.tool = Tool::Cut;
        let joints = &mut app.tools.cut.state.joints;
        joints.kind = Some(kind);
        joints.magnets.diameter_mm = 30.0;
        joints.pegs.auto_size = false;
        joints.pegs.length_mm = 12.0;
        fits_read(&mut app);
        results.extend(picture(name, app));
    }
}

/// The Cut tool's Line mode with a loop round the pictured cube 14 mm up, its film and the two
/// sides it leaves read, and its Parts mode at each step, the same loop drawn as a cut.
#[test]
fn the_cut_tool_drawing_a_loop_and_splitting_into_parts() {
    use crate::cut::parts::PartsStep;
    use core_geometry::Vec3;

    let mut results = SnapshotResults::new();
    let mut app = pictured();
    app.tool = Tool::Cut;
    app.tools.cut.mode = crate::cut::CutMode::Line;
    let around = [
        (99.44, 61.44),
        (109.44, 51.44),
        (119.44, 61.44),
        (109.44, 71.44),
    ];
    if let Some(cube) = app.doc.scene.objects().first() {
        for (x, y) in around {
            app.tools
                .cut
                .line
                .add(cube, Vec3::new(x, y, 14.0), Vec3::NEG_Y);
        }
    }
    app.tools.cut.line.close();
    let mut status = crate::status::Status::default();
    while app.tools.cut.poll(&mut app.doc.scene, &mut status) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    results.extend(picture("tool_cut_line_loop", app));
    for (name, step) in [
        ("tool_cut_parts_unpainted", PartsStep::Parts),
        ("tool_cut_parts", PartsStep::Parts),
        ("tool_cut_parts_cuts", PartsStep::Cuts),
        ("tool_cut_parts_joints", PartsStep::Joints),
    ] {
        let mut app = pictured();
        app.tool = Tool::Cut;
        let cut = &mut app.tools.cut;
        (cut.mode, cut.in_hand) = (crate::cut::CutMode::Parts, true);
        cut.parts.step = step;
        cut.state.joints.kind =
            (step == PartsStep::Joints).then_some(core_joint::JointKind::Dowels);
        let cube = app.doc.scene.objects().first().map(|cube| cube.id);
        app.doc.scene.select(cube);
        if let Some(cube) = cube.and_then(|id| app.doc.scene.get(id)) {
            if name != "tool_cut_parts_unpainted" {
                cut.parts.start_painting(cube, cut.state.precision);
                cut.parts.cuts.drawing = true;
            }
            for (x, y) in around {
                let point = Vec3::new(x, y, 14.0);
                cut.parts.line.add(cube, point, Vec3::NEG_Y);
            }
        }
        cut.parts.line.close();
        while cut.poll(&mut app.doc.scene, &mut status) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
        results.extend(picture(name, app));
    }
}

#[test]
fn the_preview_of_a_cut_cube() {
    let mut app = pictured();
    app.mode = Mode::Preview;
    let mut app = cut(app);
    app.machine.preview.set_layer(211);
    picture("preview", app);
}

/// Position keeping a clean surface with its brush in hand and the tilt limited, in a window
/// tall enough to reach the Auto-orient section, a side of the cube painted as what shows.
#[test]
fn the_position_tool_painting_what_shows() {
    let mut app = pictured();
    app.tool = Tool::Position;
    app.tools.orient.settings.clean_surface = true;
    app.tools.orient.shown_brush.brushing = true;
    app.tools.orient.settings.max_tilt_deg = Some(30.0);
    if let Some(cube) = app.doc.scene.objects_mut().first_mut() {
        cube.shown_painted = [0, 1].into_iter().collect();
    }
    let tall = egui::vec2(WINDOW.x, 1500.0);
    let mut harness = drawn(Harness::builder().with_size(tall).wgpu(), app);
    harness.snapshot("tool_position_clean_surface");
    let mut results = SnapshotResults::new();
    results.extend(harness.take_snapshot_results());
}
