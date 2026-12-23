//! The command line's flags as the fields a client gave, for an error the command line words by
//! its flags, which no client sees.

use serde_json::Value;

/// Each flag a tool turns a field into, without its dashes, and that field.
pub(crate) const FIELDS: &[(&str, &str)] = &[
    ("adaptive", "slicing.adaptive"),
    ("anti-alias", "slicing.anti_alias"),
    ("arrange", "modelling.arrange"),
    ("array", "modelling.array"),
    ("ball-grip", "ball_grip_pct"),
    ("ball-size", "ball_mm"),
    ("blur", "slicing.blur_px"),
    ("bottom-exposure", "bottom_exposure_s"),
    ("bottom-layers", "bottom_layers"),
    ("bottom-light-power", "bottom_light_power"),
    ("bottom-wait-after-lift", "bottom_wait_after_lift_s"),
    ("bottom-wait-after-retract", "bottom_wait_after_retract_s"),
    ("bottom-wait-before-lift", "bottom_wait_before_lift_s"),
    ("bridge", "mend.bridge"),
    ("channel", "drains.channels"),
    ("channel-size", "drains.channel_mm"),
    ("clean-surface", "pose.clean_surface"),
    ("combine", "modelling.combine"),
    ("copies", "modelling.copies"),
    ("cusp", "slicing.cusp_mm"),
    ("cut", "modelling.cut"),
    ("cut-knife", "modelling.cut_along"),
    ("cut-loop", "modelling.cut_along"),
    ("cut-plane", "modelling.cut.through_mm"),
    ("cut-through", "modelling.cut_along"),
    ("cut-toward", "modelling.cut_along.toward"),
    ("cut-upright", "upright"),
    ("density", "density_g_cm3"),
    ("dovetail-size", "dovetail_mm"),
    ("drain", "drains.diameter_mm"),
    ("drain-at", "drains.at_mm"),
    ("drain-depth", "drains.depth_mm"),
    ("drain-plugs", "drains.plugs"),
    ("drain-sides", "drains.sides"),
    ("drain-support-at", "drains.support_at_mm"),
    ("drain-taper", "drains.taper"),
    ("drain-turn", "drains.turn_deg"),
    ("drain-walled", "drains.kind"),
    ("drill-cups", "fixes.drill_cups"),
    ("drop-faces", "mend.drop_faces"),
    ("drop-shells", "mend.drop_shells"),
    ("exposure", "exposure_s"),
    ("exposure-at", "slicing.exposure_bands"),
    ("flip-faces", "mend.flip_faces"),
    ("grey-levels", "slicing.grey_levels"),
    ("hanging-passes", "slicing.remove_islands_passes"),
    ("hold-necks", "fixes.hold_necks"),
    ("hollow", "hollow.wall_mm"),
    ("hollow-mode", "hollow.mode"),
    ("hollow-open-floor", "hollow.open_floor"),
    ("infill", "hollow.infill"),
    ("infill-cell", "hollow.infill_cell_mm"),
    ("infill-density", "hollow.infill_density"),
    ("joint", "joint"),
    ("joint-angle", "joint_angle_deg"),
    ("joint-at", "joint_at_mm"),
    ("joint-clearance", "clearance_mm"),
    ("joint-count", "joint_count"),
    ("joint-flip", "joint_flip"),
    ("joint-profile", "joint_profile"),
    ("joint-rod", "rod_mm"),
    ("joint-rotation", "joint_rotation_deg"),
    ("keep", "keep"),
    ("keep-solid", "hollow.keep_solid_at_mm"),
    ("keep-solid-size", "hollow.keep_solid_reach_mm"),
    ("keep-solid-under", "hollow.keep_solid_under_mm"),
    ("key-size", "key_mm"),
    ("label", "modelling.label.text"),
    ("label-angle", "modelling.label.angle_deg"),
    ("label-at", "modelling.label.at_mm"),
    ("label-depth", "modelling.label.depth_mm"),
    ("label-follow", "modelling.label.follow"),
    ("label-font", "modelling.label.font"),
    ("label-height", "modelling.label.height_mm"),
    ("label-sunk", "modelling.label.sunk"),
    ("layer-height", "layer_height_mm"),
    ("lift", "supports.lift_mm"),
    ("lift-distance", "lift_distance_mm"),
    ("lift-speed", "lift_speed_mm_min"),
    ("light-off-delay", "light_off_delay_s"),
    ("light-power", "light_power"),
    ("magnet-size", "magnet_mm"),
    ("material", "resin"),
    ("max-tilt", "pose.max_tilt_deg"),
    ("merge-supports", "supports.merge_at_mm"),
    ("min-layer-height", "slicing.min_layer_height_mm"),
    ("mirror", "modelling.mirror"),
    ("mirror-copy", "modelling.mirror_copy"),
    ("move", "modelling.move_mm"),
    ("name", "name"),
    ("no-anti-alias", "slicing.anti_alias"),
    ("no-drain-vent", "drains.vent"),
    ("no-smooth-layer-steps", "slicing.smooth_layer_steps"),
    ("only", "objects"),
    ("orient", "pose"),
    ("orient-goal", "pose.goal"),
    ("orient-keep-clear", "pose.keep_clear_at_mm"),
    ("orient-keep-clear-radius", "pose.keep_clear_radius_mm"),
    ("orient-pick", "pose.pick"),
    ("part-off", "modelling.part_off_at_mm"),
    ("parts", "modelling.parts"),
    ("parts-loops", "modelling.parts.loops"),
    ("peg-size", "peg_mm"),
    ("plug-gap", "drains.plug_gap_mm"),
    ("precision", "hollow.precision"),
    ("printer", "printer"),
    ("profile", "printer"),
    ("recipe", "recipe"),
    ("relief", "relief.depth_mm"),
    ("relief-angle", "relief.tile_angle_deg"),
    ("relief-hold-bottom", "relief.hold_bottom_deg"),
    ("relief-hold-top", "relief.hold_top_deg"),
    ("relief-image", "relief.image"),
    ("relief-invert", "relief.invert"),
    ("relief-smooth", "relief.smooth_px"),
    ("relief-symmetric", "relief.symmetric"),
    ("relief-tile", "relief.tile_mm"),
    ("remove-islands", "slicing.remove_islands_passes"),
    ("repair", "repair"),
    ("resin", "resin"),
    ("retract-distance", "retract_distance_mm"),
    ("retract-speed", "retract_speed_mm_min"),
    ("rod-depth", "rod_depth_mm"),
    ("rotate", "pose.degrees"),
    ("scale", "modelling.scale"),
    ("seam-tolerance", "mend.seam_tolerance_mm"),
    ("shown-at", "supports.shown_at_mm"),
    ("smallest-shell", "mend.smallest_shell_mm2"),
    ("smooth-layer-steps", "slicing.smooth_layer_steps"),
    ("split", "modelling.split_smallest_mm3"),
    ("split-smallest", "modelling.split_smallest_mm3"),
    ("support-at", "supports.at_mm"),
    ("support-cavity", "supports.cavity"),
    ("support-islands", "fixes.support_islands"),
    ("support-only-at", "supports.only_at"),
    ("support-profile", "supports.profile"),
    ("supports", "supports"),
    ("symptom", "symptoms"),
    ("transition-layers", "transition_layers"),
    ("unkeyed", "unkeyed"),
    ("wait-after-lift", "wait_after_lift_s"),
    ("wait-after-retract", "wait_after_retract_s"),
    ("wait-before-lift", "wait_before_lift_s"),
    ("weld-tolerance", "mend.weld_tolerance_mm"),
    ("without-supports", "without_supports"),
];

/// Rewords the `error` of `report`, if it has one, in the fields of the tools.
pub fn in_fields(report: &mut Value) {
    let Some(error) = report.get_mut("error") else {
        return;
    };
    if let Some(Value::String(message)) = error.get_mut("message") {
        *message = said(message);
    }
    for cause in error["chain"].as_array_mut().into_iter().flatten() {
        if let Value::String(cause) = cause {
            *cause = said(cause);
        }
    }
}

/// `text` with every flag a field makes named as the field, its `<VALUE>` dropped.
fn said(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("--") {
        let (before, from) = rest.split_at(at);
        out.push_str(before);
        let name = &from[2..];
        let end = name
            .find(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'))
            .unwrap_or(name.len());
        let (flag, after) = name.split_at(end);
        // A flag begins a word: a file called `a--cut.stl` names none.
        let begins = !before.ends_with(|c: char| c.is_alphanumeric() || c == '/' || c == '_');
        if let Some(field) = field_of(flag).filter(|_| begins) {
            out.push_str(field);
            rest = without_value_name(after);
        } else {
            out.push_str("--");
            out.push_str(flag);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

fn field_of(flag: &str) -> Option<&'static str> {
    let known = FIELDS.iter().find(|(known, _)| *known == flag);
    known.map(|(_, field)| *field)
}

/// `after` a flag without the ` <MM>` the command line names its value by.
fn without_value_name(after: &str) -> &str {
    let value = after
        .strip_prefix(" <")
        .and_then(|rest| rest.split_once('>'));
    value.map_or(after, |(_, rest)| rest)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_flag_is_said_as_the_field_it_came_from() {
        assert_eq!(
            said("invalid value 'x' for '--label-height <MM>': \"x\" is not a number"),
            "invalid value 'x' for 'modelling.label.height_mm': \"x\" is not a number"
        );
        assert_eq!(
            said("--drop-shells: there is no shell 7; the model has 1"),
            "mend.drop_shells: there is no shell 7; the model has 1"
        );
    }

    #[test]
    fn a_flag_no_field_makes_and_a_file_name_stay() {
        for text in ["see --help -- or not", "cannot read /tmp/a--cut.stl"] {
            assert_eq!(said(text), text);
        }
    }

    #[test]
    fn the_error_and_its_causes_are_reworded_and_a_report_is_not() {
        let mut failed = json!({"error": {"message": "--scale", "chain": ["--rotate"]}});
        in_fields(&mut failed);
        let expected = json!({"error": {"message": "modelling.scale", "chain": ["pose.degrees"]}});
        assert_eq!(failed, expected);
        let mut report = json!({"note": "--scale"});
        in_fields(&mut report);
        assert_eq!(report, json!({"note": "--scale"}));
    }
}
