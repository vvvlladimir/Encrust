//! A resin setting as a file another program wrote states it, kept only where a printer
//! could take it: a tilting vat's file carries placeholders, and some programs write zeros.

use crate::{Rests, WaitMode, Waits};

/// A lift or retract distance in millimetres, or `None` for a placeholder.
pub fn stated_distance_mm(value: f32) -> Option<f32> {
    // A tilting vat's file states the layer height or zero; the shortest real peel is a few
    // millimetres, so half of one is the floor.
    (0.5..=100.0).contains(&value).then_some(value)
}

/// A lift or retract speed in millimetres a minute, or `None` for a placeholder.
pub fn stated_speed_mm_min(value: f32) -> Option<f32> {
    // A tilting vat's file states 0.05; real peels run at tens to a few hundred mm/min.
    (1.0..=1000.0).contains(&value).then_some(value)
}

/// A wait or a light-off delay in seconds, or `None` where it cannot be one.
pub fn stated_wait_s(value: f32) -> Option<f32> {
    (0.0..=600.0).contains(&value).then_some(value)
}

/// A UV power as the 0 to 255 a resin holds, or `None` for a value no panel takes.
pub fn stated_pwm(value: u16) -> Option<u8> {
    // Zero is a field the file never set, not a resin printing with the light off.
    u8::try_from(value).ok().filter(|pwm| *pwm > 0)
}

/// The three rests a container states, as waits that rest where any of them is a wait at
/// all and turn the light off otherwise; `None` where one cannot be a wait.
pub fn stated_rests(before_lift_s: f32, after_lift_s: f32, after_retract_s: f32) -> Option<Waits> {
    let [before_lift_s, after_lift_s, after_retract_s] =
        [before_lift_s, after_lift_s, after_retract_s].map(stated_wait_s);
    let waits = Waits {
        mode: WaitMode::Rest,
        before_lift_s: before_lift_s?,
        after_lift_s: after_lift_s?,
        after_retract_s: after_retract_s?,
        bottom: None,
    };
    let resting = waits.before_lift_s + waits.after_lift_s + waits.after_retract_s > 0.0;
    Some(Waits {
        mode: if resting {
            WaitMode::Rest
        } else {
            WaitMode::LightOff
        },
        ..waits
    })
}

/// The rests a container states for the bottom block and for every other layer, each
/// before lift, after lift, after retract; resting where any is a wait at all.
pub fn stated_rests_by_block(bottom_s: [f32; 3], normal_s: [f32; 3]) -> Option<Waits> {
    let [before, after_lift, after_retract] = normal_s;
    stated_rests(before, after_lift, after_retract)
        .map(|waits| stated_bottom_rests(waits, bottom_s))
}

/// `waits` with the bottom block's rests a container states apart; as they were where any
/// of those is no wait at all.
pub fn stated_bottom_rests(waits: Waits, bottom_s: [f32; 3]) -> Waits {
    let [Some(before), Some(after_lift), Some(after_retract)] = bottom_s.map(stated_wait_s) else {
        return waits;
    };
    let [normal_before, normal_after_lift, normal_after_retract] = waits.rests_s();
    let mode = if before + after_lift + after_retract > 0.0 {
        WaitMode::Rest
    } else {
        waits.mode
    };
    Waits {
        mode,
        before_lift_s: normal_before,
        after_lift_s: normal_after_lift,
        after_retract_s: normal_after_retract,
        bottom: None,
    }
    .with_bottom(Rests::from_s([before, after_lift, after_retract]))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tilting_vats_placeholders_are_not_taken_for_motion() {
        // The Saturn 4 Ultra's file states its 0.035 mm layer and 0.05 mm/min.
        assert_eq!(stated_distance_mm(0.035), None);
        assert_eq!(stated_speed_mm_min(0.05), None);
        assert_eq!(stated_distance_mm(0.0), None);
        assert_eq!(stated_distance_mm(5.3), Some(5.3));
        assert_eq!(stated_speed_mm_min(61.0), Some(61.0));
    }

    #[test]
    fn a_speed_in_the_wrong_unit_is_dropped_rather_than_kept() {
        assert_eq!(stated_speed_mm_min(4260.0 * 60.0), None);
    }

    #[test]
    fn a_wait_is_any_non_negative_time_short_of_ten_minutes() {
        assert_eq!(stated_wait_s(0.0), Some(0.0));
        assert_eq!(stated_wait_s(-1.0), None);
        assert_eq!(stated_wait_s(f32::NAN), None);
    }

    #[test]
    fn rests_of_nothing_turn_the_light_off_and_a_bad_one_drops_them_all() {
        let waits = |rests: Option<Waits>| rests.map(|waits| waits.mode);
        assert_eq!(waits(stated_rests(0.0, 0.0, 0.0)), Some(WaitMode::LightOff));
        assert_eq!(waits(stated_rests(0.0, 1.5, 0.0)), Some(WaitMode::Rest));
        assert_eq!(waits(stated_rests(1.0, -1.0, 1.0)), None);
    }

    #[test]
    fn a_bottom_block_resting_apart_keeps_its_own_rests() {
        let waits = stated_rests_by_block([1.0, 2.0, 3.0], [0.0; 3]).expect("waits");
        assert_eq!(waits.mode, WaitMode::Rest);
        assert_eq!(waits.rests_of_block_s(true), [1.0, 2.0, 3.0]);
        assert_eq!(waits.rests_s(), [0.0; 3]);
        let same = stated_rests_by_block([4.0, 5.0, 6.0], [4.0, 5.0, 6.0]).expect("waits");
        assert_eq!(same.bottom, None);
        let bad_bottom = stated_rests_by_block([-1.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
        assert_eq!(
            bad_bottom,
            stated_rests(1.0, 0.0, 0.0),
            "a bad bottom rest drops only the bottom's"
        );
        assert_eq!(stated_rests_by_block([0.0; 3], [-1.0, 0.0, 0.0]), None);
    }

    #[test]
    fn a_power_is_one_to_full() {
        assert_eq!(stated_pwm(217), Some(217));
        assert_eq!(stated_pwm(0), None);
        assert_eq!(stated_pwm(256), None);
    }
}
