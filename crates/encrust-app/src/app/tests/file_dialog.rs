//! What waits while a file dialog is open over the window.

use std::path::PathBuf;
use std::time::Duration;

use egui_kittest::kittest::Queryable as _;

use super::*;

/// Opens a dialog that is backed out of, its answer not acted on until `dialogs::take`.
fn open_a_dialog() {
    crate::dialogs::show(|| None, |_, _| {});
    assert!(crate::dialogs::is_open());
}

/// Runs frames of `app` until `done`, at most 10 s.
fn wait(app: &mut SlicerApp, done: impl Fn(&SlicerApp) -> bool) {
    let ctx = egui::Context::default();
    for _ in 0..1000 {
        #[cfg(target_os = "macos")]
        crate::dialogs::run_waiting();
        crate::dialogs::take(&mut app.window(), &ctx);
        app.take_in(&ctx);
        if done(app) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("nothing waits longer than 10 s");
}

/// BUG: Save and start over emptied the plate under a dialog opened meanwhile, so the file named
/// in it was written from an empty plate.
#[test]
fn a_project_written_under_a_dialog_keeps_its_plate_until_the_answer() {
    let path = std::env::temp_dir().join(format!("encrust-dialog-{}.encrust", std::process::id()));
    let _ = std::fs::remove_file(&path);
    let mut app = super::super::states::app(true);
    app.doc.project.path = Some(path.clone());
    project::new_project(&mut app.window());
    let mut harness = egui_kittest::Harness::builder().build_ui_state(
        |ui, app: &mut SlicerApp| project::guard_close(ui, &mut app.window()),
        app,
    );
    harness.run_steps(2);
    harness.get_by_label(&tr!("project-save-and-new")).click();
    harness.run_steps(3);
    let app = harness.state_mut();
    assert!(app.doc.project.writing().is_some(), "the write has begun");

    open_a_dialog();
    let ctx = egui::Context::default();
    for _ in 0..1000 {
        if path.exists() {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    // The worker answers just after the file is in place.
    std::thread::sleep(Duration::from_millis(100));
    app.take_in(&ctx);
    assert_eq!(app.doc.scene.objects().len(), 1, "kept under the dialog");

    wait(app, |app| app.doc.scene.is_empty());
    let _ = std::fs::remove_file(path);
}

#[test]
fn a_file_dropped_under_a_dialog_opens_after_the_answer() {
    let mut app = SlicerApp::default();
    open_a_dialog();
    app.dropped.push(Handed::Path(PathBuf::from("missing.stl")));
    app.take_in(&egui::Context::default());
    assert_eq!(app.dropped.len(), 1, "held under the dialog");

    wait(&mut app, |app| app.machine.status.is_error());
    assert!(app.dropped.is_empty(), "opened once");
}
