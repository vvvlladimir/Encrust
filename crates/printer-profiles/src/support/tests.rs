use super::bracing::{BracePattern, BracingPreset};
use super::branching::Branching;
use super::*;
use crate::ProfileError;
use std::path::Path;

fn path() -> &'static Path {
    Path::new("inline.toml")
}

fn toml_of(profile: &SupportProfile) -> String {
    toml::to_string(profile).expect("serialises")
}

#[test]
fn every_shipped_preset_reads_as_valid() {
    let catalogue = crate::Catalogue::bundled().expect("the shipped profiles read");
    for entry in catalogue.supports() {
        let preset = SupportProfile::shipped(&entry.id).expect("a shipped preset reads");
        preset.validate().expect("a shipped preset is valid");
    }
    assert!(
        SupportProfile::shipped(STOCK_SUPPORT).is_ok(),
        "a new object starts with a preset this build ships"
    );
}

#[test]
fn a_profile_that_names_nothing_reads_at_every_fields_default() {
    let parsed = SupportProfile::from_toml_str("", path()).expect("every field has a default");
    assert_eq!(parsed, SupportProfile::unstated());
}

#[test]
fn default_survives_a_toml_round_trip() {
    let original = SupportProfile::default();
    let parsed: SupportProfile = toml::from_str(&toml_of(&original)).expect("parses back");
    assert_eq!(original, parsed);
}

#[test]
fn a_profile_without_facets_takes_the_default() {
    let profile = SupportProfile::from_toml_str(
        r#"
name = "No facets"

[tip]
contact_diameter_mm = 0.4
contact_depth_mm = 0.2

[top]
length_mm = 2.0

[middle]
diameter_mm = 2.0

[bottom]
platform_diameter_mm = 8.0
platform_thickness_mm = 1.0
"#,
        path(),
    )
    .expect("valid profile");
    assert_eq!(profile.facets, 12, "as every shipped preset has");
    assert!((profile.density - 1.0).abs() < f32::EPSILON);
}

#[test]
fn a_profile_without_branching_still_branches_by_default() {
    let profile = SupportProfile::from_toml_str(
        r#"
name = "No branching"

[tip]
contact_diameter_mm = 0.4
contact_depth_mm = 0.2

[top]
length_mm = 2.0

[middle]
diameter_mm = 2.0

[bottom]
platform_diameter_mm = 8.0
platform_thickness_mm = 1.0
"#,
        path(),
    )
    .expect("valid profile");
    assert_eq!(profile.branching, Branching::default());
    assert!(profile.branching.enabled);
}

#[test]
fn bracing_written_before_its_zones_is_crossed_all_the_way_up() {
    let profile = SupportProfile::from_toml_str(
        r#"
name = "Braced"

[tip]
contact_diameter_mm = 0.4
contact_depth_mm = 0.0

[top]
length_mm = 2.0

[middle]
diameter_mm = 1.0

[bottom]
platform_diameter_mm = 6.0
platform_thickness_mm = 0.25

[bracing]
enabled = true
diameter_mm = 0.6
max_spacing_mm = 8.0
start_height_mm = 5.0
rise_mm = 8.5
"#,
        path(),
    )
    .expect("valid profile");
    let bracing = profile.bracing;
    assert_eq!((bracing.bottom.levels, bracing.top.levels), (0, 0));
    assert_eq!(bracing.middle, BracePattern::Cross);
}

#[test]
fn a_preset_is_known_by_its_numbers_on_or_off() {
    for preset in BracingPreset::ALL {
        let mut bracing = preset.bracing();
        assert_eq!(BracingPreset::of(&bracing), Some(preset));
        bracing.enabled = false;
        assert_eq!(BracingPreset::of(&bracing), Some(preset));
        bracing.rise_mm += 0.5;
        assert_eq!(BracingPreset::of(&bracing), None);
    }
}

#[test]
fn a_zero_small_pillar_length_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.small_pillar.max_length_mm = 0.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "small_pillar.max_length_mm",
            ..
        }
    ));
}

#[test]
fn a_small_pillar_without_a_length_takes_the_default() {
    let mut text = toml_of(&SupportProfile::shipped("medium").expect("the medium preset ships"));
    text = text.replace("max_length_mm = 5.0\n", "");
    assert!(!text.contains("max_length_mm"), "the field is left out");
    let parsed = SupportProfile::from_toml_str(&text, path()).expect("still a profile");
    assert!((parsed.small_pillar.max_length_mm - 10.0).abs() < f32::EPSILON);
}

#[test]
fn islands_spaced_out_of_order_or_at_nothing_are_rejected() {
    let mut falling = SupportProfile::shipped("medium").expect("the medium preset ships");
    falling.islands.area_mm2 = [3.2, 2.4];
    let err = SupportProfile::from_toml_str(&toml_of(&falling), path()).unwrap_err();
    assert!(matches!(err, ProfileError::OutOfOrder { .. }));
    let mut nothing = SupportProfile::shipped("medium").expect("the medium preset ships");
    nothing.islands.share[0] = 0.0;
    let err = SupportProfile::from_toml_str(&toml_of(&nothing), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "islands.share",
            ..
        }
    ));
}

#[test]
fn a_zero_contact_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.tip.contact_diameter_mm = 0.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "tip.contact_diameter_mm",
            ..
        }
    ));
}

#[test]
fn a_contact_may_meet_the_surface_but_not_stand_off_it() {
    let mut flush = SupportProfile::shipped("medium").expect("the medium preset ships");
    flush.tip.contact_depth_mm = 0.0;
    SupportProfile::from_toml_str(&toml_of(&flush), path()).expect("a flush contact loads");

    flush.tip.contact_depth_mm = -0.1;
    let err = SupportProfile::from_toml_str(&toml_of(&flush), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "tip.contact_depth_mm",
            ..
        }
    ));
}

#[test]
fn a_profile_without_a_steep_spacing_takes_the_default() {
    let text = toml_of(&SupportProfile::shipped("medium").expect("the medium preset ships"))
        .lines()
        .filter(|line| !line.starts_with("steep_contact_spacing_mm"))
        .collect::<Vec<_>>()
        .join("\n");
    let parsed = SupportProfile::from_toml_str(&text, path()).expect("still a profile");
    assert!((parsed.steep_contact_spacing_mm - 3.3).abs() < f32::EPSILON);
}

#[test]
fn a_steep_spacing_of_zero_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.steep_contact_spacing_mm = 0.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "steep_contact_spacing_mm",
            ..
        }
    ));
}

#[test]
fn a_density_of_zero_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.density = 0.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "density",
            ..
        }
    ));
}

#[test]
fn an_overhang_angle_past_a_right_angle_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.max_overhang_deg = 95.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "max_overhang_deg",
            ..
        }
    ));
}

#[test]
fn a_two_sided_pillar_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.facets = 2;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfRange {
            field: "facets",
            ..
        }
    ));
}

#[test]
fn a_contact_wider_than_the_pillar_under_it_is_a_nail_head_not_an_error() {
    let mut nailed = SupportProfile::shipped("medium").expect("the medium preset ships");
    nailed.tip.contact_diameter_mm = nailed.middle.diameter_mm + 0.5;
    SupportProfile::from_toml_str(&toml_of(&nailed), path())
        .expect("a head wider than its pillar is a cone that narrows");
}

#[test]
fn a_profile_written_with_the_widths_a_segment_no_longer_has_still_loads() {
    let old = toml_of(&SupportProfile::shipped("medium").expect("the medium preset ships"))
        .replace(
            "[top]",
            "[top]\nupper_diameter_mm = 0.55\nlower_diameter_mm = 1.2",
        )
        .replace("[bottom]", "[bottom]\nupper_diameter_mm = 1.2");
    let profile = SupportProfile::from_toml_str(&old, path())
        .expect("a profile saved before ADR 0238 names widths that are now derived");
    assert_eq!(
        profile,
        SupportProfile::shipped("medium").expect("the medium preset ships")
    );
}

#[test]
fn a_raft_lifts_the_part_by_its_own_thickness_on_top_of_the_lift() {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    assert!((profile.lift_mm() - profile.z_lift_mm).abs() < f32::EPSILON);
    profile.raft.enabled = true;
    assert!(
        (profile.lift_mm() - profile.z_lift_mm - profile.raft.thickness_mm).abs() < 1e-6,
        "a slab under the feet must not be printed into the part"
    );
}

#[test]
fn a_flare_wider_than_the_pad_it_meets_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.bottom.lower_diameter_mm = broken.bottom.platform_diameter_mm + 1.0;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfOrder {
            smaller: "bottom.lower_diameter_mm",
            ..
        }
    ));
}

#[test]
fn a_foot_narrower_than_the_thickest_trunk_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.bottom.platform_diameter_mm = broken.branching.max_trunk_diameter_mm - 0.5;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfOrder {
            larger: "bottom.platform_diameter_mm",
            ..
        }
    ));
}

#[test]
fn a_trunk_thinner_than_the_pillar_it_carries_is_rejected() {
    let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
    broken.branching.max_trunk_diameter_mm = broken.middle.diameter_mm - 0.1;
    let err = SupportProfile::from_toml_str(&toml_of(&broken), path()).unwrap_err();
    assert!(matches!(
        err,
        ProfileError::OutOfOrder {
            smaller: "middle.diameter_mm",
            ..
        }
    ));
}

#[test]
fn malformed_toml_reports_its_path() {
    let err = SupportProfile::from_toml_str("name = ", path()).unwrap_err();
    assert!(matches!(err, ProfileError::Parse { .. }));
}

#[test]
fn the_radii_are_half_the_diameters() {
    let profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    assert!((profile.contact_radius_mm() - 0.3).abs() < f32::EPSILON);
    assert!((profile.pillar_radius_mm() - 0.65).abs() < f32::EPSILON);
    assert!((profile.base_radius_mm() - 4.5).abs() < f32::EPSILON);
}

#[test]
fn a_trunk_is_thicker_than_either_branch_but_thinner_than_their_sum() {
    let branching = Branching::default();
    let merged = branching.merged_radius_mm(0.6, 0.6);
    assert!(
        merged > 0.6 && merged < 1.2,
        "a trunk carrying two 0.6 mm branches is between one of them and both, got \
             {merged}"
    );
}

#[test]
fn a_trunk_never_grows_past_its_cap() {
    let branching = Branching::default();
    let mut radius = 0.6;
    for _ in 0..20 {
        radius = branching.merged_radius_mm(radius, 0.6);
    }
    assert!(
        (radius - branching.max_trunk_diameter_mm / 2.0).abs() < 1e-5,
        "twenty merges must stop at the cap, got {radius}"
    );
}

#[test]
fn a_trunk_base_widens_with_height_up_to_the_cap() {
    let profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    let short = profile.trunk_base_radius_mm(5.0, 1);
    let tall = profile.trunk_base_radius_mm(24.0, 1);
    let towering = profile.trunk_base_radius_mm(200.0, 1);
    assert!(
        (short - profile.pillar_radius_mm()).abs() < 1e-6,
        "5 mm over a slenderness of 15 is under the 1.2 mm pillar, got {short}"
    );
    assert!(
        (tall - 0.8).abs() < 1e-5,
        "24 mm over a slenderness of 15 is 1.6 mm across, got {tall}"
    );
    assert!(
        (towering - profile.branching.max_trunk_diameter_mm / 2.0).abs() < 1e-6,
        "a 200 mm trunk stops at the cap, got {towering}"
    );
}

#[test]
fn a_trunk_base_widens_with_the_tips_it_carries() {
    let profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    let one = profile.trunk_base_radius_mm(1.0, 1);
    let four = profile.trunk_base_radius_mm(1.0, 4);
    assert!(
        four > one,
        "four tips need a wider base than one even on a short trunk: {four} vs {one}"
    );
}

#[test]
fn a_forty_five_degree_branch_covers_as_much_ground_as_it_drops() {
    let branching = Branching {
        max_angle_deg: 45.0,
        ..Branching::default()
    };
    assert!((branching.reach_per_drop() - 1.0).abs() < 1e-5);
}

#[test]
fn an_id_nothing_ships_under_is_unknown() {
    assert!(matches!(
        SupportProfile::shipped("no-such-preset"),
        Err(ProfileError::Unknown { .. })
    ));
}

#[test]
fn a_plane_tip_crosses_the_surface_wider_than_its_contact() {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    profile.tip.shape = ContactShape::Plane;
    profile.tip.contact_diameter_mm = 0.4;
    profile.tip.contact_depth_mm = 0.5;
    profile.top.length_mm = 2.0;
    profile.middle.diameter_mm = 1.2;
    let radius = profile.surface_radius_mm();
    // The cone runs 0.2 to 0.6 mm over 2 mm and is sunk a quarter of that.
    assert!(
        (radius - 0.3).abs() < 1e-6,
        "a quarter of the way up the cone is 0.3 mm, got {radius}"
    );
}

#[test]
fn a_density_too_low_to_mean_anything_spaces_as_the_lowest_that_does() {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    profile.density = MIN_DENSITY;
    let lowest = profile.spacing_mm();
    profile.density = 0.01;
    assert_eq!(
        profile.spacing_mm(),
        lowest,
        "placement spaces a density of 0.01 as {MIN_DENSITY}"
    );
}

#[test]
fn a_number_past_what_the_window_offers_is_refused_by_its_key() {
    let refused = |field: &'static str, edit: fn(&mut SupportProfile)| {
        let mut broken = SupportProfile::shipped("medium").expect("the medium preset ships");
        edit(&mut broken);
        let error = SupportProfile::from_toml_str(&toml_of(&broken), path())
            .expect_err("no pillar, contact or lattice comes out of it");
        assert!(
            matches!(error, ProfileError::OutOfRange { field: named, .. } if named == field),
            "{field}: {error}"
        );
    };
    refused("density", |profile| profile.density = 1000.0);
    refused("facets", |profile| profile.facets = 100_000);
    refused("contact_spacing_mm", |profile| {
        profile.contact_spacing_mm = 99_999.0;
    });
    refused("tip.contact_diameter_mm", |profile| {
        profile.tip.contact_diameter_mm = 100.0;
    });
    refused("tip.neck_diameter_mm", |profile| {
        profile.tip.neck_diameter_mm = Some(0.0);
    });
    refused("islands.share", |profile| {
        profile.islands.share[2] = f32::INFINITY;
    });
    refused("bracing.rise_mm", |profile| profile.bracing.rise_mm = 0.0);
}

#[test]
fn a_key_no_support_has_is_refused_by_its_dotted_name() {
    let good = toml_of(&SupportProfile::shipped("medium").expect("the medium preset ships"));
    for (table, key) in [("[tip]", "tip.contct_mm"), ("[raft]", "raft.contct_mm")] {
        let odd = good.replace(table, &format!("{table}\ncontct_mm = 1.0"));
        let error = SupportProfile::from_toml_str(&odd, path()).expect_err("a slip");
        assert!(
            matches!(&error, ProfileError::UnknownKey { key: named, .. } if named == key),
            "{error}"
        );
    }
    let odd = format!("densty = 2.0\n{good}");
    let error = SupportProfile::from_toml_str(&odd, path()).expect_err("a slip");
    assert!(matches!(error, ProfileError::UnknownKey { key, .. } if key == "densty"));
}

/// A sphere tip 0.35 mm across on a 0.8 mm pillar, 2 mm of cone between them.
fn sphere(bite_mm: f32, neck_mm: Option<f32>) -> SupportProfile {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    profile.tip.shape = ContactShape::Sphere;
    profile.tip.contact_diameter_mm = 0.35;
    profile.tip.contact_depth_mm = bite_mm;
    profile.tip.neck_diameter_mm = neck_mm;
    profile.top.length_mm = 2.0;
    profile.middle.diameter_mm = 0.8;
    profile.small_pillar.diameter_mm = 0.3;
    profile
}

#[test]
fn a_sphere_tip_holds_by_the_narrowest_of_its_neck_and_the_cut_through_its_ball() {
    let chord = |bite: f32| (bite * (0.35 - bite)).sqrt();
    // Sunk 0.5 mm, the ball ends 0.15 mm in and the equator, a neck as wide, 0.325 mm in.
    let cone = 0.175 + (0.4 - 0.175) * 0.325 / 2.325;
    for (bite, neck, want, what) in [
        (
            0.2,
            None,
            0.0875,
            "half the contact where no neck is stated",
        ),
        (0.2, Some(0.3), 0.15, "the neck stated"),
        (
            0.06,
            Some(0.35),
            chord(0.06),
            "the face's cut through a ball barely in",
        ),
        (
            0.0,
            Some(0.35),
            chord(0.05),
            "a layer's cut through a ball only touching",
        ),
        (
            0.5,
            Some(0.35),
            cone,
            "the cone, the whole ball being inside",
        ),
    ] {
        let got = sphere(bite, neck).held_radius_mm();
        assert!(
            (got - want).abs() < 1e-5,
            "{what}: expected a radius of {want} mm, got {got}"
        );
    }
}

#[test]
fn a_plane_tip_holds_by_what_the_face_cuts_through_it() {
    let mut profile = sphere(0.3, Some(0.1));
    profile.tip.shape = ContactShape::Plane;
    assert_eq!(profile.held_radius_mm(), profile.surface_radius_mm());
}

#[test]
fn a_tip_wider_than_its_pillar_holds_by_the_pillar() {
    for shape in [ContactShape::Plane, ContactShape::Sphere] {
        let mut profile = sphere(0.5, Some(1.0));
        profile.tip.shape = shape;
        profile.tip.contact_diameter_mm = 1.0;
        let got = profile.held_radius_mm();
        assert!(
            (got - 0.4).abs() < 1e-6,
            "{shape:?}: a 0.8 mm pillar has a radius of 0.4 mm, got {got}"
        );
    }
}

#[test]
fn a_tip_is_widened_with_its_neck_and_a_wide_one_is_left_alone() {
    let mut thin = sphere(0.2, None).tip;
    thin.widen_to(0.6);
    assert_eq!(thin.contact_diameter_mm, 0.6);
    assert_eq!(thin.neck_diameter_mm, Some(0.6));

    let mut wide = sphere(0.2, None).tip;
    wide.contact_diameter_mm = 1.2;
    let before = wide;
    wide.widen_to(0.6);
    assert_eq!(wide, before, "its neck is 0.6 mm unstated");
}

#[test]
fn a_neck_is_kept_in_the_file_and_one_left_out_stays_out() {
    for neck in [None, Some(0.3)] {
        let profile = sphere(0.2, neck);
        let source = toml_of(&profile);
        assert_eq!(source.contains("neck_diameter_mm"), neck.is_some());
        let read = SupportProfile::from_toml_str(&source, path()).expect("it reads back");
        assert_eq!(read, profile);
    }
}

#[test]
fn a_neck_wider_than_its_ball_is_refused_on_a_sphere_alone() {
    let mut profile = sphere(0.2, Some(0.4));
    let error = SupportProfile::from_toml_str(&toml_of(&profile), path())
        .expect_err("a cone wider than the ball it leaves");
    assert!(
        matches!(
            error,
            ProfileError::OutOfOrder {
                smaller: "tip.neck_diameter_mm",
                ..
            }
        ),
        "{error}"
    );
    profile.tip.shape = ContactShape::Plane;
    SupportProfile::from_toml_str(&toml_of(&profile), path()).expect("a plane has no neck");
}

#[test]
fn a_profile_that_states_no_edge_offset_has_none() {
    let shipped = SupportProfile::shipped("medium").expect("the medium preset ships");
    let text = toml_of(&shipped)
        .lines()
        .filter(|line| !line.starts_with("edge_offset_mm"))
        .collect::<Vec<_>>()
        .join("\n");
    let parsed = SupportProfile::from_toml_str(&text, path()).expect("still a profile");
    assert_eq!(parsed.edge_offset_mm, 0.0);
}

#[test]
fn an_edge_offset_is_held_to_half_the_spacing_the_density_makes() {
    let mut profile = SupportProfile::shipped("medium").expect("the medium preset ships");
    profile.contact_spacing_mm = 4.0;
    profile.density = 4.0;
    // Four times the supports over an area stand half as far apart: 2 mm, and half of that is 1.
    assert!((profile.edge_offset_limit_mm() - 1.0).abs() < 1e-6);
    profile.edge_offset_mm = 1.0;
    SupportProfile::from_toml_str(&toml_of(&profile), path()).expect("the limit itself is taken");
    for outside in [1.1, -0.1] {
        profile.edge_offset_mm = outside;
        assert!(matches!(
            SupportProfile::from_toml_str(&toml_of(&profile), path()),
            Err(ProfileError::OutOfRange {
                field: "edge_offset_mm",
                ..
            })
        ));
    }
}
