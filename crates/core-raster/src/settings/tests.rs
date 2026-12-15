use super::*;

fn settings() -> RasterSettings {
    RasterSettings {
        width_px: 64,
        height_px: 32,
        pitch: PixelPitch { x: 0.1, y: 0.1 },
        mirror_x: false,
        mirror_y: false,
        shading: Shading::default(),
        grey: Grey::default(),
        blur_px: 0,
    }
}

#[test]
fn a_binned_panel_places_a_point_where_the_full_one_does() {
    let full = RasterSettings {
        mirror_x: true,
        ..settings()
    };
    let bin = NonZeroU8::new(2).expect("two is not zero");
    let binned = full.binned(bin);
    assert_eq!((binned.width_px, binned.height_px), (32, 16));
    let (at_full, at_binned) = (full.plate_mm([1.3, 0.7]), binned.plate_mm([1.3, 0.7]));
    assert!(
        at_full.distance(at_binned) < 1e-5,
        "the same point of the plate, {at_full}; got {at_binned}"
    );
}

#[test]
fn the_anti_alias_level_is_how_many_greys_an_edge_is_drawn_in() {
    let with = |shading, levels| RasterSettings {
        shading,
        grey: Grey {
            levels: NonZeroU8::new(levels),
            ..Grey::default()
        },
        ..settings()
    };
    assert_eq!(
        with(Shading::Binary, 8).anti_alias_level(16),
        4,
        "the inert default"
    );
    assert_eq!(with(Shading::Coverage, 4).anti_alias_level(16), 4);
    assert_eq!(with(Shading::Coverage, 64).anti_alias_level(16), 16);
    assert_eq!(
        with(Shading::Coverage, 0).anti_alias_level(16),
        16,
        "every grey"
    );
}

#[test]
fn a_sharp_edge_with_dimmed_steps_states_its_greys() {
    let stepped = RasterSettings {
        shading: Shading::Binary,
        grey: Grey {
            levels: NonZeroU8::new(8),
            layer_steps: Some(LayerSteps {
                penetration_depth_mm: 0.1,
            }),
            ..Grey::default()
        },
        ..settings()
    };
    assert!(stepped.writes_grey());
    assert_eq!(stepped.anti_alias_level(16), 8);
}

#[test]
fn full_range_grey_is_coverage_scaled_to_255() {
    let grey = Grey::default();
    assert_eq!(grey.shade(0.5), 128);
    assert_eq!(grey.shade(1.0), 255);
    assert_eq!(grey.shade(0.0), 0);
}

#[test]
fn eight_levels_are_one_rung_per_eighth_covered() {
    let grey = Grey {
        levels: NonZeroU8::new(8),
        ..Grey::default()
    };
    // 31, 63, ..., 255: one rung per eighth of a pixel covered.
    let rungs: Vec<u8> = (1..=8).map(|n| grey.shade(n as f32 / 8.0)).collect();
    assert_eq!(rungs, vec![31, 63, 95, 127, 159, 191, 223, 255]);
}

#[test]
fn an_edge_grey_is_raised_to_the_bottom_then_spread_over_the_range() {
    let lifted = GreyRange { min: 127, max: 255 };
    assert_eq!(lifted.spread(3), 191, "raised to 127, then spread");
    assert_eq!(lifted.spread(127), 191);
    assert_eq!(lifted.spread(144), 199);
    assert_eq!(lifted.spread(240), 247);
    let capped = GreyRange { min: 0, max: 200 };
    assert_eq!(capped.spread(64), 50);
    assert_eq!(capped.spread(248), 195);
    for range in [lifted, capped] {
        assert_eq!(range.spread(0), 0, "black stays black");
        assert_eq!(range.spread(255), 255, "full white stays white");
    }
    assert!((0..=255).all(|value| GreyRange::FULL.spread(value) == value));
}

#[test]
fn a_range_whose_bottom_is_over_its_top_is_rejected() {
    let inverted = RasterSettings {
        grey: Grey {
            range: GreyRange { min: 200, max: 100 },
            ..Grey::default()
        },
        ..settings()
    };
    assert!(matches!(
        inverted.validate(),
        Err(RasterError::InvertedGreyRange { min: 200, max: 100 })
    ));
}

#[test]
fn a_resin_without_penetration_depth_cannot_dim_a_step() {
    let flat = RasterSettings {
        grey: Grey {
            layer_steps: Some(LayerSteps {
                penetration_depth_mm: 0.0,
            }),
            ..Grey::default()
        },
        ..settings()
    };
    assert!(matches!(
        flat.validate(),
        Err(RasterError::NonPositivePenetrationDepth(_))
    ));
}

#[test]
fn a_sound_request_validates() {
    assert!(settings().validate().is_ok());
}

#[test]
fn zero_resolution_is_rejected() {
    let broken = RasterSettings {
        width_px: 0,
        ..settings()
    };
    assert!(matches!(
        broken.validate(),
        Err(RasterError::ZeroResolution { .. })
    ));
}

#[test]
fn non_positive_pitch_is_rejected() {
    let broken = RasterSettings {
        pitch: PixelPitch { x: 0.0, y: 0.1 },
        ..settings()
    };
    assert!(matches!(
        broken.validate(),
        Err(RasterError::NonPositivePixelPitch(_))
    ));
}

#[test]
fn a_panel_with_more_pixels_than_an_index_can_hold_is_rejected() {
    let broken = RasterSettings {
        width_px: 100_000,
        height_px: 100_000,
        ..settings()
    };
    assert!(matches!(
        broken.validate(),
        Err(RasterError::PanelTooLarge { .. })
    ));
}
