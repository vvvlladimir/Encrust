use printer_profiles::PrintFault;

use crate::i18n::tr;
use crate::slicing::Slicing;
use crate::ui::hint;

/// What the plate's exposure prints with that the user should know: no light, or a time the
/// file is too coarse to state.
pub(super) fn of_exposure(ui: &mut egui::Ui, slicing: &Slicing) {
    for fault in faults(slicing) {
        if let PrintFault::NoLight { bottom } = fault {
            hint(ui, &no_light(bottom));
        }
    }
    let material = &slicing.material;
    let asked = (material.exposure_s, material.bottom_exposure_s);
    for rounded in slicing.format.rounded_exposures(asked) {
        let format = slicing.format.extension();
        let asked = format!("{:.2}", rounded.asked_s);
        let stated = format!("{:.2}", rounded.stated_s);
        let line = if rounded.bottom {
            tr!(
                "print-rounded-bottom",
                format = format,
                asked = asked,
                stated = stated
            )
        } else {
            tr!(
                "print-rounded",
                format = format,
                asked = asked,
                stated = stated
            )
        };
        hint(ui, &line);
    }
}

/// The lines on a plate that never peels a layer, or does not come back as far as it lifted.
pub(super) fn of_motion(slicing: &Slicing) -> Vec<String> {
    faults(slicing).into_iter().filter_map(peel).collect()
}

fn faults(slicing: &Slicing) -> Vec<PrintFault> {
    (slicing.printer.as_ref()).map_or_else(Vec::new, |printer| slicing.material.faults_on(printer))
}

fn no_light(bottom: bool) -> String {
    if bottom {
        tr!("print-no-light-bottom")
    } else {
        tr!("print-no-light")
    }
}

fn peel(fault: PrintFault) -> Option<String> {
    let mm = |value: f32| tr!("value-mm", value = format!("{value:.2}"));
    Some(match fault {
        PrintFault::NoLight { .. } => return None,
        PrintFault::NoLift { bottom: false } => tr!("print-no-lift"),
        PrintFault::NoLift { bottom: true } => tr!("print-no-lift-bottom"),
        PrintFault::Uneven {
            bottom: false,
            lift_mm,
            retract_mm,
        } => tr!("print-uneven", lift = mm(lift_mm), retract = mm(retract_mm)),
        PrintFault::Uneven {
            bottom: true,
            lift_mm,
            retract_mm,
        } => tr!(
            "print-uneven-bottom",
            lift = mm(lift_mm),
            retract = mm(retract_mm)
        ),
    })
}
