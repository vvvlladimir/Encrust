//! The rests at each stop of a peel, every layer's and then the bottom block's own, in both
//! the print settings and the resin form (ADR 0479).

use printer_profiles::{Rests, WaitMode, Waits, ranges};

use crate::i18n::tr;
use crate::ui::{number_row, subheading};

/// Every layer's three rests, then the bottom block's, which follow them until one is changed;
/// shown even over a light-off resin, and a rest typed makes it rest, as `resin set` does.
pub fn rows(ui: &mut egui::Ui, waits: &mut Waits, step: f64) {
    let mut rested = Waits {
        mode: WaitMode::Rest,
        ..*waits
    };
    let mut normal = rested.rests_s();
    let mut typed = three(ui, &mut normal, step);
    let [before_lift_s, after_lift_s, after_retract_s] = normal;
    rested = Waits {
        before_lift_s,
        after_lift_s,
        after_retract_s,
        ..rested
    };
    let was_bottom = rested.rests_of_block_s(true);

    subheading(ui, &tr!("print-bottom-rests"));
    let mut bottom = was_bottom;
    typed |= three(ui, &mut bottom, step);
    if bottom != was_bottom || rested.bottom.is_some() {
        rested = rested.with_bottom(Rests::from_s(bottom));
    }
    if typed {
        *waits = rested;
    }
}

/// The three rests of one block; whether one was changed.
fn three(ui: &mut egui::Ui, rests: &mut [f32; 3], step: f64) -> bool {
    let labels = [
        tr!("print-before-lift"),
        tr!("print-after-lift"),
        tr!("print-after-retract"),
    ];
    let mut typed = false;
    for (label, value) in labels.iter().zip(rests.iter_mut()) {
        typed |= number_row(ui, label, value, &tr!("unit-s"), step, ranges::REST_S, 2);
    }
    typed
}

#[cfg(test)]
mod tests {
    use egui::accesskit::Role;
    use egui_kittest::kittest::Queryable as _;

    use super::*;
    use crate::ui::theme::dressed;

    fn every_layers_before_lift<'h>(
        harness: &'h egui_kittest::Harness<'_, Waits>,
    ) -> egui_kittest::Node<'h> {
        harness
            .get_all_by_role_and_label(Role::SpinButton, "Before lift")
            .next()
            .expect("every layer's row is drawn before the bottom block's")
    }

    #[test]
    fn a_rest_typed_over_a_light_off_resin_is_kept_and_makes_it_rest() {
        let builder = egui_kittest::Harness::builder().with_size(egui::vec2(480.0, 400.0));
        let mut harness = builder.build_ui_state(
            dressed(|ui, waits| {
                rows(ui, waits, 0.05);
            }),
            Waits::default(),
        );
        harness.run_steps(3);
        every_layers_before_lift(&harness).click();
        harness.run_steps(3);
        every_layers_before_lift(&harness).type_text("2");
        harness.run_steps(3);
        harness.key_press(egui::Key::Enter);
        harness.run_steps(3);
        let waits = harness.state();
        assert_eq!(
            waits.before_lift_s, 2.0,
            "the typed 2 s is kept, not put back to 0"
        );
        assert_eq!(
            waits.mode,
            WaitMode::Rest,
            "a rest typed makes the resin rest"
        );
    }
}
