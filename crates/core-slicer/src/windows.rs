use std::num::NonZeroU8;

use core_geometry::{Mesh, Scalar};

use crate::engine::{layer_heights_under, on_the_plate};
use crate::{Layer, LayerPlan, SliceError, SliceSettings, Sliced, Source};

/// Layers cut in one go before their contours are handed on and dropped. Shorter holds less and
/// rebuilds the face index more often (ADR 0066).
pub const WINDOW_LAYERS: usize = 64;

/// A slicing run that knows its layer heights but has cut none of them, so a caller can
/// take the stack a window at a time and hold none of it.
#[derive(Debug, Clone, PartialEq)]
pub struct Windows {
    settings: SliceSettings,
    plan: LayerPlan,
    heights: Vec<Scalar>,
    window: usize,
}

impl Windows {
    pub fn new(mesh: &Mesh, settings: SliceSettings, window: usize) -> Result<Self, SliceError> {
        Self::under(mesh, settings, window, Scalar::INFINITY)
    }

    /// A run that plans nothing above `ceiling_mm`, for a mesh carrying bodies that only
    /// subtract; see [`crate::layer_heights_under`].
    pub fn under(
        mesh: &Mesh,
        settings: SliceSettings,
        window: usize,
        ceiling_mm: Scalar,
    ) -> Result<Self, SliceError> {
        // Asking for the heights first is what rejects a zero layer height and an empty
        // mesh, which a plan built from bounds alone could not.
        let heights = layer_heights_under(mesh, &settings, ceiling_mm)?;
        let (z_min, z_max) = on_the_plate(mesh, ceiling_mm)?;
        Ok(Self {
            settings,
            plan: LayerPlan::uniform(&settings, z_min, z_max),
            heights,
            window: window.max(1),
        })
    }

    /// A run over a plan whose layers need not be the same thickness.
    pub fn planned(plan: LayerPlan, samples: NonZeroU8, window: usize) -> Self {
        Self {
            settings: SliceSettings {
                layer_height: plan.nominal_thickness(),
                samples,
            },
            heights: plan.planes(),
            plan,
            window: window.max(1),
        }
    }

    pub fn settings(&self) -> SliceSettings {
        self.settings
    }

    /// Where every layer of this run starts and stops.
    pub fn plan(&self) -> &LayerPlan {
        &self.plan
    }

    pub fn layer_count(&self) -> usize {
        self.heights.len()
    }

    /// Height of one layer, millimetres above the plate.
    pub fn height_of(&self, layer: usize) -> Option<Scalar> {
        self.heights.get(layer).copied()
    }

    /// The window `layer` falls in, as the range of layer indices it covers.
    pub fn window_of(&self, layer: usize) -> std::ops::Range<usize> {
        let first = layer / self.window * self.window;
        first..(first + self.window).min(self.heights.len())
    }

    /// The highest plane sampled inside layer `layer`'s band: a section drawn there shows
    /// nothing the layer's mask lacks, and with one sample it is the mask's own plane.
    pub fn section_plane_of(&self, layer: usize) -> Option<Scalar> {
        self.planes_of(layer).into_iter().reduce(Scalar::max)
    }

    /// Every plane sampled inside layer `layer`'s band, the one nearest the middle first. `samples`
    /// planes split the band equally; the middle one leads as the rasteriser's cross-section.
    fn planes_of(&self, layer: usize) -> Vec<Scalar> {
        let samples = usize::from(self.settings.samples.get());
        let Some((bottom, top)) = self.plan.band_of(layer) else {
            return self.height_of(layer).into_iter().collect();
        };
        if samples == 1 {
            return self.height_of(layer).into_iter().collect();
        }

        let middle = Scalar::midpoint(bottom, top);
        let mut planes: Vec<Scalar> = (0..samples)
            .map(|part| {
                let fraction = (part as Scalar + 0.5) / samples as Scalar;
                (top - bottom).mul_add(fraction, bottom)
            })
            .collect();
        planes.sort_unstable_by(|a, b| {
            (a - middle)
                .abs()
                .total_cmp(&(b - middle).abs())
                .then(a.total_cmp(b))
        });
        planes
    }

    /// Cuts one range of layers, which need not be a whole window.
    pub fn cut(
        &self,
        source: &(impl Source + ?Sized),
        layers: std::ops::Range<usize>,
    ) -> Result<Sliced, SliceError> {
        if self.settings.samples == crate::ONE_SAMPLE {
            let heights = self.heights.get(layers).unwrap_or(&[]);
            return source.slice_at(heights);
        }

        let layers = layers.start..layers.end.min(self.heights.len());
        let planes: Vec<Scalar> = layers.clone().flat_map(|l| self.planes_of(l)).collect();
        let sliced = source.slice_at(&planes)?;
        Ok(self.fold(sliced, layers))
    }

    /// Collapses one group of sampled planes per layer into one layer, at the height the
    /// plate will actually stand at.
    fn fold(&self, sliced: Sliced, layers: std::ops::Range<usize>) -> Sliced {
        let samples = usize::from(self.settings.samples.get());
        let mut folded = Sliced {
            layers: Vec::with_capacity(layers.len()),
            open_contours: sliced.open_contours,
            degenerate_contours: sliced.degenerate_contours,
            unlinked_segments: sliced.unlinked_segments,
        };
        let mut planes = sliced.layers.into_iter();
        for layer in layers {
            let mut group: Vec<Layer> = planes.by_ref().take(samples).collect();
            if group.is_empty() {
                break;
            }
            let first = group.remove(0);
            group.sort_unstable_by(|a, b| a.z.total_cmp(&b.z));
            let mut supports = first.supports;
            supports.extend(group.iter_mut().flat_map(|plane| plane.supports.drain(..)));
            folded.layers.push(Layer {
                z: self.height_of(layer).unwrap_or(first.z),
                contours: first.contours,
                extra: group.into_iter().map(|plane| plane.contours).collect(),
                thickness_mm: self.plan.thickness_of(layer).unwrap_or(0.0),
                supports,
            });
        }
        folded
    }

    /// Cuts window by window in print order, handing each one over before the next.
    pub fn stream<E>(
        &self,
        source: &(impl Source + ?Sized),
        mut each: impl FnMut(&Sliced) -> Result<(), E>,
    ) -> Result<(), E>
    where
        E: From<SliceError>,
    {
        let mut first = 0;
        while first < self.heights.len() {
            let last = (first + self.window).min(self.heights.len());
            each(&self.cut(source, first..last)?)?;
            first = last;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(samples: u8) -> Windows {
        let plan = LayerPlan::of_count(0.05, 10);
        let samples = NonZeroU8::new(samples).expect("a run samples at least once");
        Windows::planned(plan, samples, WINDOW_LAYERS)
    }

    #[test]
    fn one_sample_is_sectioned_at_the_middle_of_its_layer() {
        let plane = run(1).section_plane_of(3).expect("layer 3 is planned");
        assert!(
            (plane - 0.175).abs() < 1e-6,
            "layer 3 spans 0.15..0.2, so its one plane is 0.175, got {plane}"
        );
    }

    #[test]
    fn a_layers_planes_come_lowest_first_with_the_middle_one_leading() {
        let ball = core_geometry::ball(core_geometry::Vec3::splat(5.0), 4.0, 32, 64);
        let settings = SliceSettings {
            layer_height: 0.5,
            samples: NonZeroU8::new(5).expect("five is not zero"),
        };
        let windows = Windows::new(&ball, settings, WINDOW_LAYERS).expect("a ball slices");
        // Layer 15 spans 8.5..9.0 mm, well up the ball, where each plane up is smaller.
        let sliced = windows.cut(&ball, 15..16).expect("a ball slices");
        let layer = &sliced.layers[0];
        let (planes, lead) = layer.planes_lowest_first();
        let areas: Vec<Scalar> = planes
            .iter()
            .map(|plane| plane.iter().map(crate::Contour::area).sum())
            .collect();
        assert!(
            areas.windows(2).all(|pair| pair[0] > pair[1]),
            "a ball narrows upwards, so the areas fall: {areas:?}"
        );
        assert_eq!(lead, 2, "the third of five planes is the middle one");
        assert!(
            (layer.thickness_mm - 0.5).abs() < 1e-6,
            "the layer is 0.5 mm, got {}",
            layer.thickness_mm
        );
    }

    #[test]
    fn each_layer_of_an_adaptive_plan_carries_its_own_thickness() {
        let cube = core_geometry::cuboid(core_geometry::Vec3::ZERO, core_geometry::Vec3::ONE);
        let plan = LayerPlan::from_bounds(vec![0.0, 0.1, 0.15, 0.175], 1.0);
        let five = NonZeroU8::new(5).expect("five is not zero");
        let sliced = Windows::planned(plan, five, WINDOW_LAYERS)
            .cut(&cube, 0..3)
            .expect("a cube slices");
        let thicknesses: Vec<Scalar> = sliced.layers.iter().map(|l| l.thickness_mm).collect();
        for (got, want) in thicknesses.iter().zip([0.1, 0.05, 0.025]) {
            assert!(
                (got - want).abs() < 1e-6,
                "want {want} mm, got {thicknesses:?}"
            );
        }
    }

    #[test]
    fn several_samples_are_sectioned_at_the_highest() {
        let plane = run(4).section_plane_of(3).expect("layer 3 is planned");
        assert!(
            (plane - 0.19375).abs() < 1e-6,
            "four parts of 0.15..0.2 are sampled at their middles, the highest 0.19375, \
             got {plane}"
        );
    }
}
