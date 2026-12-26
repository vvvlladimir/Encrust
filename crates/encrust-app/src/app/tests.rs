use super::*;

mod file_dialog;
mod printer_edits;

#[test]
fn the_window_opens_on_the_prepare_mode_with_nothing_selected() {
    let app = SlicerApp::default();
    assert_eq!(app.mode, Mode::Prepare);
    assert_eq!(app.tool, Tool::Position);
    assert!(
        app.view.options.grid,
        "the plate grid is on until it is turned off"
    );
}

/// BUG: the gizmo of a picked model took every press on the stage, the layer strip's
/// included, because it listened wherever the stage did.
#[test]
fn the_layer_strip_takes_a_press_while_a_model_is_picked() {
    use core_geometry::{Mesh, Orientation, Transform, Vec3, diagnose};
    use egui_kittest::kittest::Queryable as _;

    let mesh = Mesh::new(
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(0.0, 10.0, 0.0),
            Vec3::new(0.0, 0.0, 10.0),
        ],
        vec![[0, 2, 1], [0, 1, 3], [1, 2, 3], [2, 0, 3]],
    );
    let mut app = SlicerApp::default();
    let id = app.doc.scene.insert(crate::scene::Imported::new(
        "tetra".to_owned(),
        std::sync::Arc::new(mesh.clone()),
        Transform::default(),
        crate::scene::ImportSummary {
            vertices_merged: 0,
            faces_removed: 0,
            seams_stitched: 0,
            orientation: Orientation {
                flipped_faces: 0,
                inverted_shells: 0,
                orientable: true,
            },
            diagnostics: diagnose(&mesh),
        },
    ));
    app.doc.scene.select(Some(id));

    // The faces a context is given reach it a frame later, so the first frame only
    // dresses it.
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 800.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    harness
        .get_by_label("Model and layer side by side  M")
        .click();
    harness.run_steps(3);

    assert_eq!(harness.state().mode, Mode::Preview);
}

/// A screen reader finds every tool on the rail by its name, and Enter on the one in
/// focus picks it, which is the whole of driving the rail without a pointer.
#[test]
fn every_tool_on_the_rail_is_named_and_picked_from_the_keyboard() {
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    for tool in Tool::on_rail() {
        let button = egui::accesskit::Role::Button;
        harness.get_by_role_and_label(button, &tool.label()).focus();
        harness.run_steps(2);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(2);
        assert_eq!(harness.state().tool, tool, "Enter on {}", tool.label());
    }
}

/// BUG: the lit row scrolled itself into view every frame, so the wheel could not take the
/// Find list past its first rows.
#[test]
fn the_wheel_scrolls_the_find_list_to_its_last_row() {
    use crate::shortcuts::{Action, BINDINGS};
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    app.view.options.find = true;
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    let field = harness.get_by_role(egui::accesskit::Role::TextInput).rect();
    harness.hover_at(field.center() + egui::vec2(0.0, 150.0));
    for _ in 0..40 {
        harness.event(egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Line,
            delta: egui::vec2(0.0, -3.0),
            modifiers: egui::Modifiers::NONE,
            phase: egui::TouchPhase::Move,
        });
        harness.run_steps(2);
    }
    harness.run_steps(10);
    let last = BINDINGS
        .iter()
        .rev()
        .find(|binding| !matches!(binding.action, Action::Pick(_) | Action::Find))
        .expect("the table lists actions besides the tools")
        .action
        .label();
    let row = harness
        .query_all_by_label(&last)
        .last()
        .expect("the last action is listed")
        .rect();
    let list_bottom = field.bottom() + 10.0 * 32.0;
    assert!(
        row.bottom() <= list_bottom + 1.0,
        "{last} stands at {}, under the list's foot at {list_bottom}",
        row.bottom()
    );
}

#[test]
fn taking_every_support_off_a_rafted_model_is_undone_in_one_step() {
    let mut app = super::states::app(true);
    app.tools.supports.raft.enabled = true;
    let resting = Frame {
        settled: true,
        typing: false,
    };
    let ctx = egui::Context::default();
    app.record(resting, &ctx);
    let object = &mut app.doc.scene.objects_mut()[0];
    object.transform.translation.z = 10.0;
    let transform = object.transform;
    object
        .supports
        .add(core_geometry::Vec3::new(5.0, 5.0, 10.0), transform, 0);
    app.record(resting, &ctx);
    let stood_mm = app.doc.scene.objects()[0].transform.translation.z;
    assert!(stood_mm > 10.0, "the raft stood it up");

    app.doc.scene.objects_mut()[0].supports.clear();
    app.record(resting, &ctx);
    app.record(resting, &ctx);
    assert!(
        app.doc
            .history
            .undo(&mut app.doc.scene, &mut app.tools, &mut app.machine.slicing)
    );
    app.record(resting, &ctx);
    app.record(resting, &ctx);

    let object = &app.doc.scene.objects()[0];
    assert_eq!(object.supports.point_count(), 1, "the support is back");
    assert_eq!(object.transform.translation.z, stood_mm, "on its raft");
    assert!(
        app.doc.history.can_redo(),
        "and nothing was recorded over it"
    );
}

#[test]
fn the_opening_camera_looks_at_the_plate() {
    let app = SlicerApp::default();
    assert_eq!(app.view.camera.target, app.doc.plate.center());
    assert!(app.doc.scene.is_empty());
}

#[test]
fn a_file_that_cannot_be_read_leaves_the_scene_alone() {
    let mut app = SlicerApp::default();
    app.open_model(Handed::Path("does-not-exist.stl".into()));

    // The read is on a worker thread, so the failure lands on a later frame.
    while app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    ) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    assert!(app.doc.scene.is_empty());
    assert!(app.machine.status.is_error());
}

#[test]
fn a_sliced_file_opens_as_a_model_where_its_pixels_stood() {
    // A 0.8 x 0.4 mm block lit at pixels 4..12 by 2..6 of 0.1 mm, three layers of 0.05.
    let path = crate::preview::tests::written_goo("app-startup", 3);
    let mut app = SlicerApp::default();
    app.open_model(Handed::Path(path));

    while app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    ) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    assert!(!app.machine.status.is_error(), "{:?}", app.machine.status);
    let object = &app.doc.scene.objects()[0];
    assert_eq!(object.name.source, "encrust-preview-app-startup.goo");
    let bounds = object.world_bounds().expect("a block has bounds");
    assert!(
        (bounds.mins.x - 0.4).abs() < 0.11 && (bounds.maxs.z - 0.15).abs() < 0.11,
        "the block stands where its pixels and layers were: {bounds:?}"
    );
}

#[test]
fn a_cancelled_sliced_file_never_reaches_the_plate() {
    let path = crate::preview::tests::written_goo("app-cancelled", 3);
    let mut app = SlicerApp::default();
    app.open_model(Handed::Path(path));
    app.doc.imports.cancel(&mut app.machine.status);

    let busy = app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    );
    assert!(!busy, "nothing is left to open");
    assert!(app.doc.scene.is_empty());
    assert!(!app.machine.status.is_error(), "{:?}", app.machine.status);
}

/// Opens the cube fixture on a second plate, runs `meanwhile`, and waits for it to land.
fn cube_opened_on_a_second_plate(meanwhile: impl FnOnce(&mut SlicerApp)) -> SlicerApp {
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.stl");
    let mut app = SlicerApp::default();
    app.doc.scene.add_plate();
    app.open_model(Handed::Path(fixture));
    meanwhile(&mut app);
    while app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    ) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    app
}

#[test]
fn an_import_lands_on_the_plate_it_started_on_after_a_switch() {
    let app = cube_opened_on_a_second_plate(|app| app.doc.scene.show_plate(0));

    let [object] = app.doc.scene.objects() else {
        panic!("one cube opens");
    };
    assert_eq!(
        object.plate, 1,
        "the cube lands on the plate it was opened on"
    );
    assert_eq!(app.doc.scene.active_plate(), 0, "the plate in front stays");
    assert_eq!(
        app.doc.scene.selected(),
        None,
        "nothing out of sight is picked"
    );
}

#[test]
fn an_import_whose_plate_went_lands_on_the_plate_in_front() {
    let app = cube_opened_on_a_second_plate(|app| app.doc.scene.remove_plate(1));

    let [object] = app.doc.scene.objects() else {
        panic!("one cube opens");
    };
    assert_eq!(object.plate, 0, "the cube lands on the plate left");
}

#[test]
fn a_file_no_reader_claims_is_opened_as_a_model() {
    assert!(!core_pipeline::reads_sliced_file(Path::new("cube.stl")));
    assert!(core_pipeline::reads_sliced_file(Path::new("plate.ctb")));
}

#[test]
fn a_model_opened_from_the_command_line_reaches_the_plate() {
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.stl");
    let mut app = SlicerApp::default();
    app.open_model(Handed::Path(fixture));

    while app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    ) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    assert_eq!(app.doc.scene.objects().len(), 1);
    assert!(!app.machine.status.is_error(), "a sound cube opens");
}

#[test]
fn the_view_key_runs_through_the_three_views_and_back() {
    let mut app = SlicerApp::default();
    let turn = |app: &mut SlicerApp, step| {
        shortcuts::act(&mut app.window(), shortcuts::Action::View(step));
        (app.mode, app.view.options.mask_only)
    };
    assert_eq!(turn(&mut app, 1), (Mode::Preview, false), "side by side");
    assert_eq!(turn(&mut app, 1), (Mode::Preview, true), "the layer alone");
    assert_eq!(
        turn(&mut app, 1),
        (Mode::Prepare, false),
        "round to the model"
    );
    assert_eq!(
        turn(&mut app, -1),
        (Mode::Preview, true),
        "and back the other way"
    );
}

#[test]
fn the_interface_keys_size_it_even_over_the_settings_window() {
    let mut app = SlicerApp::default();
    app.machine.settings.open = true;
    let press = |app: &mut SlicerApp, by| {
        shortcuts::act(&mut app.window(), shortcuts::Action::Scale(by));
        app.machine.general.interface_scale_percent
    };

    assert_eq!(press(&mut app, 1), 110);
    assert_eq!(press(&mut app, 1), 125);
    assert_eq!(press(&mut app, -1), 110);
    assert_eq!(press(&mut app, 0), 100, "back to the system's size");
}

/// Only the layer strip switches the view; a tool opens in the inspector beside it.
#[test]
fn picking_a_tool_leaves_the_view_alone() {
    let mut app = SlicerApp {
        mode: Mode::Preview,
        ..SlicerApp::default()
    };
    shortcuts::act(&mut app.window(), shortcuts::Action::Pick(Tool::Hollow));
    assert_eq!(app.tool, Tool::Hollow);
    assert_eq!(app.mode, Mode::Preview);
}

#[test]
fn picking_the_open_tool_again_folds_the_inspector() {
    let mut app = SlicerApp::default();
    let pick = |app: &mut SlicerApp, tool| {
        shortcuts::act(&mut app.window(), shortcuts::Action::Pick(tool));
    };
    pick(&mut app, Tool::Hollow);
    assert!(app.view.options.inspector);
    pick(&mut app, Tool::Hollow);
    assert!(!app.view.options.inspector, "a second press folds it");
    pick(&mut app, Tool::Hollow);
    assert!(app.view.options.inspector, "a third unfolds it");
    pick(&mut app, Tool::Hollow);
    pick(&mut app, Tool::Cut);
    assert!(app.view.options.inspector, "another tool always opens");
    assert_eq!(app.tool, Tool::Cut);
}

#[test]
fn in_a_narrow_window_the_open_tool_pressed_again_is_put_down() {
    let mut app = SlicerApp::default();
    app.view
        .options
        .fit(egui::vec2(600.0, 800.0), Tool::Position);
    let pick = |app: &mut SlicerApp, tool| {
        shortcuts::act(&mut app.window(), shortcuts::Action::Pick(tool));
    };
    pick(&mut app, Tool::Supports);
    assert!(app.view.options.inspector);
    app.tool = Tool::Paint;
    pick(&mut app, Tool::Supports);
    assert!(
        !app.view.options.inspector,
        "a mode of the card folds with it"
    );
    assert_eq!(app.tool, Tool::Position);
    pick(&mut app, Tool::Position);
    assert!(app.view.options.inspector, "Select opens its own card");
}

#[test]
fn in_a_narrow_window_the_models_card_puts_the_tool_down() {
    let mut app = SlicerApp::default();
    app.view
        .options
        .fit(egui::vec2(600.0, 800.0), Tool::Position);
    shortcuts::act(&mut app.window(), shortcuts::Action::Pick(Tool::Supports));
    app.window().show_models(true);
    assert!(!app.view.options.inspector);
    assert_eq!(app.tool, Tool::Position);
}

/// The sheet is modal: a key pressed under it moves nothing on the plate.
#[test]
fn the_sheet_holds_the_keyboard_until_it_is_closed() {
    let mut app = SlicerApp::default();
    shortcuts::act(&mut app.window(), shortcuts::Action::Sheet);
    assert!(app.view.options.sheet);

    shortcuts::act(&mut app.window(), shortcuts::Action::Pick(Tool::Hollow));
    assert_eq!(
        app.tool,
        Tool::Position,
        "the tool is not reached under the sheet"
    );
    assert!(app.view.options.sheet);

    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.view.options.sheet, "Escape closes it");
}

/// The report sheet is modal too, and Escape closes it: `shortcuts::take` reads the
/// key before egui's pass, so the sheet would never see it otherwise.
#[test]
fn the_report_sheet_holds_the_keyboard_until_it_is_closed() {
    let mut app = SlicerApp::default();
    app.machine.report.open = true;

    shortcuts::act(&mut app.window(), shortcuts::Action::Pick(Tool::Hollow));
    assert_eq!(app.tool, Tool::Position, "the tool is not reached under it");
    assert!(app.machine.report.open);

    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.machine.report.open, "Escape closes it");
}

/// The start page is left once and for good: a tool picked and put back does not
/// bring it back over an empty plate.
#[test]
fn the_start_page_is_left_for_good() {
    let mut app = SlicerApp::default();
    assert!(crate::panels::still_starting(&mut app.window()));
    app.tool = Tool::Measure;
    assert!(!crate::panels::still_starting(&mut app.window()));
    app.tool = Tool::default();
    assert!(!crate::panels::still_starting(&mut app.window()));
}

/// A plate with nothing to print on says so at the stage's foot. From there two zones and
/// a library pick reach a machine and a resin, each put under the plate unasked (ADR 0299).
#[test]
fn a_plate_with_nothing_to_print_on_is_set_up_from_its_notice() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    let dir = std::env::temp_dir().join(format!("encrust-setup-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = SlicerApp::default();
    app.view.options.started = true;
    app.machine.slicing.catalogue =
        printer_profiles::Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    assert!(
        !harness.state().machine.settings.machines,
        "nothing opens unasked"
    );
    harness.get_by_label("No printer or resin yet");

    for step in ["Set up", "Add a machine", "Elegoo"] {
        harness.get_by_role_and_label(Role::Button, step).click();
        harness.run_steps(3);
    }
    // The brand holds more machines than the window shows, so the library is searched.
    harness
        .state_mut()
        .machine
        .settings
        .library
        .as_mut()
        .expect("the library is open")
        .search = "Saturn 4 Ultra".to_owned();
    harness.run_steps(3);
    for step in ["Elegoo Saturn 4 Ultra", "Add a resin"] {
        harness.get_by_role_and_label(Role::Button, step).click();
        harness.run_steps(3);
    }
    let slicing = &harness.state().machine.slicing;
    assert_eq!(slicing.printer_id.as_deref(), Some("elegoo-saturn-4-ultra"));
    assert!(slicing.resin_id.is_some(), "the new resin is the plate's");

    let _ = std::fs::remove_dir_all(&dir);
}

/// A copy of a shipped profile that no longer reads is offered back to the shipped one
/// from the start page, and goes once the question is answered.
#[test]
fn a_broken_copy_is_reset_from_the_start_page() {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    let dir = std::env::temp_dir().join(format!("encrust-unreadable-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let broken = dir.join("supports/medium.toml");
    std::fs::create_dir_all(dir.join("supports")).expect("a writable temporary directory");
    std::fs::write(&broken, "name = ").expect("a writable file");
    let mut app = SlicerApp::default();
    app.machine.slicing.catalogue = printer_profiles::Catalogue::with_root(&dir)
        .expect("a broken copy cannot fail the catalogue");
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);

    for step in ["Reset to shipped", "Reset"] {
        harness.get_by_role_and_label(Role::Button, step).click();
        harness.run_steps(3);
    }
    assert!(!broken.exists(), "the broken copy is thrown away");
    assert!(
        harness
            .state()
            .machine
            .slicing
            .catalogue
            .unreadable()
            .is_empty()
    );

    let _ = std::fs::remove_dir_all(&dir);
}

/// A file dropped on Machine and resin is a profile rather than a model: a machine while
/// the library is in view, a resin once its machine's resins are, and either goes under
/// the plate that had none (ADR 0299).
#[test]
fn a_profile_dropped_on_machine_and_resin_is_imported_and_printed_on() {
    let dir = std::env::temp_dir().join(format!("encrust-drop-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = SlicerApp::default();
    app.machine.slicing.catalogue =
        printer_profiles::Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    let printer = app
        .machine
        .slicing
        .catalogue
        .export(printer_profiles::Kind::Printer, "elegoo-saturn-4-ultra")
        .expect("a shipped machine exports");
    let printer_file =
        std::env::temp_dir().join(format!("encrust-drop-{}.toml", std::process::id()));
    std::fs::write(&printer_file, printer).expect("the temp directory is writable");
    crate::panels::open_machines(&mut app.machine);

    app.open_dropped(Handed::Path(printer_file.clone()));
    assert!(
        app.machine.slicing.printer_id.is_some(),
        "the dropped machine is printed on"
    );
    assert!(app.doc.scene.is_empty(), "nothing went on the plate");

    let resin = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../printer-profiles/tests/fixtures/saturn-4-ultra.cfgx");
    app.open_dropped(Handed::Path(resin));
    assert!(
        app.machine.slicing.resin_id.is_some(),
        "the dropped resin is printed with"
    );

    let _ = std::fs::remove_file(&printer_file);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A machine the user removed is still in the library, and a run must not open on it.
#[test]
fn a_remembered_machine_that_is_no_longer_the_users_is_not_restored() {
    let read: crate::prefs::Preferences =
        serde_json::from_str(r#"{"printer":"elegoo-saturn-4-ultra","resin":"gone"}"#)
            .expect("every field of the file is optional");
    let mut app = SlicerApp::default();
    read.apply(&mut app.window());
    assert!(app.machine.slicing.printer_id.is_none());
    assert!(app.machine.slicing.resin_id.is_none());
}

/// A job's card says what runs, so a message saying the same is held back while it stands.
#[test]
fn a_message_waits_while_a_job_card_stands() {
    use egui_kittest::kittest::Queryable as _;

    let mut app = super::states::app(true);
    app.machine.status = Status::Info("Hollowing".to_owned());
    // Never polled, so the cut stays under way while the window is drawn.
    let cutting = app.machine.slicing.cutting();
    app.machine
        .preview
        .build(&app.doc.scene, cutting)
        .expect("the plate holds a cube");
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    assert!(
        harness.query_by_label("Hollowing").is_none(),
        "the job's card tells it"
    );
}

/// A message and a notice stand in one stack as one card, their words where the other's are.
#[test]
fn every_notice_at_the_stages_foot_stands_on_one_line() {
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    app.machine.status = Status::Info("Opened /a/rather/long/path/to/Stand.obj".to_owned());
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    let unready = harness.get_by_label("No printer or resin yet").rect();
    let message = harness
        .get_by_label("Opened /a/rather/long/path/to/Stand.obj")
        .rect();
    // One card's look: the words after the glyph stand at the same place on each card.
    assert!(
        (unready.left() - message.left()).abs() < 1.0,
        "the notice's words start at {}, the message's at {}",
        unready.left(),
        message.left()
    );
}

/// A message with its figures longer than the room wraps inside it rather than running
/// under the view tools beside it.
#[test]
fn a_long_message_wraps_inside_the_room_between_the_side_cards() {
    use crate::status::{Change, Reading};
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    let figure = |text: &str| Reading {
        text: text.to_owned(),
        change: Change::Better,
    };
    let message = "1 already stands the way it prints best; 1 stands on the plate";
    app.machine.status = Status::Readings(
        message.to_owned(),
        vec![figure("0.04 ml of supports"), figure("4.8 N of peel")],
    );
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1100.0, 800.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    let tools = harness.get_by_label("Plate grid").rect();
    let last = harness.get_by_label("4.8 N of peel").rect();
    assert!(
        last.right() < tools.left(),
        "the message ends at {}, the view tools start at {}",
        last.right(),
        tools.left()
    );
}

/// A message under the pointer is being read, so it outlasts its moment, and goes once
/// the pointer has left it for as long again.
#[test]
fn a_message_under_the_pointer_stays_until_it_is_left() {
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    app.machine.status = Status::Info("Hollowed 1 model(s), saving 70.9 ml".to_owned());
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .with_step_dt(0.5)
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(2);
    let at = harness
        .get_by_label("Hollowed 1 model(s), saving 70.9 ml")
        .rect()
        .center();
    harness.hover_at(at);
    harness.run_steps(16);
    assert!(
        harness
            .query_by_label("Hollowed 1 model(s), saving 70.9 ml")
            .is_some(),
        "eight seconds under the pointer"
    );

    harness.hover_at(egui::pos2(640.0, 300.0));
    harness.run_steps(12);
    assert!(
        harness
            .query_by_label("Hollowed 1 model(s), saving 70.9 ml")
            .is_none()
    );
}

/// A notice is as thin as its lines: the figures sit right under the message.
#[test]
fn a_message_and_its_figures_stand_close_together() {
    use crate::status::{Change, Reading};
    use egui_kittest::kittest::Queryable as _;

    let mut app = SlicerApp::default();
    app.view.options.started = true;
    let reading = Reading {
        text: "0.06 ml of supports".to_owned(),
        change: Change::Same,
    };
    app.machine.status = Status::Readings("Everything already stands".to_owned(), vec![reading]);
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(egui::vec2(1280.0, 900.0))
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.window().show(ui);
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    harness.run_steps(3);
    let title = harness.get_by_label("Everything already stands").rect();
    let figures = harness.get_by_label("0.06 ml of supports").rect();
    let gap = figures.top() - title.bottom();
    assert!(
        (0.0..=4.0).contains(&gap),
        "{gap} points between the two lines"
    );
}

/// The Settings window holds the keyboard, and Escape takes down the question over it
/// before the window itself.
#[test]
fn escape_closes_the_question_and_then_the_settings_window() {
    let mut app = SlicerApp::default();
    shortcuts::act(&mut app.window(), shortcuts::Action::Settings);
    assert!(app.machine.settings.open);

    app.machine.settings.reset_unreadable = true;
    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.machine.settings.reset_unreadable);
    assert!(app.machine.settings.open, "the window is still there");

    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.machine.settings.open);
}

/// The Machine and resin window holds the keyboard, and Escape takes down the question
/// over it before the window itself.
#[test]
fn escape_closes_the_question_and_then_the_machine_and_resin_window() {
    let mut app = SlicerApp::default();
    crate::panels::open_machines(&mut app.machine);
    assert!(app.machine.settings.machines);

    app.machine.settings.reset_unreadable = true;
    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.machine.settings.reset_unreadable);
    assert!(app.machine.settings.machines, "the window is still there");

    shortcuts::act(&mut app.window(), shortcuts::Action::SelectAll);
    assert!(
        app.machine.settings.machines,
        "a key meant for the plate is held"
    );

    shortcuts::act(&mut app.window(), shortcuts::Action::Deselect);
    assert!(!app.machine.settings.machines);
}

#[test]
fn a_switch_back_to_prepare_without_a_stack_keeps_its_own_height() {
    let mut app = SlicerApp::default();
    app.view.section.height_mm = Some(3.5);
    app.mode = Mode::Preview;
    app.carry_height();
    app.mode = Mode::Prepare;
    app.carry_height();
    assert_eq!(app.view.section.height_mm, Some(3.5));
}

/// Check reads its figures off the stack, so opening it cuts one without the user having
/// to look at a layer first.
#[test]
fn opening_check_cuts_the_stack_in_the_model_view() {
    let fixture =
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cube.stl");
    let mut app = SlicerApp::default();
    let profile = app
        .machine
        .slicing
        .catalogue
        .printer("elegoo-saturn-4-ultra")
        .expect("the printer ships")
        .profile
        .clone();
    let id = Some("elegoo-saturn-4-ultra".to_owned());
    crate::profiles::apply_printer(&mut app.window(), profile, id);
    app.open_model(Handed::Path(fixture));
    while app.doc.imports.poll(
        &mut app.doc.scene,
        &app.doc.plate,
        &mut app.view.camera,
        &mut app.machine.status,
    ) {
        std::thread::sleep(std::time::Duration::from_millis(1));
    }

    app.refresh_preview();
    assert!(
        !app.machine.preview.is_building(),
        "the model view alone cuts nothing"
    );
    app.tool = Tool::Check;
    app.refresh_preview();
    assert!(app.machine.preview.is_building(), "Check cuts the stack");
    assert_eq!(app.mode, Mode::Prepare, "and the view stays on the model");
}

#[test]
fn the_preview_is_not_built_without_a_printer_profile() {
    let mut app = SlicerApp {
        mode: Mode::Preview,
        ..SlicerApp::default()
    };
    app.refresh_preview();
    assert!(!app.machine.preview.is_building());
    assert!(
        !app.machine.status.is_error(),
        "an empty plate is not a failure"
    );
}

const IMPORTED_ON: &str = "elegoo-saturn-4-ultra";

/// The app over a profile directory of the test's own, which every import lands in.
fn with_profile_dir(name: &str) -> SlicerApp {
    let dir = std::env::temp_dir().join(format!("encrust-profiles-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut app = SlicerApp::default();
    app.machine.slicing.catalogue =
        printer_profiles::Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    app
}

fn handed<T>(name: &str, text: Result<String, T>) -> Handed
where
    T: std::fmt::Debug,
{
    let text = text.expect("the profile serialises");
    Handed::bytes(name, std::sync::Arc::from(text.into_bytes()))
}

#[test]
fn a_machine_from_the_file_menu_is_kept_and_put_under_the_plate() {
    let mut app = with_profile_dir("printer");
    let catalogue = &app.machine.slicing.catalogue;
    let file = handed(
        "saturn.toml",
        catalogue.export(printer_profiles::Kind::Printer, IMPORTED_ON),
    );

    crate::profiles::import_printer(&mut app.window(), &file);
    let id = app
        .machine
        .slicing
        .printer_id
        .clone()
        .expect("a machine in hand");
    let entry = app.machine.slicing.catalogue.printer(&id).expect("kept");
    assert!(
        crate::settings::installed(&entry.source),
        "one of the user's machines, with an id to remember"
    );
}

#[test]
fn a_resin_from_the_file_menu_goes_on_the_machine_in_hand() {
    let mut app = with_profile_dir("resin");
    let profile = app
        .machine
        .slicing
        .catalogue
        .printer(IMPORTED_ON)
        .expect("ships")
        .profile
        .clone();
    crate::profiles::apply_printer(&mut app.window(), profile, Some(IMPORTED_ON.to_owned()));
    let resin = printer_profiles::MaterialProfile {
        name: "Bench grey".to_owned(),
        ..printer_profiles::MaterialProfile::default()
    };
    let file = handed(
        "grey.toml",
        resin.to_toml_string(std::path::Path::new("grey")),
    );

    crate::profiles::import_material(&mut app.machine, &file);
    let id = app
        .machine
        .slicing
        .resin_id
        .clone()
        .expect("a resin in hand");
    let kept = &app
        .machine
        .slicing
        .catalogue
        .resin(&id)
        .expect("kept")
        .profile;
    assert!(kept.is_tuned_for(IMPORTED_ON));
}

#[test]
fn a_sliced_file_handed_in_as_a_resin_goes_on_the_machine_in_hand() {
    let mut app = with_profile_dir("sliced-resin");
    app.machine.slicing.printer_id = Some(IMPORTED_ON.to_owned());
    let path = crate::preview::tests::written_goo("sliced-resin", 3);

    crate::profiles::import_material(&mut app.machine, &Handed::Path(path));
    let id = app
        .machine
        .slicing
        .resin_id
        .clone()
        .expect("the file's resin is in hand");
    let kept = &app
        .machine
        .slicing
        .catalogue
        .resin(&id)
        .expect("kept")
        .profile;
    assert!(kept.is_tuned_for(IMPORTED_ON));
    assert_eq!(kept.for_printer(IMPORTED_ON).layer_height_mm, 0.05);
}

#[test]
fn a_sliced_file_for_no_known_machine_waits_for_one_in_hand() {
    let mut app = with_profile_dir("sliced-resin-unknown");
    app.machine.slicing.printer_id = None;
    let path = crate::preview::tests::written_goo("sliced-resin-unknown", 3);

    crate::profiles::import_material(&mut app.machine, &Handed::Path(path));
    assert!(matches!(app.machine.status, Status::Error(_)));
    assert_eq!(app.machine.slicing.catalogue.resins().count(), 0);
}

#[test]
fn a_resin_another_program_exported_goes_on_the_machine_it_names() {
    let mut app = with_profile_dir("foreign-resin");
    app.machine.slicing.printer_id = None;
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../printer-profiles/tests/fixtures/saturn-4-ultra.cfgx");

    crate::profiles::import_material(&mut app.machine, &Handed::Path(path));
    let id = app
        .machine
        .slicing
        .resin_id
        .clone()
        .expect("the exported resin is in hand");
    let kept = &app
        .machine
        .slicing
        .catalogue
        .resin(&id)
        .expect("kept")
        .profile;
    assert!(kept.is_tuned_for(IMPORTED_ON));
    assert_eq!(kept.for_printer(IMPORTED_ON).light_pwm, 211);
}

/// The window path of the Edges picking on `mesh` placed by `transform`: the camera at its
/// first hole, a press and release over a rim edge's middle. Answers the edges picked.
fn click_a_rim(mesh: core_geometry::Mesh, transform: core_geometry::Transform, tap: bool) -> usize {
    use super::states::{SETTLE_FRAMES, app};

    let mut app = app(true);
    app.view.options.started = true;
    let shaped = crate::scene::Shaped::of(std::sync::Arc::new(mesh));
    let object = &mut app.doc.scene.objects_mut()[0];
    object.reshape(shaped);
    object.transform = transform;
    app.tool = crate::workspace::Tool::Repair;
    app.tools.repair.mode = crate::repair::RepairMode::Faces;
    app.tools.repair.picking = crate::repair::Picking::Edges;
    let size = egui::vec2(1280.0, 800.0);
    let mut dressed = false;
    let mut harness = egui_kittest::Harness::builder()
        .with_size(size)
        .build_ui_state(
            move |ui, app: &mut SlicerApp| {
                if dressed {
                    app.poll_jobs(ui.ctx());
                    app.window().show(ui);
                    app.finish_frame(ui.ctx());
                } else {
                    crate::ui::theme::apply(ui.ctx());
                    dressed = true;
                }
            },
            app,
        );
    let placed = |harness: &egui_kittest::Harness<'_, SlicerApp>| {
        let app = harness.state();
        let object = &app.doc.scene.objects()[0];
        app.doc
            .repairs
            .found
            .open_edges(object)
            .map(|open| (open.ends.to_vec(), open.vertices.len()))
    };
    let mut open = None;
    for _ in 0..400 {
        harness.run_steps(2);
        open = placed(&harness);
        if open.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let (ends, _) = open.expect("the open edges are found");
    let viewport = egui::Rect::from_min_max(
        egui::pos2(0.0, crate::ui::theme::TOP_BAR_H),
        egui::pos2(size.x, size.y),
    );
    let object = harness.state().doc.scene.objects()[0].clone();
    let matrix = object.transform.to_matrix();
    let [a, b] = ends[0].map(|end| matrix.transform_point3(end));
    let middle = (a + b) / 2.0;
    // Brought to the rim as Repair's own flight would, from where the camera stands.
    let spot = crate::highlight::Spot {
        center: middle,
        radius_mm: a.distance(b),
        normal: core_geometry::Vec3::ZERO,
    };
    let camera = {
        let app = harness.state_mut();
        app.view.camera =
            app.view
                .camera
                .focusing(&spot, viewport.width() / viewport.height(), |_, _| false);
        app.view.camera
    };
    harness.run_steps(SETTLE_FRAMES);
    let clip = camera.view_projection(viewport.width() / viewport.height()) * middle.extend(1.0);
    let ndc = clip.truncate() / clip.w;
    let at = egui::pos2(
        viewport.left() + (ndc.x * 0.5 + 0.5) * viewport.width(),
        viewport.top() + (0.5 - ndc.y * 0.5) * viewport.height(),
    );
    harness.hover_at(at);
    harness.run_steps(2);
    let press = |pressed| egui::Event::PointerButton {
        pos: at,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    harness.event(press(true));
    // A tap gives the press and the release in one frame; a click holds across a few.
    if !tap {
        harness.run_steps(2);
    }
    harness.event(press(false));
    harness.run_steps(2);
    let app = harness.state();
    app.doc.repairs.hand.picked_edges(&app.doc.scene).len()
}

#[test]
fn a_click_on_the_rim_of_a_hole_in_the_window_picks_its_edge() {
    use core_geometry::{Vec3, cuboid};

    let mut mesh = cuboid(Vec3::ZERO, Vec3::splat(20.0));
    let vertices = mesh.vertices.clone();
    mesh.faces.retain(|face| {
        !face
            .iter()
            .all(|&corner| (vertices[corner as usize].z - 20.0).abs() < 1e-4)
    });
    assert_eq!(
        click_a_rim(mesh.clone(), core_geometry::Transform::default(), false),
        1
    );
    assert_eq!(
        click_a_rim(mesh, core_geometry::Transform::default(), true),
        1,
        "a tap on a trackpad picks as a click does"
    );
}

#[test]
fn a_click_on_the_rim_of_a_hole_in_a_turned_model_of_a_million_faces_picks_its_edge() {
    use core_geometry::{Quat, Transform, Vec3, ball};

    let mut mesh = ball(Vec3::ZERO, 50.0, 700, 720);
    let mut at = 0;
    mesh.faces.retain(|_| {
        at += 1;
        at % 140_000 >= 3
    });
    let transform = Transform {
        translation: Vec3::new(60.0, 40.0, 30.0),
        rotation: Quat::from_rotation_x(0.7) * Quat::from_rotation_z(1.1),
        scale: Vec3::splat(0.6),
        ..Transform::default()
    };
    assert_eq!(click_a_rim(mesh, transform, false), 1);
}

/// Once nothing moves the window stops asking for frames, so an idle window costs nothing:
/// every loop and every fold settles, on the start page and over a plate alike.
#[test]
fn a_window_at_rest_asks_for_no_more_frames() {
    for started in [false, true] {
        let mut app = super::states::app(true);
        app.view.options.started = started;
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(1280.0, 800.0));
        let mut harness = super::states::drawn(builder, app);
        let settled = harness.try_run();
        assert!(settled.is_ok(), "started {started}: {settled:?}");
    }
}
