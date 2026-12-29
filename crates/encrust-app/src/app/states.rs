//! The window in the states the tests that draw it start from: on a real machine, with or
//! without a cube picked on the plate.

use std::path::PathBuf;
use std::sync::Arc;

use egui_kittest::{Harness, HarnessBuilder};

use super::SlicerApp;
use crate::files::Handed;
use crate::ui::theme::dressed;

/// The machine the panels are pictured with, so its volume and its fields are a real one.
pub(super) const PRINTER: &str = "elegoo-saturn-4-ultra";

/// Frames enough for every fold, fade and knob to come to rest.
pub(super) const SETTLE_FRAMES: usize = 30;

/// Twelve facets of a 20 mm cube, as an exporter writes an ASCII STL.
fn cube_stl() -> String {
    let corner = |index: usize| {
        [index & 1, index >> 1 & 1, index >> 2 & 1].map(|bit| if bit == 0 { 0.0 } else { 20.0 })
    };
    let faces: [[usize; 3]; 12] = [
        [0, 2, 3],
        [0, 3, 1],
        [4, 5, 7],
        [4, 7, 6],
        [0, 1, 5],
        [0, 5, 4],
        [1, 3, 7],
        [1, 7, 5],
        [3, 2, 6],
        [3, 6, 7],
        [2, 0, 4],
        [2, 4, 6],
    ];
    let mut text = String::from("solid cube\n");
    for face in faces {
        text.push_str("facet normal 0 0 0\nouter loop\n");
        for index in face {
            let [x, y, z] = corner(index);
            text.push_str(&format!("vertex {x} {y} {z}\n"));
        }
        text.push_str("endloop\nendfacet\n");
    }
    text.push_str("endsolid cube\n");
    text
}

/// Where a panel was drawn, `None` while it is away.
pub(super) fn panel(harness: &Harness<'_, SlicerApp>, id: &str) -> Option<egui::Rect> {
    egui::PanelState::load(&harness.ctx, egui::Id::new(id)).map(|state| state.outer_rect)
}

/// The window on the pictured machine and a resin, with one cube picked on the plate when
/// `cube`.
pub(super) fn app(cube: bool) -> SlicerApp {
    static PLATES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
    let mut app = SlicerApp::default();
    app.machine.network.hold = true;
    let plate = PLATES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let mut catalogue = own_printer(&format!("plate-{plate}"));
    save_resin(
        &mut catalogue,
        "standard-grey",
        "Standard grey",
        "Standard",
        2.2,
    );
    let profile = catalogue
        .printer(PRINTER)
        .expect("the pictured printer ships")
        .profile
        .clone();
    app.machine.slicing.catalogue = catalogue;
    crate::profiles::apply_printer(&mut app.window(), profile, Some(PRINTER.to_owned()));
    if cube {
        let file = Handed::Bytes {
            name: PathBuf::from("Cube.stl"),
            bytes: Arc::from(cube_stl().into_bytes()),
            beside: Arc::from([]),
        };
        let imported = crate::import::prepare(&file, &app.doc.plate, &mut |_| {})
            .expect("a closed cube imports");
        let id = app.doc.scene.insert(imported);
        app.doc.scene.select(Some(id));
    }
    app
}

/// `app` with its plate cut and the cut measured, as Preview and Check find it once the
/// runs behind them finish; `app` stands in Preview or on Check, which ask for the cut.
#[cfg_attr(
    not(feature = "snapshots"),
    expect(dead_code, reason = "only pictured")
)]
pub(super) fn cut(mut app: SlicerApp) -> SlicerApp {
    // One pass starts the cut, the next its measurement.
    for _ in 0..2 {
        app.refresh_preview();
        while app.machine.preview.poll(&mut app.machine.status) {
            std::thread::sleep(std::time::Duration::from_millis(1));
        }
    }
    app
}

/// `app` drawn as the window would, by `builder`, until it comes to rest.
pub(super) fn drawn(
    builder: HarnessBuilder<SlicerApp>,
    app: SlicerApp,
) -> Harness<'static, SlicerApp> {
    let mut harness = builder.build_ui_state(
        dressed(|ui, app: &mut SlicerApp| app.window().show(ui)),
        app,
    );
    harness.run_steps(SETTLE_FRAMES);
    harness
}

/// Where the area `id` was last drawn.
pub(super) fn area(harness: &Harness<'_, SlicerApp>, id: &str) -> egui::Rect {
    let area = (harness.ctx).memory(|memory| memory.area_rect(egui::Id::new(id)));
    area.unwrap_or_else(|| panic!("{id} is drawn"))
}

/// The pictured machine and two resins on it.
pub(super) fn with_machines(mut app: SlicerApp, name: &str) -> SlicerApp {
    let mut catalogue = own_printer(name);
    save_resin(
        &mut catalogue,
        "standard-grey",
        "Standard grey",
        "Standard",
        2.2,
    );
    save_resin(
        &mut catalogue,
        "abs-like-tough",
        "ABS-like tough",
        "ABS-like",
        2.4,
    );
    app.machine.slicing.catalogue = catalogue;
    crate::panels::open_machines(&mut app.machine);
    app
}

/// Opens the form of the first resin of the machine in hand.
pub(super) fn open_resin(app: &mut SlicerApp) {
    let settings = &mut app.machine.settings;
    let printer = settings.printer.as_ref().expect("a machine is picked");
    let node = crate::settings::Node::Resin {
        printer: printer.id.clone(),
        resin: "standard-grey".to_owned(),
    };
    settings.pick(&app.machine.slicing.catalogue, node);
    settings.editing_resin = true;
}

/// The window over `machines` of the user's own and none of their resins: the pictured
/// machine, or none at all.
pub(super) fn with_nothing(mut app: SlicerApp, machines: bool) -> SlicerApp {
    app.machine.slicing.catalogue = match machines {
        true => own_printer("no-resin"),
        false => {
            crate::profiles::clear_printer(&mut app.window());
            let dir = std::env::temp_dir()
                .join(format!("encrust-snapshots-empty-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            printer_profiles::Catalogue::with_root(&dir)
                .expect("a missing directory reads as empty")
        }
    };
    crate::panels::open_machines(&mut app.machine);
    app
}

/// The pictured machine installed in a directory of the test's own, so the pictures never
/// read or write the user's profiles.
fn own_printer(name: &str) -> printer_profiles::Catalogue {
    let dir = std::env::temp_dir().join(format!("encrust-snapshots-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut catalogue =
        printer_profiles::Catalogue::with_root(&dir).expect("a missing directory reads as empty");
    let printer = catalogue
        .printer(PRINTER)
        .expect("the pictured printer ships")
        .profile
        .clone();
    catalogue
        .save_printer(PRINTER, &printer)
        .expect("the directory is writable");
    catalogue
}

/// A resin of type `kind` on the pictured machine, exposed for `exposure_s`.
fn save_resin(
    catalogue: &mut printer_profiles::Catalogue,
    id: &str,
    name: &str,
    kind: &str,
    exposure_s: f32,
) {
    use printer_profiles::{MaterialProfile, PrinterTuning, ResinDetails};

    let color = match kind {
        "Standard" => [0x8a, 0x8f, 0x96],
        _ => [0x5d, 0x6f, 0x7e],
    };
    let mut resin = MaterialProfile {
        name: name.to_owned(),
        details: ResinDetails {
            kind: kind.to_owned(),
            color,
            ..ResinDetails::default()
        },
        ..MaterialProfile::default()
    };
    let tuning = PrinterTuning {
        exposure_s: Some(exposure_s),
        ..PrinterTuning::default()
    };
    resin.printers.insert(PRINTER.to_owned(), tuning);
    catalogue
        .save_resin(id, &resin)
        .expect("the directory is writable");
}
