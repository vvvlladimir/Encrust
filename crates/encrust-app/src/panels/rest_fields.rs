//! The rests at each stop of a peel, every layer's and then the bottom block's own, in both
//! the print settings and the resin form (ADR 0479).

use printer_profiles::{Rests, Waits};

use crate::i18n::tr;
use crate::ui::{number_row, subheading};

/// Every layer's three rests, then the bottom block's, which follow them until one is changed.
pub fn rows(ui: &mut egui::Ui, waits: &mut Waits, step: f64) {
    let mut normal = waits.rests_s();
    three(ui, &mut normal, step);
    let [before_lift_s, after_lift_s, after_retract_s] = normal;
    *waits = Waits {
        before_lift_s,
        after_lift_s,
        after_retract_s,
        ..*waits
    };
    let was_bottom = waits.rests_of_block_s(true);

    subheading(ui, &tr!("print-bottom-rests"));
    let mut bottom = was_bottom;
    three(ui, &mut bottom, step);
    if bottom != was_bottom || waits.bottom.is_some() {
        *waits = waits.with_bottom(Rests::from_s(bottom));
    }
}

fn three(ui: &mut egui::Ui, rests: &mut [f32; 3], step: f64) {
    let labels = [
        tr!("print-before-lift"),
        tr!("print-after-lift"),
        tr!("print-after-retract"),
    ];
    for (label, value) in labels.iter().zip(rests.iter_mut()) {
        number_row(ui, label, value, &tr!("unit-s"), step, 0.0..=60.0, 2);
    }
}
