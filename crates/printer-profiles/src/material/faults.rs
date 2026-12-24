//! What a resin's numbers would have the printer do that no good print comes out of, each of
//! them a number its field takes.

use super::{LayerPeel, MaterialProfile};
use crate::PrinterProfile;

/// How far a retract may miss its lift before it is said, mm: a rounded figure misses by less.
const EVEN_MM: f32 = 0.05;

/// One such setting, of the bottom layers where `bottom`, of every other one where not.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PrintFault {
    /// The light has no power, so nothing cures.
    NoLight { bottom: bool },
    /// The plate never lifts, so nothing peels off the film.
    NoLift { bottom: bool },
    /// The plate does not come back down as far as it went up, both stages counted, mm.
    Uneven {
        bottom: bool,
        lift_mm: f32,
        retract_mm: f32,
    },
}

impl MaterialProfile {
    /// The faults this resin prints with on `printer`; a lift the machine holds itself is its
    /// firmware's to answer for, unless the resin's table for it states one.
    pub fn faults_on(&self, printer: &PrinterProfile) -> Vec<PrintFault> {
        let here = self.on(printer);
        let held = printer.locked.unstated_by(&self.printer_table);
        let holds_lift = held.lift_distance_mm.is_some();
        let of_block = |bottom: bool| {
            let power = if bottom {
                here.bottom_light_pwm
            } else {
                here.light_pwm
            };
            let light = (power == 0).then_some(PrintFault::NoLight { bottom });
            let peel = (!holds_lift).then(|| here.peel(bottom).fault(bottom));
            light.into_iter().chain(peel.flatten())
        };
        let bottom = (here.bottom_layers > 0).then(|| of_block(true));
        of_block(false)
            .chain(bottom.into_iter().flatten())
            .collect()
    }
}

impl LayerPeel {
    fn fault(&self, bottom: bool) -> Option<PrintFault> {
        let lift_mm = self.lift_mm + self.second_lift_mm;
        let retract_mm = self.retract_mm + self.second_retract_mm;
        if lift_mm <= 0.0 {
            return Some(PrintFault::NoLift { bottom });
        }
        ((lift_mm - retract_mm).abs() > EVEN_MM).then_some(PrintFault::Uneven {
            bottom,
            lift_mm,
            retract_mm,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::PrinterTuning;

    fn faults(edit: impl Fn(&mut MaterialProfile)) -> Vec<PrintFault> {
        let mut resin = MaterialProfile::default();
        edit(&mut resin);
        resin.faults_on(&PrinterProfile::default())
    }

    #[test]
    fn a_stock_resin_has_none_and_a_rounded_retract_is_none() {
        assert_eq!(faults(|_| ()), []);
        assert_eq!(faults(|resin| resin.retract_distance_mm = 6.02), []);
    }

    #[test]
    fn a_retract_that_misses_its_lift_either_way_is_said_with_both() {
        for retract_mm in [1.0, 9.0] {
            let found = faults(|resin| resin.retract_distance_mm = retract_mm);
            let uneven = PrintFault::Uneven {
                bottom: false,
                lift_mm: 6.0,
                retract_mm,
            };
            assert_eq!(found, [uneven]);
        }
    }

    #[test]
    fn a_second_stage_counts_towards_both_ways() {
        let found = faults(|resin| {
            resin.second_stage.lift_distance_mm = 3.0;
            resin.second_stage.retract_distance_mm = 2.0;
            resin.retract_distance_mm = 7.0;
        });
        assert_eq!(found, [], "6 + 3 up, 7 + 2 down");
    }

    #[test]
    fn no_light_and_no_lift_are_said_for_the_block_that_has_them() {
        let dark = faults(|resin| resin.light_pwm = 0);
        assert_eq!(dark, [PrintFault::NoLight { bottom: false }]);
        let still = faults(|resin| resin.bottom_lift_distance_mm = 0.0);
        assert_eq!(still, [PrintFault::NoLift { bottom: true }]);
    }

    fn vat() -> PrinterProfile {
        PrinterProfile {
            locked: PrinterTuning {
                lift_distance_mm: Some(0.05),
                ..PrinterTuning::default()
            },
            ..PrinterProfile::default()
        }
    }

    #[test]
    fn a_vat_that_holds_its_own_lift_is_not_judged_by_it() {
        assert_eq!(MaterialProfile::default().faults_on(&vat()), []);
    }

    #[test]
    fn a_lift_the_resins_table_states_over_the_vats_own_is_judged() {
        let mut resin = MaterialProfile {
            retract_distance_mm: 9.0,
            ..MaterialProfile::default()
        };
        resin.printer_table.lift_distance_mm = Some(6.0);
        let uneven = PrintFault::Uneven {
            bottom: false,
            lift_mm: 6.0,
            retract_mm: 9.0,
        };
        assert_eq!(resin.faults_on(&vat()), [uneven]);
    }
}
