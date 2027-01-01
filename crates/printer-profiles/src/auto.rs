use std::ops::RangeInclusive;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::ranges::{self, Held, support};
use crate::support::edge_offset_limit;
use crate::{Catalogue, IslandSpacing, ProfileError, SupportProfile, strict};

/// What a file of an older release may state, which nothing reads now (ADR 0423).
const RETIRED: [&str; 1] = ["overhang_volume_mm3"];

/// How many shapes an automatic profile sizes supports into.
pub const AUTO_SIZES: usize = 3;

/// Automatic placement that sizes each support by what it holds: where supports go, and
/// which of a few support profiles each one is built to. See `docs/decisions/0325`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AutoProfile {
    pub name: String,
    /// The support profiles a support is built to, by catalogue id, lightest first.
    pub shapes: [String; AUTO_SIZES],
    /// Where supports go, read as the fields of the same name on a [`SupportProfile`].
    pub density: f32,
    pub max_overhang_deg: f32,
    pub contact_spacing_mm: f32,
    pub steep_contact_spacing_mm: f32,
    #[serde(default)]
    pub edge_offset_mm: f32,
    /// The least island, mm² on the layer it begins on, spaced at the second share of
    /// [`IslandSpacing`] and at the third.
    pub island_area_mm2: [f32; AUTO_SIZES - 1],
    /// The least share of the model above it one island or overhang contact holds, mm³, held
    /// by the second shape and by the third. See `docs/decisions/0423`.
    #[serde(default = "default_share_mm3")]
    pub share_mm3: [f32; AUTO_SIZES - 1],
    /// The least resin a step puts out in its one layer, mm³, to be held as a step at
    /// all, then by the second shape and by the third. See `docs/decisions/0326`.
    pub step_volume_mm3: [f32; AUTO_SIZES],
    /// How far above a step of each size the faces near it are held as part of it, mm.
    pub step_height_mm: [f32; AUTO_SIZES],
    /// How far from vertical a face near a step may lean before it is held, degrees: less
    /// than the overhang angle, since the step is what it would sag from.
    pub step_lean_deg: f32,
    /// The support profile, by catalogue id, a support that steadies a part is built to:
    /// the lightest of all. See `docs/decisions/0326`.
    pub steady_shape: String,
    /// How far from vertical a face may lean before a part is steadied on it, degrees:
    /// less than a step's angle, since nothing here would sag without it.
    pub steady_lean_deg: f32,
    /// How far apart the supports that steady a part go, mm.
    pub steady_spacing_mm: f32,
    /// The least slope worth steadying a part on, mm² of it.
    pub steady_area_mm2: f32,
}

impl AutoProfile {
    /// The automatic profile this build ships under `id`, whatever the user's copy says.
    pub fn shipped(id: &str) -> Result<Self, ProfileError> {
        crate::catalogue::shipped_auto(id)
    }

    /// Which shape holds a contact holding `share_mm3` of the model above it, as an index into
    /// `shapes`.
    pub fn share_size(&self, share_mm3: f32) -> usize {
        size_of(&self.share_mm3, share_mm3)
    }

    /// Which shape holds a step that puts out `new_mm3` in its layer, or `None` for one too
    /// small to be held as a step.
    pub fn step_size(&self, new_mm3: f32) -> Option<usize> {
        let reached = size_of(&self.step_volume_mm3, new_mm3);
        reached.checked_sub(1)
    }

    /// Every support profile this one builds to, by catalogue id: its sizes lightest
    /// first, then the one that steadies a part.
    pub fn every_shape(&self) -> impl Iterator<Item = &String> {
        self.shapes
            .iter()
            .chain(std::iter::once(&self.steady_shape))
    }

    /// The support profiles of [`Self::every_shape`] as `catalogue` has them, in that order.
    pub fn shapes_in(
        &self,
        catalogue: &Catalogue,
    ) -> Result<[SupportProfile; AUTO_SIZES + 1], ProfileError> {
        let [light, medium, heavy] = self.shapes.each_ref();
        let [light, medium, heavy, steady] = [light, medium, heavy, &self.steady_shape]
            .map(|id| catalogue.support(id).map(|entry| entry.profile.clone()));
        Ok([light?, medium?, heavy?, steady?])
    }

    /// `shape` placing by this profile's numbers: what a run of it is handed.
    pub fn placing_with(&self, shape: &SupportProfile) -> SupportProfile {
        SupportProfile {
            density: self.density,
            max_overhang_deg: self.max_overhang_deg,
            contact_spacing_mm: self.contact_spacing_mm,
            steep_contact_spacing_mm: self.steep_contact_spacing_mm,
            edge_offset_mm: self.edge_offset_mm,
            islands: IslandSpacing {
                area_mm2: self.island_area_mm2,
                ..shape.islands
            },
            ..shape.clone()
        }
    }

    /// Takes where supports go from `placing`, as [`AutoProfile::placing_with`] put it.
    pub fn take_placing(&mut self, placing: &SupportProfile) {
        self.density = placing.density;
        self.max_overhang_deg = placing.max_overhang_deg;
        self.contact_spacing_mm = placing.contact_spacing_mm;
        self.steep_contact_spacing_mm = placing.steep_contact_spacing_mm;
        self.edge_offset_mm = placing.edge_offset_mm;
    }

    /// The profile as the TOML it is kept in; `path` is where it is going, for the error.
    pub fn to_toml_string(&self, path: &Path) -> Result<String, ProfileError> {
        toml::to_string_pretty(self).map_err(|source| ProfileError::Serialise {
            path: path.to_owned(),
            source,
        })
    }

    pub fn from_toml_str(source: &str, path: &Path) -> Result<Self, ProfileError> {
        let profile: Self = strict::read(source, path, &RETIRED)?;
        profile.validate()?;
        Ok(profile)
    }

    fn validate(&self) -> Result<(), ProfileError> {
        ranges::hold([
            ("density", self.density, support::DENSITY),
            (
                "max_overhang_deg",
                self.max_overhang_deg,
                support::OVERHANG_DEG,
            ),
            (
                "contact_spacing_mm",
                self.contact_spacing_mm,
                support::CONTACT_SPACING,
            ),
            (
                "steep_contact_spacing_mm",
                self.steep_contact_spacing_mm,
                support::CONTACT_SPACING,
            ),
            (
                "edge_offset_mm",
                self.edge_offset_mm,
                0.0..=edge_offset_limit(self.contact_spacing_mm, self.density),
            ),
            ("step_lean_deg", self.step_lean_deg, support::OVERHANG_DEG),
            (
                "steady_lean_deg",
                self.steady_lean_deg,
                support::OVERHANG_DEG,
            ),
            (
                "steady_spacing_mm",
                self.steady_spacing_mm,
                support::STEADY_SPACING,
            ),
        ])?;
        ascending("island_area_mm2", &self.island_area_mm2)?;
        ascending("share_mm3", &self.share_mm3)?;
        ascending("steady_area_mm2", &[self.steady_area_mm2])?;
        ascending("step_volume_mm3", &self.step_volume_mm3)?;
        ascending("step_height_mm", &self.step_height_mm)?;
        ranges::hold(self.thresholds())
    }

    /// Where a heavier shape starts, by each measure.
    fn thresholds(&self) -> impl Iterator<Item = Held> {
        fn of(
            field: &'static str,
            least: &[f32],
            range: RangeInclusive<f32>,
        ) -> impl Iterator<Item = Held> {
            (least.iter()).map(move |value| (field, *value, range.clone()))
        }
        of(
            "island_area_mm2",
            &self.island_area_mm2,
            support::ISLAND_MM2,
        )
        .chain(of("share_mm3", &self.share_mm3, support::SHARE_MM3))
        .chain(of(
            "steady_area_mm2",
            std::slice::from_ref(&self.steady_area_mm2),
            support::ISLAND_MM2,
        ))
        .chain(of(
            "step_volume_mm3",
            &self.step_volume_mm3,
            support::STEP_MM3,
        ))
        .chain(of(
            "step_height_mm",
            &self.step_height_mm,
            support::STEP_HEIGHT,
        ))
    }
}

/// What a profile saved before contacts were sized by their share reads with.
fn default_share_mm3() -> [f32; AUTO_SIZES - 1] {
    [SHARE_MM3[0], SHARE_MM3[1]]
}

/// Auto's shares as shipped, until a print sets them (ADR 0423).
const SHARE_MM3: [f32; AUTO_SIZES - 1] = [100.0, 500.0];

/// How many of `least` a measure of `value` reaches, which is the shape it is held by.
fn size_of(least: &[f32], value: f32) -> usize {
    least.iter().take_while(|least| value >= **least).count()
}

/// Thresholds that are not negative and do not fall.
pub(crate) fn ascending(field: &'static str, least: &[f32]) -> Result<(), ProfileError> {
    if let Some(value) = (least.iter().copied()).find(|value| !(*value >= 0.0 && value.is_finite()))
    {
        return Err(ProfileError::Negative { field, value });
    }
    match least.windows(2).find(|pair| pair[0] > pair[1]) {
        Some(pair) => Err(ProfileError::OutOfOrder {
            smaller: field,
            smaller_value: pair[0],
            larger: field,
            larger_value: pair[1],
        }),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
