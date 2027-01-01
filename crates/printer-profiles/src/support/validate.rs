use super::{ContactShape, Grid, SupportProfile};
use crate::ProfileError;
use crate::ranges::{self, Held, count, support};

pub(super) fn order(
    smaller: &'static str,
    smaller_value: f32,
    larger: &'static str,
    larger_value: f32,
) -> Result<(), ProfileError> {
    if smaller_value > larger_value {
        return Err(ProfileError::OutOfOrder {
            smaller,
            smaller_value,
            larger,
            larger_value,
        });
    }
    Ok(())
}

impl SupportProfile {
    pub(super) fn validate(&self) -> Result<(), ProfileError> {
        ranges::hold(self.placing().into_iter().chain(self.column()))?;
        ranges::hold(self.ties().into_iter().chain(self.counts()))?;
        crate::auto::ascending("islands.area_mm2", &self.islands.area_mm2)?;
        self.validate_widths()
    }

    /// What says where supports go, and how far off the plate and the model.
    fn placing(&self) -> Vec<Held> {
        let [small, large] = self.islands.area_mm2;
        let [least, wider, full] = self.islands.share;
        vec![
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
                0.0..=self.edge_offset_limit_mm(),
            ),
            ("islands.share", least, support::ISLAND_SHARE),
            ("islands.share", wider, support::ISLAND_SHARE),
            ("islands.share", full, support::ISLAND_SHARE),
            ("islands.area_mm2", small, support::ISLAND_MM2),
            ("islands.area_mm2", large, support::ISLAND_MM2),
            ("z_lift_mm", self.z_lift_mm, support::LIFT),
            ("clearance_mm", self.clearance_mm, support::CLEARANCE),
            ("grid.spacing_mm", self.grid.spacing_mm, Grid::SPACING_MM),
        ]
    }

    /// The widths and lengths of one support, from its tip to its foot.
    fn column(&self) -> Vec<Held> {
        let (tip, foot, small) = (&self.tip, &self.bottom, &self.small_pillar);
        vec![
            (
                "tip.contact_diameter_mm",
                tip.contact_diameter_mm,
                support::CONTACT_DIAMETER,
            ),
            (
                "tip.neck_diameter_mm",
                tip.neck_diameter_mm.unwrap_or(tip.contact_diameter_mm),
                support::CONTACT_DIAMETER,
            ),
            ("tip.contact_depth_mm", tip.contact_depth_mm, support::BITE),
            ("top.length_mm", self.top.length_mm, support::TOP_LENGTH),
            (
                "middle.diameter_mm",
                self.middle.diameter_mm,
                support::PILLAR_DIAMETER,
            ),
            (
                "bottom.platform_diameter_mm",
                foot.platform_diameter_mm,
                support::FOOT_DIAMETER,
            ),
            (
                "bottom.platform_thickness_mm",
                foot.platform_thickness_mm,
                support::FOOT_THICKNESS,
            ),
            (
                "bottom.lower_diameter_mm",
                foot.lower_diameter_mm,
                support::FLARE_DIAMETER,
            ),
            (
                "small_pillar.diameter_mm",
                small.diameter_mm,
                support::SMALL_PILLAR_DIAMETER,
            ),
            (
                "small_pillar.upper_depth_mm",
                small.upper_depth_mm,
                support::BITE,
            ),
            (
                "small_pillar.lower_depth_mm",
                small.lower_depth_mm,
                support::BITE,
            ),
            (
                "small_pillar.max_length_mm",
                small.max_length_mm,
                support::SMALL_PILLAR_LENGTH,
            ),
        ]
    }

    /// What ties supports to each other: trunks, raft and braces.
    fn ties(&self) -> Vec<Held> {
        let (branching, raft, bracing) = (&self.branching, &self.raft, &self.bracing);
        let buttress = &bracing.buttress;
        vec![
            (
                "branching.max_angle_deg",
                branching.max_angle_deg,
                support::BRANCH_DEG,
            ),
            (
                "branching.trunk_exponent",
                branching.trunk_exponent,
                support::TRUNK_EXPONENT,
            ),
            (
                "branching.max_merge_distance_mm",
                branching.max_merge_distance_mm,
                support::MERGE_DISTANCE,
            ),
            (
                "branching.max_trunk_diameter_mm",
                branching.max_trunk_diameter_mm,
                support::TRUNK_DIAMETER,
            ),
            (
                "branching.max_strut_length_mm",
                branching.max_strut_length_mm,
                support::STRUT_LENGTH,
            ),
            ("raft.margin_mm", raft.margin_mm, support::RAFT_MARGIN),
            (
                "raft.thickness_mm",
                raft.thickness_mm,
                support::RAFT_THICKNESS,
            ),
            ("raft.slope_deg", raft.slope_deg, support::RAFT_SLOPE_DEG),
            (
                "bracing.diameter_mm",
                bracing.diameter_mm,
                support::BRACE_DIAMETER,
            ),
            (
                "bracing.max_spacing_mm",
                bracing.max_spacing_mm,
                support::BRACE_SPACING,
            ),
            (
                "bracing.start_height_mm",
                bracing.start_height_mm,
                support::BRACE_START,
            ),
            ("bracing.rise_mm", bracing.rise_mm, support::BRACE_RISE),
            (
                "bracing.buttress.pair_above_mm",
                buttress.pair_above_mm,
                support::BUTTRESS_ABOVE,
            ),
            (
                "bracing.buttress.one_above_mm",
                buttress.one_above_mm,
                support::BUTTRESS_ABOVE,
            ),
        ]
    }

    fn counts(&self) -> [Held; 4] {
        [
            count("facets", self.facets, &support::FACETS),
            count(
                "branching.max_tips_per_trunk",
                self.branching.max_tips_per_trunk,
                &support::TIPS_PER_TRUNK,
            ),
            count(
                "bracing.bottom.levels",
                self.bracing.bottom.levels,
                &support::BRACE_LEVELS,
            ),
            count(
                "bracing.top.levels",
                self.bracing.top.levels,
                &support::BRACE_LEVELS,
            ),
        ]
    }

    /// Every ring of a column is at least as wide as the one above it. A column that
    /// narrows downwards turns itself inside out where the two rings cross.
    pub(super) fn validate_widths(&self) -> Result<(), ProfileError> {
        // A cone cannot leave a ball wider than the ball is.
        if let (ContactShape::Sphere, Some(neck_mm)) = (self.tip.shape, self.tip.neck_diameter_mm) {
            order(
                "tip.neck_diameter_mm",
                neck_mm,
                "tip.contact_diameter_mm",
                self.tip.contact_diameter_mm,
            )?;
        }
        // The contact is not in this chain: a head wider than the pillar under it is a
        // cone that narrows, not an inversion.
        let rings = [
            ("middle.diameter_mm", self.middle.diameter_mm),
            (
                "branching.max_trunk_diameter_mm",
                self.branching.max_trunk_diameter_mm,
            ),
        ];
        for pair in rings.windows(2) {
            order(pair[0].0, pair[0].1, pair[1].0, pair[1].1)?;
        }
        // A thinned pillar that is thicker than the one it replaces is not a thinning.
        order(
            "small_pillar.diameter_mm",
            self.small_pillar.diameter_mm,
            "middle.diameter_mm",
            self.middle.diameter_mm,
        )?;
        order(
            "branching.max_trunk_diameter_mm",
            self.branching.max_trunk_diameter_mm,
            "bottom.platform_diameter_mm",
            self.bottom.platform_diameter_mm,
        )?;
        // The flare stands inside the pad, so it is no wider than it.
        order(
            "bottom.lower_diameter_mm",
            self.bottom.lower_diameter_mm,
            "bottom.platform_diameter_mm",
            self.bottom.platform_diameter_mm,
        )
    }
}
