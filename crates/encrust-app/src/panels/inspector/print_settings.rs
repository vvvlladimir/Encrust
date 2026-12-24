use printer_profiles::{Limit, MaterialProfile, PrinterLimits, PrinterTuning, WaitMode, ranges};

use super::layers;
use crate::i18n::tr;
use crate::panels::rest_fields;
use crate::slicing::Slicing;
use crate::state::Machine;
use crate::ui::{
    Carried, Held, Segment, Segmented, carried_row, describe, hint, icon, limit_verdict,
    limited_row, readings, secondary_button, section, subheading,
};

mod cautions;

/// How this plate is cut and exposed: a form opened from the top bar. Its edits change the
/// plate's copy, never the profiles, and last only while the plate is in hand (ADR 0380).
pub fn ui(ui: &mut egui::Ui, machine: &mut Machine) {
    let (locked, limits, binary_only) = machine
        .slicing
        .printer
        .as_ref()
        .map(|printer| {
            let binary_only = printer.display.binary_only;
            (printer.locked.clone(), printer.limits.clone(), binary_only)
        })
        .unwrap_or_default();
    let mut way = layers::PrinterWay::default();
    layers::layers(ui, machine, &mut way);
    section(ui, &tr!("print-exposure"), None, |ui| {
        describe(ui, &tr!("print-exposure-help"));
        exposure(ui, &mut machine.slicing, &locked, &limits);
        if locked.transition_layers.is_none() {
            transition(ui, &mut machine.slicing.material, &limits.transition_layers);
        }
        cautions::of_exposure(ui, &machine.slicing);
    });
    layers::bands(ui, machine, &mut way);
    if !binary_only {
        layers::edges(ui, machine);
    }
    motion_and_waits(ui, &mut machine.slicing, &locked, &limits);
    if way.taken {
        let printer = machine.slicing.printer_id.clone();
        let resin = machine.slicing.resin_id.clone();
        machine.settings.open_machines(
            &machine.slicing.catalogue,
            printer.as_deref(),
            resin.as_deref(),
        );
    }
}

/// The peel and the waits the printer leaves to the plate, and what is wrong with the peel.
fn motion_and_waits(
    ui: &mut egui::Ui,
    slicing: &mut Slicing,
    locked: &PrinterTuning,
    limits: &PrinterLimits,
) {
    let waits = !locked.locks_waiting();
    let moves = [
        locked.lift_distance_mm,
        locked.lift_speed_mm_min,
        locked.retract_speed_mm_min,
    ]
    .iter()
    .any(Option::is_none);
    if !waits && !moves && cautions::of_motion(slicing).is_empty() {
        return;
    }
    section(ui, &tr!("print-motion-waits"), None, |ui| {
        if moves {
            describe(ui, &tr!("print-motion-help"));
            motion(ui, &mut slicing.material, locked, limits);
        }
        for line in cautions::of_motion(slicing) {
            hint(ui, &line);
        }
        if waits {
            describe(ui, &tr!("print-waiting-help"));
            waiting(ui, &mut slicing.material, locked, limits);
        }
    });
}

/// The way back to the printer's and resin's settings, once the panel holds others.
pub fn action(ui: &mut egui::Ui, machine: &mut Machine) {
    let clicked = ui
        .add_enabled_ui(machine.slicing.print_settings_edited(), |ui| {
            secondary_button(ui, icon::RESET, &tr!("print-use-profiles")).clicked()
        })
        .inner;
    if clicked {
        let profiles = machine.slicing.profile_settings();
        machine.slicing.put_print_settings(profiles);
    }
}

/// The normal exposure follows the layer height, and says so until it is touched; see
/// `docs/decisions/0128`.
fn exposure(
    ui: &mut egui::Ui,
    slicing: &mut Slicing,
    locked: &PrinterTuning,
    limits: &PrinterLimits,
) {
    let was = slicing.rescaled().map(|rescaled| rescaled.exposure_s);
    let material = &mut slicing.material;
    if locked.bottom_layers.is_none() {
        bottom_layers_row(ui, material, &limits.bottom_layers);
    }
    let carried = if locked.exposure_s.is_none() {
        exposure_row(ui, material, &limits.exposure_s, was)
    } else {
        Carried::Untouched
    };
    if locked.bottom_exposure_s.is_none() {
        limited_row(
            ui,
            &tr!("print-bottom-exposure"),
            &mut material.bottom_exposure_s,
            &tr!("unit-s"),
            0.1,
            ranges::BOTTOM_EXPOSURE_S,
            Some(2),
            Held::unexplained(&limits.bottom_exposure_s),
        );
    }
    match carried {
        Carried::Edited => slicing.exposure_edited(),
        Carried::Reverted => slicing.revert_exposure(),
        Carried::Untouched => {}
    }
    if let Some(rescaled) = slicing.rescaled() {
        hint(
            ui,
            &tr!(
                "print-carried",
                exposure = format!("{:.2}", rescaled.exposure_s),
                from = format!("{:.0}", rescaled.from_mm * 1000.0),
                to = format!("{:.0}", slicing.layer_height_mm() * 1000.0)
            ),
        );
    }
}

fn bottom_layers_row(ui: &mut egui::Ui, material: &mut MaterialProfile, limit: &Limit) {
    let label = tr!("print-bottom-layers");
    let held = Held::bottom_layers(limit);
    limited_row(
        ui,
        &label,
        &mut material.bottom_layers,
        "",
        0.2,
        ranges::BLOCK_LAYERS,
        None,
        held,
    );
}

/// The normal exposure, carried from `was` when the layer height moved, and its verdict.
fn exposure_row(
    ui: &mut egui::Ui,
    material: &mut MaterialProfile,
    limit: &Limit,
    was: Option<f32>,
) -> Carried {
    let unit = tr!("unit-s");
    let carried = carried_row(
        ui,
        &tr!("print-exposure"),
        &mut material.exposure_s,
        &unit,
        0.01,
        limit.range(ranges::EXPOSURE_S),
        2,
        was,
    );
    limit_verdict(
        ui,
        Held::unexplained(limit),
        material.exposure_s,
        &unit,
        Some(2),
    );
    carried
}

fn transition(ui: &mut egui::Ui, material: &mut MaterialProfile, limit: &Limit) {
    subheading(ui, &tr!("print-transition"));
    let mut transition = u32::from(material.transition_layers);
    let label = tr!("print-transition-layers");
    if limited_row(
        ui,
        &label,
        &mut transition,
        "",
        0.2,
        ranges::BLOCK_LAYERS,
        None,
        Held::unexplained(limit),
    ) {
        material.transition_layers = transition.min(u32::from(u16::MAX)) as u16;
    }
    let step_s = (material.bottom_exposure_s - material.exposure_s)
        / (f32::from(material.transition_layers) + 1.0);
    readings(
        ui,
        &[
            (tr!("print-transition-type"), tr!("print-linear")),
            (
                tr!("print-step"),
                tr!("value-s", value = format!("{step_s:.2}")),
            ),
        ],
    );
}

/// What the printer waits for between moves: one light-off delay, or a rest at each stop.
/// A printer that takes one mode only is shown in it, with no choice.
fn waiting(
    ui: &mut egui::Ui,
    material: &mut MaterialProfile,
    locked: &PrinterTuning,
    limits: &PrinterLimits,
) {
    // A held mode is shown, not written: the run puts the machine's locks over the resin.
    let held = locked.held_wait_mode();
    if held.is_none() {
        wait_mode(ui, material);
    }
    match held.unwrap_or(material.waits.mode) {
        WaitMode::LightOff if locked.light_off_delay_s.is_none() => {
            limited_row(
                ui,
                &tr!("print-light-off"),
                &mut material.light_off_delay_s,
                &tr!("unit-s"),
                0.05,
                ranges::REST_S,
                Some(2),
                Held::unexplained(&limits.light_off_delay_s),
            );
        }
        WaitMode::Rest if locked.waits.is_none() => {
            rest_fields::rows(ui, &mut material.waits, 0.05);
        }
        _ => {}
    }
}

/// The choice between one light-off delay and a rest at each stop.
fn wait_mode(ui: &mut egui::Ui, material: &mut MaterialProfile) {
    let mut mode = material.waits.mode;
    let modes = [
        Segment::new(WaitMode::LightOff, tr!("print-light-off")),
        Segment::new(WaitMode::Rest, tr!("print-resting")),
    ];
    if Segmented::new(&modes)
        .width(ui.available_width())
        .show(ui, &mut mode)
    {
        material.waits.mode = mode;
    }
}

/// The peel, less what the printer locks.
fn motion(
    ui: &mut egui::Ui,
    material: &mut MaterialProfile,
    locked: &PrinterTuning,
    limits: &PrinterLimits,
) {
    if locked.lift_distance_mm.is_none() {
        limited_row(
            ui,
            &tr!("print-lift"),
            &mut material.lift_distance_mm,
            &tr!("unit-mm"),
            0.1,
            ranges::LIFT_MM,
            Some(2),
            Held::unexplained(&limits.lift_distance_mm),
        );
    }
    let speeds = [
        (
            tr!("print-lift-speed"),
            locked.lift_speed_mm_min,
            &mut material.lift_speed_mm_min,
            &limits.lift_speed_mm_min,
        ),
        (
            tr!("print-retract-speed"),
            locked.retract_speed_mm_min,
            &mut material.retract_speed_mm_min,
            &limits.retract_speed_mm_min,
        ),
    ];
    let unit = tr!("unit-mm-min");
    for (label, locked, value, limit) in speeds {
        if locked.is_none() {
            limited_row(
                ui,
                &label,
                value,
                &unit,
                1.0,
                ranges::SPEED_MM_MIN,
                Some(1),
                Held::unexplained(limit),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use egui_kittest::kittest::Queryable as _;

    use super::*;
    use crate::ui::theme;

    /// The form and its foot for the shipped printer `id`, after the theme has been put on.
    fn form_for(id: &str) -> egui_kittest::Harness<'static, Machine> {
        let mut machine = Machine::default();
        let printer = machine
            .slicing
            .catalogue
            .printer(id)
            .expect("a shipped machine")
            .profile
            .clone();
        machine.slicing.set_printer(printer, None);
        let mut dressed = false;
        let mut harness = egui_kittest::Harness::builder()
            .with_size(egui::vec2(360.0, 2000.0))
            .build_ui_state(
                move |ui, machine: &mut Machine| {
                    if dressed {
                        super::ui(ui, machine);
                        action(ui, machine);
                    } else {
                        theme::apply(ui.ctx());
                        dressed = true;
                    }
                },
                machine,
            );
        harness.run_steps(3);
        harness
    }

    #[test]
    fn a_binary_only_machine_offers_no_edge_smoothing() {
        let shown = |id| {
            form_for(id)
                .query_by_label_contains("Edge smoothing")
                .is_some()
        };
        assert!(shown("elegoo-saturn-4-ultra"));
        assert!(!shown("creality-halot-x1"), "a binary-only machine");
    }

    #[test]
    fn the_way_to_the_printer_is_offered_once() {
        let form = form_for("elegoo-saturn-4-ultra");
        assert!(form.query_by_label_contains("so no layer can").is_some());
        assert!(
            form.query_by_label_contains("exposure cannot vary")
                .is_some()
        );
        let ways = form.query_all_by_label("Open printer settings").count();
        assert_eq!(ways, 1, "two refusals, one way to the printer's settings");
    }

    #[test]
    fn a_plate_that_never_lifts_is_said_under_its_motion() {
        let mut form = form_for("elegoo-mars-3");
        let said = "never lifts between the layers";
        assert!(form.query_by_label_contains(said).is_none());

        form.state_mut().slicing.material.lift_distance_mm = 0.0;
        form.run_steps(2);
        assert!(form.query_by_label_contains(said).is_some());
    }

    #[test]
    fn an_exposure_the_file_rounds_is_said_under_it() {
        let mut form = form_for("elegoo-mars-3");
        let slicing = &mut form.state_mut().slicing;
        slicing.format = core_pipeline::SlicedFormat::Cxline;
        slicing.material.exposure_s = 2.34;
        slicing.material.bottom_exposure_s = 30.0;
        form.run_steps(2);
        assert!(form.query_by_label_contains("2.34 s").is_some());
    }

    #[test]
    fn an_edited_plate_goes_back_to_the_profiles() {
        let mut form = form_for("elegoo-saturn-4-ultra");
        assert!(!form.state().slicing.print_settings_edited());

        form.state_mut().slicing.edges.blur_px = 2;
        form.run_steps(2);

        form.get_by_label_contains("Use the profiles' settings")
            .click();
        form.run_steps(2);
        assert!(!form.state().slicing.print_settings_edited());
    }
}
