use serde::{Deserialize, Serialize};

use crate::ranges::{self, Held};

/// The second stage of a two-speed peel; zero distances leave one stage. A retract's second
/// stage is part of its whole travel; see `docs/decisions/0363-a-peel-has-two-stages.md`.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SecondStage {
    pub lift_distance_mm: f32,
    pub lift_speed_mm_min: f32,
    pub retract_distance_mm: f32,
    pub retract_speed_mm_min: f32,
    pub bottom_lift_distance_mm: f32,
    pub bottom_lift_speed_mm_min: f32,
    pub bottom_retract_distance_mm: f32,
    pub bottom_retract_speed_mm_min: f32,
}

impl SecondStage {
    /// Whether any lift or retract here moves at all.
    pub fn is_used(&self) -> bool {
        [
            self.lift_distance_mm,
            self.retract_distance_mm,
            self.bottom_lift_distance_mm,
            self.bottom_retract_distance_mm,
        ]
        .iter()
        .any(|distance| *distance > 0.0)
    }

    /// Each number by its key, with the range it is held to; a stage not used states no speed.
    pub(crate) fn fields(&self) -> [Held; 8] {
        let speed = 0.0..=*ranges::SPEED_MM_MIN.end();
        [
            (
                "second_stage.lift_distance_mm",
                self.lift_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "second_stage.lift_speed_mm_min",
                self.lift_speed_mm_min,
                speed.clone(),
            ),
            (
                "second_stage.retract_distance_mm",
                self.retract_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "second_stage.retract_speed_mm_min",
                self.retract_speed_mm_min,
                speed.clone(),
            ),
            (
                "second_stage.bottom_lift_distance_mm",
                self.bottom_lift_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "second_stage.bottom_lift_speed_mm_min",
                self.bottom_lift_speed_mm_min,
                speed.clone(),
            ),
            (
                "second_stage.bottom_retract_distance_mm",
                self.bottom_retract_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "second_stage.bottom_retract_speed_mm_min",
                self.bottom_retract_speed_mm_min,
                speed,
            ),
        ]
    }
}
