//! The window's Print settings for one run: exposure, motion and waits typed over the resin's
//! own numbers, which the resin file keeps.

use anyhow::{Result, bail};
use printer_profiles::{MaterialProfile, PrinterProfile, Rests, WaitMode, ranges};

use crate::args::given;
use crate::numbers::{layers, within};

/// The waits a resting printer takes, which holding the light off rules out.
const WAITS: [&str; 6] = [
    "wait_before_lift",
    "wait_after_lift",
    "wait_after_retract",
    "bottom_wait_before_lift",
    "bottom_wait_after_lift",
    "bottom_wait_after_retract",
];

/// Print settings typed for this run, each absent one the resin's.
#[derive(Debug, Clone, Default, clap::Args)]
#[command(next_help_heading = "Exposure and motion")]
pub struct ResinSet {
    /// Seconds each layer above the bottom ones is lit, at the layer height this run cuts at.
    #[arg(long, value_name = "S", value_parser = within(ranges::EXPOSURE_S))]
    pub exposure: Option<f32>,

    /// Seconds each bottom layer is lit.
    #[arg(long, value_name = "S", value_parser = within(ranges::BOTTOM_EXPOSURE_S))]
    pub bottom_exposure: Option<f32>,

    /// How many layers count as bottom layers.
    #[arg(long, value_name = "N", value_parser = layers::<u32>)]
    pub bottom_layers: Option<u32>,

    /// Layers the exposure steps down over from the bottom one to the normal one.
    #[arg(long, value_name = "N", value_parser = layers::<u16>)]
    pub transition_layers: Option<u16>,

    /// Seconds the light stays off between layers; it makes the printer hold the light off
    /// rather than rest.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S), conflicts_with_all = WAITS)]
    pub light_off_delay: Option<f32>,

    /// How far the plate lifts after each layer above the bottom ones, millimetres; it comes
    /// back down as far unless --retract-distance says otherwise.
    #[arg(long, value_name = "MM", value_parser = within(ranges::LIFT_MM))]
    pub lift_distance: Option<f32>,

    /// How fast it lifts, millimetres a minute.
    #[arg(long, value_name = "MM/MIN", value_parser = within(ranges::SPEED_MM_MIN))]
    pub lift_speed: Option<f32>,

    /// How far it comes back down, millimetres, its slow last stretch apart.
    #[arg(long, value_name = "MM", value_parser = within(ranges::LIFT_MM))]
    pub retract_distance: Option<f32>,

    /// How fast it comes back down, millimetres a minute.
    #[arg(long, value_name = "MM/MIN", value_parser = within(ranges::SPEED_MM_MIN))]
    pub retract_speed: Option<f32>,

    /// Seconds the printer rests before each lift; any wait makes it rest rather than hold
    /// the light off.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub wait_before_lift: Option<f32>,

    /// Seconds it rests after each lift.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub wait_after_lift: Option<f32>,

    /// Seconds it rests after each retract.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub wait_after_retract: Option<f32>,

    /// Seconds the printer rests before each bottom layer's lift, where it differs from the
    /// others'; any bottom wait makes it rest.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub bottom_wait_before_lift: Option<f32>,

    /// Seconds it rests after each bottom layer's lift.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub bottom_wait_after_lift: Option<f32>,

    /// Seconds it rests after each bottom layer's retract.
    #[arg(long, value_name = "S", value_parser = within(ranges::REST_S))]
    pub bottom_wait_after_retract: Option<f32>,

    /// The light's power over the layers, 0 to 255, where the printer takes it.
    #[arg(long, value_name = "0-255")]
    pub light_power: Option<u8>,

    /// The light's power over the bottom layers, 0 to 255.
    #[arg(long, value_name = "0-255")]
    pub bottom_light_power: Option<u8>,
}

impl ResinSet {
    /// `tuned`, a resin as its printer starts from it, as this run prints it: carried along its
    /// curve to `layer_height_mm`, then the numbers typed put in as typed (ADR 0517).
    pub fn over(&self, tuned: &MaterialProfile, layer_height_mm: Option<f32>) -> MaterialProfile {
        let mut printed = match layer_height_mm {
            Some(height_mm) => tuned.rescaled_to(height_mm),
            None => tuned.clone(),
        };
        self.apply(&mut printed);
        printed
    }

    /// The flags typed, by name.
    pub fn flags_typed(&self) -> Vec<&'static str> {
        given([
            ("--exposure", self.exposure.is_some()),
            ("--bottom-exposure", self.bottom_exposure.is_some()),
            ("--bottom-layers", self.bottom_layers.is_some()),
            ("--transition-layers", self.transition_layers.is_some()),
            ("--light-off-delay", self.light_off_delay.is_some()),
            ("--lift-distance", self.lift_distance.is_some()),
            ("--lift-speed", self.lift_speed.is_some()),
            ("--retract-distance", self.retract_distance.is_some()),
            ("--retract-speed", self.retract_speed.is_some()),
            ("--wait-before-lift", self.wait_before_lift.is_some()),
            ("--wait-after-lift", self.wait_after_lift.is_some()),
            ("--wait-after-retract", self.wait_after_retract.is_some()),
            (
                "--bottom-wait-before-lift",
                self.bottom_wait_before_lift.is_some(),
            ),
            (
                "--bottom-wait-after-lift",
                self.bottom_wait_after_lift.is_some(),
            ),
            (
                "--bottom-wait-after-retract",
                self.bottom_wait_after_retract.is_some(),
            ),
            ("--light-power", self.light_power.is_some()),
            ("--bottom-light-power", self.bottom_light_power.is_some()),
        ])
        .collect()
    }

    /// Refuses the exposures for a file cut already, which keeps the ones its layers state.
    pub fn refuse_exposures(&self) -> Result<()> {
        let typed = [
            ("--exposure", self.exposure.is_some()),
            ("--bottom-exposure", self.bottom_exposure.is_some()),
            ("--bottom-layers", self.bottom_layers.is_some()),
            ("--transition-layers", self.transition_layers.is_some()),
        ];
        if let Some((flag, _)) = typed.iter().find(|(_, typed)| *typed) {
            bail!("{flag} does not apply to a file cut already: its layers keep their exposures");
        }
        Ok(())
    }

    /// Refuses a number `printer` would not print, holding the setting itself (ADR 0364).
    pub fn check_on(&self, printed: &MaterialProfile, printer: &PrinterProfile) -> Result<()> {
        let on = printed.on(printer);
        if on.waits.mode != printed.waits.mode {
            let (typed, does) = match printed.waits.mode {
                WaitMode::LightOff => (
                    self.light_off_delay.is_some(),
                    "rests around a layer, so --light-off-delay does not apply; --wait-after-retract \
                     and the waits beside it do",
                ),
                WaitMode::Rest => (
                    self.waits().iter().any(Option::is_some),
                    "holds the light off between layers, so the waits do not apply; \
                     --light-off-delay does",
                ),
            };
            if typed {
                bail!("{} {does}", printer.name);
            }
        }
        let held = (self.typed(printed).into_iter().zip(self.typed(&on)))
            .find(|((_, typed), (_, on))| typed.is_some() && typed != on);
        if let Some(((flag, _), (_, Some(on)))) = held {
            bail!(
                "{} sets this itself, at {on}, so {flag} does not apply; the resin's own table \
                 for the printer is where another value goes",
                printer.name
            );
        }
        Ok(())
    }

    /// Each flag typed that a printer may hold itself, with what `material` has there.
    fn typed(&self, material: &MaterialProfile) -> [(&'static str, Option<f32>); 8] {
        let of = |typed: bool, value: f32| typed.then_some(value);
        [
            (
                "--transition-layers",
                of(
                    self.transition_layers.is_some(),
                    f32::from(material.transition_layers),
                ),
            ),
            (
                "--light-power",
                of(self.light_power.is_some(), f32::from(material.light_pwm)),
            ),
            (
                "--bottom-light-power",
                of(
                    self.bottom_light_power.is_some(),
                    f32::from(material.bottom_light_pwm),
                ),
            ),
            (
                "--light-off-delay",
                of(self.light_off_delay.is_some(), material.light_off_delay_s),
            ),
            (
                "--lift-distance",
                of(self.lift_distance.is_some(), material.lift_distance_mm),
            ),
            (
                "--lift-speed",
                of(self.lift_speed.is_some(), material.lift_speed_mm_min),
            ),
            (
                "--retract-distance",
                of(
                    self.retract_distance.is_some(),
                    material.retract_distance_mm,
                ),
            ),
            (
                "--retract-speed",
                of(self.retract_speed.is_some(), material.retract_speed_mm_min),
            ),
        ]
    }

    fn waits(&self) -> [Option<f32>; 6] {
        [
            self.wait_before_lift,
            self.wait_after_lift,
            self.wait_after_retract,
            self.bottom_wait_before_lift,
            self.bottom_wait_after_lift,
            self.bottom_wait_after_retract,
        ]
    }

    /// `material` with every number typed here in place of its own.
    fn apply(&self, material: &mut MaterialProfile) {
        let set = |into: &mut f32, value: Option<f32>| *into = value.unwrap_or(*into);
        set(&mut material.exposure_s, self.exposure);
        set(&mut material.bottom_exposure_s, self.bottom_exposure);
        if let Some(delay_s) = self.light_off_delay {
            material.light_off_delay_s = delay_s;
            material.waits.mode = WaitMode::LightOff;
        }
        if let Some(lift_mm) = self.lift_distance {
            material.lift_by(lift_mm);
        }
        set(&mut material.retract_distance_mm, self.retract_distance);
        set(&mut material.lift_speed_mm_min, self.lift_speed);
        set(&mut material.retract_speed_mm_min, self.retract_speed);
        material.bottom_layers = self.bottom_layers.unwrap_or(material.bottom_layers);
        material.transition_layers = self.transition_layers.unwrap_or(material.transition_layers);
        material.light_pwm = self.light_power.unwrap_or(material.light_pwm);
        material.bottom_light_pwm = self.bottom_light_power.unwrap_or(material.bottom_light_pwm);
        let [before, after_lift, after_retract, bottom @ ..] = self.waits();
        let waits = [before, after_lift, after_retract];
        if waits.iter().any(Option::is_some) {
            let rests = &mut material.waits;
            rests.mode = WaitMode::Rest;
            set(&mut rests.before_lift_s, waits[0]);
            set(&mut rests.after_lift_s, waits[1]);
            set(&mut rests.after_retract_s, waits[2]);
        }
        if bottom.iter().any(Option::is_some) {
            let waits = &mut material.waits;
            waits.mode = WaitMode::Rest;
            let mut rests = waits.rests_of_block_s(true);
            for (rest, typed) in rests.iter_mut().zip(bottom) {
                set(rest, typed);
            }
            *waits = waits.with_bottom(Rests::from_s(rests));
        }
    }
}

#[cfg(test)]
mod tests {
    use printer_profiles::PrinterTuning;

    use super::*;

    #[test]
    fn numbers_typed_replace_the_resins_and_the_rest_stay() {
        let before = MaterialProfile::default();
        let set = ResinSet {
            exposure: Some(2.5),
            bottom_layers: Some(6),
            wait_after_lift: Some(1.0),
            ..ResinSet::default()
        };
        let material = set.over(&before, None);
        assert_eq!(material.exposure_s, 2.5);
        assert_eq!(material.bottom_layers, 6);
        assert_eq!(material.waits.mode, WaitMode::Rest, "a wait makes it rest");
        assert_eq!(material.waits.after_lift_s, 1.0);
        assert_eq!(material.bottom_exposure_s, before.bottom_exposure_s);
        assert_eq!(material.lift_speed_mm_min, before.lift_speed_mm_min);
    }

    #[test]
    fn a_bottom_wait_rests_the_bottom_block_alone() {
        let set = ResinSet {
            wait_after_retract: Some(1.0),
            bottom_wait_after_retract: Some(3.0),
            ..ResinSet::default()
        };
        let material = set.over(&MaterialProfile::default(), None);
        assert_eq!(material.waits.rests_of_block_s(true), [0.0, 0.0, 3.0]);
        assert_eq!(material.waits.rests_s(), [0.0, 0.0, 1.0]);
    }

    #[test]
    fn a_light_off_delay_makes_a_resting_resin_hold_the_light_off() {
        let mut resting = MaterialProfile::default();
        resting.waits.mode = WaitMode::Rest;
        resting.waits.after_retract_s = 0.5;
        let set = ResinSet {
            light_off_delay: Some(9.0),
            ..ResinSet::default()
        };
        let material = set.over(&resting, None);
        assert_eq!(material.light_off_s(), 9.0);
        assert_eq!(material.waits.rests_s(), [0.0; 3]);
    }

    /// A printer holding its lift at 0.05 mm and resting around each layer.
    fn holding() -> PrinterProfile {
        PrinterProfile {
            name: "Vat".to_owned(),
            locked: PrinterTuning {
                lift_distance_mm: Some(0.05),
                wait_mode: Some(WaitMode::Rest),
                ..PrinterTuning::default()
            },
            ..PrinterProfile::default()
        }
    }

    #[test]
    fn a_number_the_printer_holds_is_refused_unless_the_resins_table_states_it() {
        let set = ResinSet {
            lift_distance: Some(8.0),
            ..ResinSet::default()
        };
        let mut material = set.over(&MaterialProfile::default(), None);
        let refused = set.check_on(&material, &holding());
        let said = refused
            .expect_err("the vat runs its lift itself")
            .to_string();
        assert!(said.contains("--lift-distance does not apply"), "{said}");

        material.printer_table.lift_distance_mm = Some(4.0);
        assert!(set.check_on(&material, &holding()).is_ok());
    }

    #[test]
    fn a_wait_the_printer_does_not_make_is_refused_and_one_not_typed_is_not() {
        let set = ResinSet {
            light_off_delay: Some(1.0),
            ..ResinSet::default()
        };
        let material = set.over(&MaterialProfile::default(), None);
        assert!(set.check_on(&material, &holding()).is_err());
        let nothing = ResinSet::default();
        assert!(nothing.check_on(&material, &holding()).is_ok());
    }
}
