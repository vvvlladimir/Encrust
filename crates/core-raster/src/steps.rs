use std::num::NonZeroU8;

/// Planes a layer is sampled at while its steps are smoothed: odd, so the middle one is the
/// plane a single sample would cut; see `docs/design/rasterisation.md`.
pub const STEP_SAMPLES: NonZeroU8 = NonZeroU8::new(5).expect("five is not zero");

/// How far round a support's section a step is drawn as one plane draws it, mm: a contact's
/// radius, so the surface hanging from it is not thinned there.
pub(crate) const HELD_MARGIN_MM: f32 = 0.2;

/// Half the width the hold fades out over at the margin's edge, mm, so it leaves no rim.
pub(crate) const HELD_FADE_MM: f32 = 0.1;

/// What dimming the step between two layers needs of the resin; see
/// `docs/decisions/0494-a-step-between-layers-is-dimmed-where-it-faces-the-plate.md`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LayerSteps {
    /// Light penetration depth `Dp` of the resin's working curve, mm.
    pub penetration_depth_mm: f32,
}

impl LayerSteps {
    /// The shading of one layer `thickness_mm` thick.
    pub(crate) fn of_layer(self, thickness_mm: f32) -> LayerShade {
        let passed = (-thickness_mm / self.penetration_depth_mm).exp();
        LayerShade {
            doses: std::array::from_fn(|share| dose(passed, share as f32 / 255.0)),
        }
    }
}

/// How one layer's sampled planes become one grey.
#[derive(Debug, Clone)]
pub(crate) struct LayerShade {
    /// `dose` at every 255th of the layer filled: a pixel's share is no finer than its greys.
    doses: [f32; 256],
}

impl LayerShade {
    /// One pixel's grey from its coverage on every plane, lowest first, `lead` the middle one:
    /// a surface facing the plate is dimmed, less by the share `held`; the rest keeps the middle.
    pub(crate) fn grey(&self, coverage: &[u8], lead: usize, held: u8) -> u8 {
        if coverage.iter().all(|&value| value == coverage[lead]) {
            return coverage[lead];
        }
        let half = coverage.len() / 2;
        let sum = |planes: &[u8]| planes.iter().map(|&value| u32::from(value)).sum::<u32>();
        let below = sum(&coverage[..half]);
        let above = sum(&coverage[coverage.len() - half..]);
        if above <= below {
            return coverage[lead];
        }
        let brightest = coverage.iter().copied().max().unwrap_or(0);
        let mean = sum(coverage) as f32 / coverage.len() as f32;
        let filled = (mean / f32::from(brightest) * 255.0).round() as usize;
        let dimmed = f32::from(brightest) * self.doses[filled.min(255)];
        let held = f32::from(held) / 255.0;
        (dimmed + (f32::from(coverage[lead]) - dimmed) * held).round() as u8
    }
}

/// The share of full exposure that cures the `filled` part of a layer nearest the film, light
/// of every later layer included: `(q^(1 - f) - q) / (1 - q)`, `q` being `passed`, `exp(-h / Dp)`.
fn dose(passed: f32, filled: f32) -> f32 {
    let filled = filled.clamp(0.0, 1.0);
    // A layer thin against `Dp` lets nearly all light through: the limit is linear.
    if 1.0 - passed < 1e-6 {
        return filled;
    }
    (passed.powf(1.0 - filled) - passed) / (1.0 - passed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A 0.05 mm layer of a resin whose `Dp` is 0.1 mm.
    fn shade() -> LayerShade {
        LayerSteps {
            penetration_depth_mm: 0.1,
        }
        .of_layer(0.05)
    }

    /// The light a 0.05 mm layer lets through at a `Dp` of 0.1 mm.
    fn passed() -> f32 {
        (-0.5f32).exp()
    }

    #[test]
    fn an_empty_layer_takes_no_light_and_a_full_one_all_of_it() {
        assert!(dose(passed(), 0.0).abs() < 1e-6);
        assert!((dose(passed(), 1.0) - 1.0).abs() < 1e-6);
    }

    #[test]
    fn half_a_layer_takes_the_dose_its_working_curve_asks() {
        // q = exp(-0.5) = 0.6065; (q^0.5 - q) / (1 - q) = (0.7788 - 0.6065) / 0.3935.
        let dose = dose(passed(), 0.5);
        assert!(
            (dose - 0.4378).abs() < 1e-3,
            "half of 0.05 mm at Dp 0.1 mm wants 0.4378 of the light, got {dose}"
        );
    }

    #[test]
    fn a_layer_thin_against_its_depth_is_dimmed_linearly() {
        let thin = (-1e-9f32).exp();
        let dose = dose(thin, 0.3);
        assert!((dose - 0.3).abs() < 1e-3, "got {dose}");
    }

    #[test]
    fn the_dose_rises_with_the_share_filled() {
        let doses: Vec<f32> = (0..=10).map(|n| dose(passed(), n as f32 / 10.0)).collect();
        assert!(doses.windows(2).all(|pair| pair[0] < pair[1]), "{doses:?}");
    }

    #[test]
    fn a_surface_facing_the_plate_is_dimmed_by_how_little_of_the_layer_it_fills() {
        // Lit on the top two of five planes: two fifths of the layer, film side.
        let grey = shade().grey(&[0, 0, 0, 255, 255], 2, 0);
        let expected = (255.0 * dose(passed(), 0.4)).round() as u8;
        assert_eq!(grey, expected);
        assert!(
            grey > 0 && grey < 102,
            "dimmer than two fifths linear, got {grey}"
        );
    }

    #[test]
    fn a_surface_facing_the_film_keeps_the_middle_plane() {
        assert_eq!(shade().grey(&[255, 255, 0, 0, 0], 2, 0), 0);
        assert_eq!(shade().grey(&[255, 255, 255, 0, 0], 2, 0), 255);
    }

    #[test]
    fn a_held_surface_keeps_the_middle_plane_and_a_half_held_one_meets_it_halfway() {
        let dimmed = shade().grey(&[0, 0, 0, 255, 255], 2, 0);
        assert_eq!(shade().grey(&[0, 0, 0, 255, 255], 2, 255), 0);
        assert_eq!(
            shade().grey(&[0, 0, 0, 255, 255], 2, 128),
            (f32::from(dimmed) * 127.0 / 255.0).round() as u8
        );
        assert_eq!(shade().grey(&[255, 200, 128, 60, 0], 2, 255), 128);
    }

    #[test]
    fn a_wall_keeps_the_coverage_of_its_edge() {
        assert_eq!(shade().grey(&[128; 5], 2, 0), 128, "a vertical wall's edge");
        assert_eq!(shade().grey(&[255; 5], 2, 0), 255, "the inside");
        assert_eq!(shade().grey(&[0; 5], 2, 0), 0, "the outside");
    }
}
