use printer_profiles::PlateInset;

use super::super::states::{PRINTER, app};

/// BUG: an inset saved in the printer form showed only after picking another printer and
/// back, because an edit that keeps the volume left the drawn plate as it was.
#[test]
fn a_saved_inset_shows_on_the_plate_at_once() {
    let mut app = app(false);
    let mut profile = app
        .machine
        .slicing
        .printer
        .clone()
        .expect("the pictured printer is in use");
    let inset = PlateInset {
        min_x_mm: 1.5,
        ..PlateInset::default()
    };
    profile.plate_inset = Some(inset);
    crate::profiles::printer_edited(&mut app.window(), profile, PRINTER.to_owned());
    assert_eq!(app.doc.plate.inset, inset);
}

/// A printer picked for the plate in front is one undo step, which puts the plate and the
/// printer in hand back (ADR 0498).
#[test]
fn a_printer_picked_for_a_plate_is_undone_and_redone() {
    const MARS: &str = "elegoo-mars-3-pro";
    let mut app = app(false);
    crate::profiles::follow_plate(&mut app.window());
    let catalogue = &mut app.machine.slicing.catalogue;
    let mars = catalogue.printer(MARS).expect("ships").profile.clone();
    catalogue
        .save_printer(MARS, &mars)
        .expect("the directory is writable");
    crate::profiles::apply_printer(&mut app.window(), mars, Some(MARS.to_owned()));
    crate::profiles::follow_plate(&mut app.window());
    let on_plate = |app: &crate::app::SlicerApp| app.doc.scene.plates()[0].entry.printer.clone();
    assert_eq!(on_plate(&app).as_deref(), Some(MARS));

    let (scene, tools, slicing) = (&mut app.doc.scene, &mut app.tools, &mut app.machine.slicing);
    assert!(
        app.doc.history.undo(scene, tools, slicing),
        "the pick is an edit"
    );
    crate::profiles::follow_plate(&mut app.window());
    assert_eq!(
        on_plate(&app).as_deref(),
        Some(PRINTER),
        "the plate is back"
    );
    assert_eq!(
        app.machine.slicing.printer_id.as_deref(),
        Some(PRINTER),
        "in hand too"
    );

    let (scene, tools, slicing) = (&mut app.doc.scene, &mut app.tools, &mut app.machine.slicing);
    assert!(app.doc.history.redo(scene, tools, slicing));
    crate::profiles::follow_plate(&mut app.window());
    assert_eq!(app.machine.slicing.printer_id.as_deref(), Some(MARS));
}
