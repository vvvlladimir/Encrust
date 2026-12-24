//! Which range each number of a resin is held to, in its file as in the window and the flags.

use super::{Buffer, MaterialProfile};
use crate::ProfileError;
use crate::ranges::{self, Held, count};

impl MaterialProfile {
    /// Refuses the first number outside the range its field and its flag take.
    pub(super) fn hold_to_ranges(&self) -> Result<(), ProfileError> {
        ranges::hold(self.numbers())
    }

    /// Refuses a number no machine takes, as a printer's locks are held: a tilting vat locks its
    /// lift and speeds under the least a resin's own may be.
    pub(crate) fn hold_as_locked(&self) -> Result<(), ProfileError> {
        let numbers = self.numbers();
        let none = |(_, value, range): &&Held| *range.start() > 0.0 && *value <= 0.0;
        if let Some(&(field, value, _)) = numbers.iter().find(none) {
            return Err(ProfileError::NonPositive { field, value });
        }
        ranges::hold(numbers.into_iter().map(|(field, value, range)| {
            let least = range.start().min(0.0);
            (field, value, least..=*range.end())
        }))
    }

    /// Every number of the resin by its key, with the range it is held to.
    fn numbers(&self) -> Vec<Held> {
        let waits = self.waits.fields();
        let mut held = self.light();
        held.extend(self.motion());
        held.extend(waits.map(|(field, rest)| (field, rest, ranges::REST_S)));
        held.extend(self.second_stage.fields());
        held.extend(self.buffer.iter().flat_map(Buffer::fields));
        held.extend(self.fit());
        held.push(("details.price", self.details.price, ranges::PRICE));
        held
    }

    /// The layer, its light and the resin itself.
    fn light(&self) -> Vec<Held> {
        let layers = &ranges::BLOCK_LAYERS;
        let transition = u32::from(self.transition_layers);
        let mut held = vec![
            (
                "layer_height_mm",
                self.layer_height_mm,
                ranges::LAYER_HEIGHT_MM,
            ),
            ("exposure_s", self.exposure_s, ranges::EXPOSURE_S),
            (
                "bottom_exposure_s",
                self.bottom_exposure_s,
                ranges::BOTTOM_EXPOSURE_S,
            ),
            count("bottom_layers", self.bottom_layers, layers),
            count("transition_layers", transition, layers),
            ("light_off_delay_s", self.light_off_delay_s, ranges::REST_S),
            ("density_g_cm3", self.density_g_cm3, ranges::DENSITY_G_CM3),
            ("details.clarity", self.details.clarity, 0.0..=1.0),
        ];
        let bottom = self.bottom_light_off_delay_s;
        held.extend(bottom.map(|rest| ("bottom_light_off_delay_s", rest, ranges::REST_S)));
        let depth = self.penetration_depth_mm;
        held.extend(depth.map(|depth| ("penetration_depth_mm", depth, ranges::PENETRATION_MM)));
        held
    }

    fn motion(&self) -> Vec<Held> {
        let speed = ranges::SPEED_MM_MIN;
        vec![
            ("lift_distance_mm", self.lift_distance_mm, ranges::LIFT_MM),
            ("lift_speed_mm_min", self.lift_speed_mm_min, speed.clone()),
            (
                "retract_distance_mm",
                self.retract_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "retract_speed_mm_min",
                self.retract_speed_mm_min,
                speed.clone(),
            ),
            (
                "bottom_lift_distance_mm",
                self.bottom_lift_distance_mm,
                ranges::LIFT_MM,
            ),
            (
                "bottom_lift_speed_mm_min",
                self.bottom_lift_speed_mm_min,
                speed.clone(),
            ),
            (
                "bottom_retract_speed_mm_min",
                self.bottom_retract_speed_mm_min,
                speed,
            ),
        ]
    }

    /// The corrections a printed part is brought to size by.
    fn fit(&self) -> [Held; 9] {
        let fit = &self.compensation;
        let (pct, offset) = (ranges::SHRINK_PCT, ranges::OFFSET_MM);
        [
            ("compensation.shrink_x_pct", fit.shrink_x_pct, pct.clone()),
            ("compensation.shrink_y_pct", fit.shrink_y_pct, pct.clone()),
            ("compensation.shrink_z_pct", fit.shrink_z_pct, pct),
            (
                "compensation.hole_offset_mm",
                fit.hole_offset_mm,
                offset.clone(),
            ),
            (
                "compensation.outer_offset_mm",
                fit.outer_offset_mm,
                offset.clone(),
            ),
            (
                "compensation.bottom_hole_offset_mm",
                fit.bottom_hole_offset_mm,
                offset.clone(),
            ),
            (
                "compensation.bottom_outer_offset_mm",
                fit.bottom_outer_offset_mm,
                offset.clone(),
            ),
            (
                "compensation.parity_offset_mm",
                fit.parity_offset_mm,
                offset,
            ),
            (
                "compensation.layer_time_s",
                fit.layer_time_s,
                ranges::LAYER_TIME_S,
            ),
        ]
    }
}
