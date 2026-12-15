use std::num::NonZeroU8;

use glam::Vec2;

use crate::pixels::PixelSpace;
use crate::{LayerSteps, RasterError};

/// Physical size of one LCD pixel, millimetres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PixelPitch {
    pub x: f32,
    pub y: f32,
}

/// How a pixel's exposure is decided from how much of it the layer covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Shading {
    /// Grey in proportion to the exact area of the pixel the layer covers. See
    /// `docs/design/rasterisation.md`.
    #[default]
    Coverage,
    /// Fully lit or fully dark, decided at the pixel's centre. For panels that do not
    /// honour intermediate grey.
    Binary,
}

/// The greys an edge pixel is written in, black and full white left alone; see
/// `docs/decisions/0378-an-edge-grey-is-spread-over-the-machines-grey-range.md`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GreyRange {
    pub min: u8,
    pub max: u8,
}

impl GreyRange {
    /// Every grey as it is.
    pub const FULL: Self = Self { min: 0, max: 255 };

    /// The grey `value` is written as.
    pub fn spread(self, value: u8) -> u8 {
        if value == 0 || value == u8::MAX {
            return value;
        }
        let lifted = f32::from(value.max(self.min));
        let span = f32::from(self.max) - f32::from(self.min);
        (f32::from(self.min) + lifted * span / 255.0).round() as u8
    }
}

impl Default for GreyRange {
    fn default() -> Self {
        Self::FULL
    }
}

/// How the greys of an edge are written: the span they are spread over, the rungs they are
/// rounded to, and the step between layers they dim; see `docs/design/rasterisation.md`.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Grey {
    pub range: GreyRange,
    /// How many greys to round to, white included, or `None` to keep all 255.
    pub levels: Option<NonZeroU8>,
    /// How a surface facing the plate is dimmed between layers, or `None` to leave it stepped.
    pub layer_steps: Option<LayerSteps>,
}

impl Grey {
    /// The 8-bit grey a coverage of `0.0..=1.0` is written as, before the range. Eight levels are
    /// `31, 63, ..., 255`; a count that does not divide 256 lands a little low.
    fn ladder(self, coverage: f32) -> u8 {
        let Some(levels) = self.levels else {
            return (coverage * 255.0).round() as u8;
        };
        let levels = u32::from(levels.get());
        let step = 256 / levels;
        let rung = ((coverage * levels as f32).ceil() as u32).clamp(1, levels);
        (rung * step - 1).min(255) as u8
    }

    /// The grey to write for a coverage.
    pub fn shade(self, coverage: f32) -> u8 {
        self.range.spread(self.ladder(coverage))
    }
}

/// Everything the rasterizer needs about the machine it is drawing for.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RasterSettings {
    pub width_px: u32,
    pub height_px: u32,
    pub pitch: PixelPitch,
    /// Whether the panel is mirrored relative to model space, from the printer profile.
    pub mirror_x: bool,
    pub mirror_y: bool,
    pub shading: Shading,
    /// What the panel does with a grey that is not black or white.
    pub grey: Grey,
    /// Radius of the box filter an edge is faded over, pixels; `0` leaves it sharp.
    pub blur_px: u8,
}

/// The anti-alias level a file states while the masks carry no grey, inert while its flag
/// is off; see `docs/decisions/0365`.
pub const INERT_ANTI_ALIAS_LEVEL: u16 = 4;

/// The edge blur a file states while there is none, by the same rule.
pub const INERT_BLUR_PX: u8 = 2;

impl RasterSettings {
    /// The anti-alias level a sliced file states: how many greys an edge is drawn in, at
    /// most `cap`, the container's own limit, and the inert default for masks without grey.
    pub fn anti_alias_level(&self, cap: u16) -> u16 {
        match (self.writes_grey(), self.grey.levels) {
            (false, _) => INERT_ANTI_ALIAS_LEVEL.min(cap),
            (true, Some(levels)) => u16::from(levels.get()).min(cap),
            (true, None) => cap,
        }
    }

    /// The edge blur a sliced file states, the inert default where there is none.
    pub fn stated_blur_px(&self) -> u8 {
        if self.blur_px == 0 {
            INERT_BLUR_PX
        } else {
            self.blur_px
        }
    }

    /// Whether a layer's steps are dimmed, which takes `STEP_SAMPLES` planes a layer.
    pub fn smooths_layer_steps(&self) -> bool {
        self.grey.layer_steps.is_some()
    }

    /// Whether the masks carry grey: an anti-aliased edge, or a dimmed step on a sharp one.
    pub fn writes_grey(&self) -> bool {
        self.shading == Shading::Coverage || self.smooths_layer_steps()
    }

    /// The same panel read in squares of `bin` by `bin` pixels: a coarser, quicker measure of
    /// what a stack cures, its positions in the same millimetres; see `docs/decisions/0419`.
    #[must_use]
    pub fn binned(self, bin: NonZeroU8) -> Self {
        let bin = bin.get();
        let scale = f32::from(bin);
        Self {
            width_px: self.width_px.div_ceil(u32::from(bin)),
            height_px: self.height_px.div_ceil(u32::from(bin)),
            pitch: PixelPitch {
                x: self.pitch.x * scale,
                y: self.pitch.y * scale,
            },
            blur_px: self.blur_px / bin,
            ..self
        }
    }

    /// Where on the plate a point of a mask drawn for this panel stands, `panel_mm`
    /// millimetres from its first pixel: the panel's mirroring undone.
    pub fn plate_mm(&self, panel_mm: [f32; 2]) -> Vec2 {
        PixelSpace::new(self).plate_mm(Vec2::from_array(panel_mm))
    }

    /// Rejects a request that cannot produce a usable mask.
    pub fn validate(&self) -> Result<(), RasterError> {
        if self.width_px == 0 || self.height_px == 0 {
            return Err(RasterError::ZeroResolution {
                width: self.width_px,
                height: self.height_px,
            });
        }
        // Pixels are addressed by a `u32` index all the way to the file format, so a
        // panel whose pixel count does not fit in one cannot be described at all.
        if u64::from(self.width_px) * u64::from(self.height_px) > u64::from(u32::MAX) {
            return Err(RasterError::PanelTooLarge {
                width: self.width_px,
                height: self.height_px,
            });
        }
        if self.pitch.x <= 0.0 || self.pitch.y <= 0.0 {
            return Err(RasterError::NonPositivePixelPitch(
                self.pitch.x.min(self.pitch.y),
            ));
        }
        let GreyRange { min, max } = self.grey.range;
        if min > max {
            return Err(RasterError::InvertedGreyRange { min, max });
        }
        if let Some(steps) = self.grey.layer_steps
            && steps.penetration_depth_mm.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
        {
            return Err(RasterError::NonPositivePenetrationDepth(
                steps.penetration_depth_mm,
            ));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;
