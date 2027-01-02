//! Pictures of the window's panels, compared with the ones in `tests/snapshots/`. The
//! viewport draws nothing here: its GPU resources are never installed, so these pin the
//! chrome alone. Run by hand, see docs/decisions/0215.

use crate::network::Landed;
use std::path::PathBuf;

use egui_kittest::kittest::Queryable as _;
use egui_kittest::{Harness, SnapshotResults};

use super::SlicerApp;
use super::states::{SETTLE_FRAMES, app, drawn, with_machines, with_nothing};
use crate::workspace::Tool;

mod apple;
mod narrow;
mod network;
mod notices;
mod phone;
mod plates;
mod tools;

use network::{board, listed, on_the_network};

/// The size the window opens at, `lib::viewport`.
const WINDOW: egui::Vec2 = egui::vec2(1280.0, 800.0);

/// Draws `app` as the window would and compares it with the picture called `name`. The
/// results fail the test when dropped, so a test of several pictures gathers them first.
fn picture(name: &str, app: SlicerApp) -> SnapshotResults {
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    harness.snapshot(name);
    harness.take_snapshot_results()
}

/// The window as the mockup draws it: a project of two plates open, a cube picked on the
/// first, a priced resin, and Bench B ready to take the plate.
fn pictured() -> SlicerApp {
    let mut app = listed(app(true), &[("Bench B", 140, "bb")]);
    app.doc.project.path = Some(PathBuf::from("/plates/Bench project.encrust"));
    let scene = &mut app.doc.scene;
    let cube = scene.selection().first().copied();
    scene.add_plate();
    scene.show_plate(0);
    scene.select(cube);
    app.machine.slicing.material.details.price = 35.0;
    app
}

#[test]
fn the_start_page() {
    let mut app = app(false);
    let day_s = 86_400;
    let now_s = crate::updates::now_s();
    for (name, ago_s) in [
        ("Calibration.goo", 8 * day_s),
        ("Chess rook.3mf", 7 * day_s),
        ("Hex tray.stl", 2 * day_s + 3_600),
        ("Dragon bust.encrust", day_s + 7_200),
        ("Bench.encrust", day_s + 3_600),
    ] {
        app.machine
            .recent
            .note(&PathBuf::from("/plates").join(name), now_s - ago_s);
    }
    picture("start", app);
}

/// The page under its lights after a minute of snow, a ball rolled from the drop zone's. The
/// clock and the flakes' order are the harness's own, so every run draws the same.
#[test]
fn the_start_page_under_snow() {
    let mut app = app(false);
    app.view.season.snow = Some(crate::ui::Snow::default());
    app.view.season.garland = Some(crate::ui::Garland::default());
    for file in ["Hex tray.stl", "Chess rook.3mf", "Dragon bust.encrust"] {
        let path = PathBuf::from("/plates").join(file);
        app.machine.recent.note(&path, crate::updates::now_s());
    }
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    harness.run_steps(600);
    let zone = harness.get_by_label(&crate::i18n::tr!("start-zone")).rect();
    let along = |x: f32| zone.left_top() + egui::vec2(x, -3.0);
    harness.hover_at(along(200.0));
    harness.step();
    harness.drag_at(along(200.0));
    for step in 0..60 {
        harness.hover_at(along(200.0 + 8.0 * step as f32));
        harness.step();
    }
    harness.drop_at(along(672.0));
    harness.run_steps(20);
    harness.snapshot("start_snow");
    harness.state_mut().machine.general.appearance = crate::prefs::Appearance::Light;
    harness.run_steps(2);
    harness.snapshot("start_snow_light");
    let off = crate::i18n::tr!("start-decorations-off");
    harness.get_by_label(&off).click();
    harness.run_steps(2);
    assert!(!harness.state().machine.general.decorations);
    let on = crate::i18n::tr!("start-decorations-on");
    assert!(harness.query_by_label(&on).is_some(), "it can come back");
}

#[test]
fn an_empty_plate() {
    let mut app = app(false);
    app.view.options.started = true;
    picture("empty_plate", app);
}

#[test]
fn a_picked_model() {
    picture("picked_model", pictured());
}

/// The app with the Settings window open, on the first support profile.
fn with_settings() -> SlicerApp {
    let mut app = app(false);
    app.view.options.started = true;
    crate::panels::toggle_settings(&mut app.machine);
    app
}

#[test]
fn the_settings_window() {
    let mut results = SnapshotResults::new();
    results.extend(picture("settings", with_settings()));
    let mut form = with_settings();
    let settings = &mut form.machine.settings;
    settings.pick_support(&form.machine.slicing.catalogue, "heavy");
    settings.editing_support = true;
    results.extend(picture("settings_support_form", form));
    let mut leaving = with_settings();
    let settings = &mut leaving.machine.settings;
    settings.pick_support(&leaving.machine.slicing.catalogue, "heavy");
    settings.editing_support = true;
    let draft = settings.support.as_mut().expect("Heavy ships");
    draft.values.middle.diameter_mm += 0.5;
    settings.close();
    results.extend(picture("settings_unsaved_question", leaving));
    let mut auto = with_settings();
    let settings = &mut auto.machine.settings;
    settings.pick_auto(&auto.machine.slicing.catalogue, "default");
    settings.editing_support = true;
    results.extend(picture("settings_auto_form", auto));
    // Not General: it names the profile folder, which is a different path on every desk.
    let mut hollow = with_settings();
    hollow
        .machine
        .settings
        .turn_to(crate::settings::Section::Hollow);
    results.extend(picture("settings_hollow", hollow));
}

#[test]
fn the_sheet_of_keys() {
    let mut app = app(false);
    app.view.options.started = true;
    app.view.options.sheet = true;
    picture("sheet", app);
}

/// A second key of the user's on Select, with the way back to its own, and Measure
/// recording with Cmd Shift K pressed, waiting for Done.
#[test]
fn the_sheet_of_keys_recording_one() {
    use crate::shortcuts::Action;
    use crate::shortcuts::keymap::{self, Keymap, Slot};
    let mut app = app(false);
    app.view.options.started = true;
    app.view.options.sheet = true;
    let chord = egui::KeyboardShortcut::new(egui::Modifiers::COMMAND, egui::Key::U);
    keymap::change(|keymap| keymap.assign(Action::Pick(Tool::Position), 1, chord));
    keymap::record(Some(Slot {
        action: Action::Pick(Tool::Measure),
        index: 0,
    }));
    let mut pressed = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::K,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::COMMAND.plus(egui::Modifiers::SHIFT),
        }],
        ..Default::default()
    };
    crate::shortcuts::take(&egui::Context::default(), &mut pressed);
    let results = picture("sheet_recording", app);
    keymap::record(None);
    keymap::install(Keymap::default());
    drop(results);
}

/// Find over a picked model with `hol` typed: the tool, the actions and the models it finds.
#[test]
fn the_find_palette() {
    let mut app = pictured();
    app.view.options.find = true;
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    harness
        .ctx
        .data_mut(|data| data.insert_temp(egui::Id::new("find"), "hol".to_owned()));
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("find");
    let _ = harness.take_snapshot_results();
}

#[test]
fn the_machine_and_resin_window() {
    let mut results = SnapshotResults::new();
    results.extend(picture(
        "machines_resins",
        with_machines(app(false), "resins"),
    ));
    let mut machine = with_machines(app(false), "machine");
    machine.machine.settings.tab = crate::settings::Tab::Machine;
    results.extend(picture("machines_machine", machine));
    results.extend(picture("machines_none", with_nothing(app(false), false)));
    results.extend(picture("machines_no_resin", with_nothing(app(false), true)));
}

/// This plate's card with two boards on the network: a profile listing one names it on a
/// plain row, one listing both offers the other, an idle one puts Slice and send over the
/// press, Send once the plate is sliced and Start print once the file landed, the all-plates
/// caret once two plates hold a model, on or off with the primary, and the ring opens a sheet.
#[test]
fn the_printers_on_the_network() {
    let (bench_a, bench_b) = (("Bench A", 133, "aa"), ("Bench B", 140, "bb"));
    let mut results = SnapshotResults::new();
    results.extend(picture("plate_send_bound", on_the_network(&[bench_a])));
    results.extend(picture(
        "plate_send_list",
        on_the_network(&[bench_a, bench_b]),
    ));
    results.extend(picture("plate_send_idle", on_the_network(&[bench_b])));
    let mut every = on_the_network(&[bench_b]);
    every.doc.scene.duplicate_plate(0);
    every.doc.scene.show_plate(0);
    results.extend(picture("plate_send_every", every));
    let mut every_off = on_the_network(&[bench_b]);
    every_off.doc.scene.duplicate_plate(0);
    every_off.doc.scene.show_plate(0);
    let cube = &mut every_off.doc.scene.objects_mut()[0];
    let placed = cube.transform;
    cube.supports
        .add(core_geometry::Vec3::new(10.0, 10.0, 0.0), placed, 0);
    results.extend(picture("plate_send_every_off", every_off));
    let mut sheet = on_the_network(&[bench_a, bench_b]);
    crate::profiles::follow_plate(&mut sheet.window());
    sheet.doc.scene.duplicate_plate(0);
    sheet.doc.scene.duplicate_plate(0);
    let usb = (Some("elegoo-mars-3-pro".to_owned()), None);
    sheet.doc.scene.set_plate_machine(2, usb);
    sheet.doc.scene.show_plate(0);
    sheet.machine.network.send_sheet = Some(crate::network::SendSheet::default());
    results.extend(picture("send_plates", sheet));
    let mut landed = on_the_network(&[bench_b]);
    let plate = landed.doc.scene.active_key();
    let file = "Cube.goo".to_owned();
    (landed.machine.network.sent).insert("sdcp:bb".to_owned(), Landed { file, plate });
    results.extend(picture("plate_send_landed", landed));
    let mut sliced = on_the_network(&[bench_b]);
    let scene = &sliced.doc.scene;
    let inputs = crate::slicing::SliceInputs::of(&sliced.machine.slicing, scene, 0);
    (sliced.machine.slicing).keep(scene.active_key(), "Cube.goo".into(), inputs, false);
    results.extend(picture("plate_send_sliced", sliced));
    let mut sheet = on_the_network(&[bench_a]);
    sheet.machine.network.open = Some("sdcp:aa".to_owned());
    results.extend(picture("printer_sheet", sheet));
}

/// A preview being cut, a file waiting on a printer, a model that came in broken, and
/// what happened last, stacked at the foot of the stage.
#[test]
fn the_notices_at_the_foot_of_the_stage() {
    let mut app = pictured();
    let cube = app.doc.scene.objects_mut().first_mut();
    cube.expect("the pictured plate holds a cube")
        .summary
        .diagnostics
        .boundary_edges = 3;
    let plate = app.doc.scene.active_key();
    let file = "Dragon bust.goo".to_owned();
    (app.machine.network.sent).insert("sdcp:bb".to_owned(), Landed { file, plate });
    app.machine.status = crate::status::Status::Info("Dragon bust.goo is on Workshop".to_owned());
    // Never polled, so the cut stays under way while the window is drawn.
    let cutting = app.machine.slicing.cutting();
    app.machine
        .preview
        .build(&app.doc.scene, cutting)
        .expect("the plate holds a cube");
    app.machine.slicing.resin_id = None;
    picture("notices", app);
}

/// Check listing, before any layer is read, a copy of the cube past the plate's edge and the
/// cube with the copy standing into it, which the models card tags.
#[test]
fn check_listing_models_past_the_plate_and_models_that_meet() {
    let mut app = pictured();
    let scene = &mut app.doc.scene;
    let cube = scene
        .selection()
        .first()
        .copied()
        .expect("the pictured plate picks a cube");
    scene.duplicate(cube, core_geometry::Vec3::new(4.0, 2.0, 0.0));
    scene.duplicate(cube, core_geometry::Vec3::new(app.doc.plate.x_mm, 0.0, 0.0));
    scene.select(Some(cube));
    app.doc.meeting.start(&app.doc.scene, true);
    for _ in 0..10_000 {
        if !app.doc.meeting.poll() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    app.tool = Tool::Check;
    picture("check_plate", app);
}

/// Pieces cut from a model with a long name: each row cuts the name short and keeps what the
/// piece is, in the ink of its kind.
#[test]
fn pieces_of_a_long_named_model_keep_what_they_are() {
    picture("model_pieces", pieces());
}

#[test]
fn pieces_in_the_light() {
    let mut app = pieces();
    app.machine.general.appearance = crate::prefs::Appearance::Light;
    picture("model_pieces_light", app);
}

/// The pictured plate with its cube and copies of it named as a half, a half, a dowel and a
/// plug of one long-named model.
fn pieces() -> SlicerApp {
    use core_engine::project::PieceRole;
    let mut app = pictured();
    let scene = &mut app.doc.scene;
    let cube = scene
        .selection()
        .first()
        .copied()
        .expect("the pictured plate picks a cube");
    let model = crate::scene::ModelName::from("crustling_armoured_turtle_v3_final.stl");
    let steps = [
        Some(PieceRole::Upper),
        Some(PieceRole::Lower),
        Some(PieceRole::Dowel(1)),
        Some(PieceRole::Plug(1)),
    ];
    let mut ids = vec![cube];
    for (at, _) in steps.iter().enumerate().skip(1) {
        let offset = core_geometry::Vec3::new(12.0 * at as f32, 0.0, 0.0);
        ids.extend(scene.duplicate(cube, offset));
    }
    for (id, step) in ids.into_iter().zip(steps) {
        if let Some(object) = scene.get_mut(id) {
            object.name = model.then(step);
        }
    }
    scene.select(Some(cube));
    app
}

/// The printer's Network tab with two boards of its model listed and named, and a third
/// found on the network still to tick.
#[test]
fn the_printers_a_profile_sends_to() {
    let mut app = with_machines(app(false), "network");
    app.machine.settings.tab = crate::settings::Tab::Network;
    app.machine.network.printers = vec![
        board("3D Printer", "aa", 133),
        board("3D Printer", "bb", 140),
        board("3D Printer", "cc", 151),
    ];
    let heard = |state: &str, busy: bool| {
        crate::network::Reading::State(printer_link::State {
            state: state.to_owned(),
            busy,
            ..printer_link::State::default()
        })
    };
    app.machine.network.hear("sdcp:aa", heard("printing", true));
    app.machine.network.hear("sdcp:bb", heard("idle", false));
    if let Some(draft) = app.machine.settings.printer.as_mut() {
        draft.values.connection = printer_profiles::Connection::Sdcp;
        draft.values.machines = vec![
            printer_profiles::NetworkMachine {
                name: "Bench A".to_owned(),
                address: "192.168.1.133".to_owned(),
                board: Some("aa".to_owned()),
            },
            printer_profiles::NetworkMachine {
                name: "Bench B".to_owned(),
                address: "192.168.1.140".to_owned(),
                board: Some("bb".to_owned()),
            },
        ];
    }
    picture("machines_network", app);
}

#[test]
fn the_chip_opening_its_machines_and_its_resins() {
    let mut results = SnapshotResults::new();
    for (name, part) in [("chip_machines", "Machine, "), ("chip_resins", "Resin, ")] {
        let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), pictured());
        harness.get_by_label_contains(part).click();
        harness.run_steps(SETTLE_FRAMES);
        harness.snapshot(name);
        results.extend(harness.take_snapshot_results());
    }
}

/// The agents' ring beside the chip and the list it opens: one agent at work on its model,
/// another waiting with its own on an older extension, offered the window's (ADR 0462, 0455).
#[test]
fn the_agents_ring_opening_its_list() {
    use crate::agents::{Agent, Job, State};
    let job = |id: &str, model: &str, revision, clean| {
        Some(Job {
            id: id.into(),
            model: model.into(),
            revision,
            clean,
        })
    };
    let working = Agent {
        client: Some("code-agent".into()),
        version: None,
        started_s: 0,
        state: State::Working {
            tool: "check".into(),
            job: Some("bust-2".into()),
            since_s: crate::agents::now_s(),
        },
        job: job("bust-2", "/m/Dragon bust.stl", 4, None),
    };
    let waiting = Agent {
        client: Some("chat-app".into()),
        version: Some("0.1.0".into()),
        started_s: 0,
        state: State::Idle,
        job: job("cube-1", "/m/cube.stl", 2, Some(true)),
    };
    let mut app = pictured();
    app.machine.agents.list = vec![working, waiting];
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    harness.get_by_label("Agents").click();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("agents_ring");
}

/// The recipes dropped from Prepare for print's row over the plate card, one of the user's
/// named too long for the list.
#[test]
fn the_recipes_of_prepare_for_print() {
    let mut app = pictured();
    let text = core_recipe::BUILT_IN[0].1.replace(
        "Prepare for print",
        "Busts on heavy supports, hollowed thin",
    );
    let catalogue = &mut app.machine.slicing.catalogue;
    catalogue.save_recipe("busts", &text).expect("writable");
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), app);
    harness.get_by_label("Prepare for print").click();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("prepare_recipes");
}

#[test]
fn the_menus_of_the_bar() {
    let mut results = SnapshotResults::new();
    for (name, title) in [
        ("menu_file", "File"),
        ("menu_edit", "Edit"),
        ("menu_view", "View"),
    ] {
        let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), pictured());
        harness.get_by_label(title).click();
        harness.run_steps(SETTLE_FRAMES);
        harness.snapshot(name);
        results.extend(harness.take_snapshot_results());
    }
}

#[test]
fn a_picked_model_in_the_light() {
    let mut app = pictured();
    app.machine.general.appearance = crate::prefs::Appearance::Light;
    picture("picked_model_light", app);
}

#[test]
fn the_settings_pages_of_the_window_itself() {
    let mut results = SnapshotResults::new();
    for (name, section, light) in [
        (
            "settings_appearance",
            crate::settings::Section::Appearance,
            false,
        ),
        ("settings_updates", crate::settings::Section::Updates, false),
        (
            "settings_appearance_light",
            crate::settings::Section::Appearance,
            true,
        ),
    ] {
        let mut app = with_settings();
        app.machine.settings.turn_to(section);
        if light {
            app.machine.general.appearance = crate::prefs::Appearance::Light;
        }
        results.extend(picture(name, app));
    }
}

/// A release newer than any build, with notes grouped as the release writes them.
fn offered() -> crate::updates::Offer {
    use crate::updates::Note;
    let item = |text: &str| Note::Item(text.to_owned());
    crate::updates::Offer {
        version: crate::updates::Version::parse("9.0.0").expect("a version"),
        notes: vec![
            Note::Heading("Supports".to_owned()),
            item("Light theme, and System to follow the desktop."),
            item("Find a setting at the top of the Settings list."),
            Note::Heading("Faster".to_owned()),
            item("Island check about 3 × faster on a full plate."),
            Note::Heading("Fixed".to_owned()),
            item("Drain holes keep their taper after undo."),
            item("A .goo file over 2 GB is written whole."),
        ],
        download: None,
        published_s: Some(crate::updates::now_s() - 3 * 86_400),
    }
}

#[test]
fn an_update_found_told_and_installed() {
    use crate::updates::{Progress, Stage, Step};
    let mut results = SnapshotResults::new();

    let mut found = with_settings();
    found
        .machine
        .settings
        .turn_to(crate::settings::Section::Updates);
    found.machine.updates.stage = Stage::Offered(offered());
    results.extend(picture("settings_updates_found", found));

    let mut told = pictured();
    told.machine.updates.stage = Stage::Offered(offered());
    results.extend(picture("update_notice", told));

    let mut sheet = pictured();
    sheet.machine.updates.stage = Stage::Offered(offered());
    sheet.machine.updates.sheet = true;
    results.extend(picture("update_sheet", sheet));

    let mut downloading = pictured();
    let progress = std::sync::Arc::new(Progress::default());
    progress.expect(38 << 20);
    progress.add(12 << 20);
    progress.enter(Step::Download);
    let (_sender, reply) = std::sync::mpsc::channel();
    downloading.machine.updates.stage = Stage::Installing {
        offer: offered(),
        reply,
        progress,
        started: web_time::Instant::now(),
    };
    downloading.machine.updates.sheet = true;
    results.extend(picture("update_download", downloading));
}

/// The report sheet: as a crash opens it, and once the report went to the issue form.
#[test]
fn the_report_sheet_after_a_crash_and_handed_over() {
    let mut results = SnapshotResults::new();
    let mut crashed = pictured();
    crashed.machine.report.open = true;
    crashed.machine.report.crash = Some(
        "Encrust 0.9.0, thread 'main' panicked at crates/core-slicer/src/a.rs:1:2:\n\
         index out of bounds\n\n   0: core_slicer::slice::layer"
            .to_owned(),
    );
    results.extend(picture("report_crashed", crashed));

    let mut handed = pictured();
    handed.machine.report.open = true;
    handed.machine.report.handed = true;
    handed.machine.report.what = "The supports stand off the model.".to_owned();
    results.extend(picture("report_handed", handed));
}

/// Prepare for print waiting in its row: at a pause, and at a gate that stopped it.
#[test]
fn prepare_for_print_waiting_in_its_row() {
    let mut results = SnapshotResults::new();
    let waiting = |name: &str, steps: &str| {
        let mut app = pictured();
        let text = format!("name = \"{name}\"\nformat = 1\n{steps}");
        let catalogue = &mut app.machine.slicing.catalogue;
        catalogue.save_recipe("waits", &text).expect("writable");
        app.tools.prepare.recipe = "waits".to_owned();
        let (doc, tools, machine) = (&mut app.doc, &mut app.tools, &mut app.machine);
        crate::prepare::start(doc, tools, machine).expect("the cube is picked");
        // The harness draws without polling; the run is moved on as the window's frames would.
        for _ in 0..10 {
            if app.tools.prepare.waiting().is_some() {
                break;
            }
            let (doc, tools, machine) = (&mut app.doc, &mut app.tools, &mut app.machine);
            crate::prepare::poll(doc, tools, machine, true);
        }
        app
    };
    let paused = "[[step]]\ndo = \"arrange\"\n\
        [[step]]\ndo = \"pause\"\nmessage = \"Look at the wall\"\n";
    results.extend(picture("prepare_paused", waiting("Paused", paused)));
    let gate = "[[step]]\ndo = \"gate\"\nstop_if = \"true\"\nmessage = \"Drill a hole by hand\"\n";
    results.extend(picture("prepare_failed", waiting("Gated", gate)));
}

/// The Recipes page: the table with a recipe of the user's picked, that recipe open with its
/// steps folded, then with a condition that does not read, and the names a condition can read.
#[test]
fn the_recipes_page() {
    let mut results = SnapshotResults::new();
    let text = core_recipe::BUILT_IN[0]
        .1
        .replace("Prepare for print", "Busts");
    let with_mine = || {
        let mut app = with_settings();
        let catalogue = &mut app.machine.slicing.catalogue;
        catalogue.save_recipe("busts", &text).expect("writable");
        app.machine
            .settings
            .turn_to(crate::settings::Section::Recipes);
        app.machine.settings.recipe_pick = Some("busts".to_owned());
        app
    };
    results.extend(picture("settings_recipes", with_mine()));
    let mut form = with_mine();
    let entry = core_recipe::find("busts", [("busts", text.as_str())]).expect("kept");
    form.machine.settings.open_recipe(&entry);
    let draft = form.machine.settings.recipe.as_mut().expect("open");
    draft.values.steps[0].when = "!turned &&".to_owned();
    results.extend(picture("settings_recipe_form", form));
    let mut folded = with_mine();
    folded.machine.settings.open_recipe(&entry);
    results.extend(picture("settings_recipe_chain", folded));
    let mut listing = with_mine();
    listing.machine.settings.open_recipe(&entry);
    let mut harness = drawn(Harness::builder().with_size(WINDOW).wgpu(), listing);
    crate::panels::unfold_recipe_steps(&harness.ctx, "busts", 1);
    harness.run_steps(SETTLE_FRAMES);
    let first = harness.get_all_by_label("Insert a value").next();
    first.expect("the first step has a When").click();
    harness.run_steps(SETTLE_FRAMES);
    harness.snapshot("settings_recipe_names");
    results.extend(harness.take_snapshot_results());
}
