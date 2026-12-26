//! The settings of a print and its masks, which a run that only shapes the plate has no use for.

use super::{JobArgs, RasterArgs, SliceArgs};

/// Warns of each setting typed that `job`, a run which `does` what it says, leaves unused; one a
/// project it writes keeps is used.
pub(crate) fn warn_of_unexposed(job: &JobArgs, does: &str) {
    let mut typed = job.profile.set.flags_typed();
    let keeps_project = job.edits.project_out.is_some();
    typed.extend(cut(&job.slicing, keeps_project));
    typed.extend(masked(&job.raster, keeps_project));
    if !typed.is_empty() {
        tracing::warn!(
            "{does} and exposes nothing: without effect here, {}",
            typed.join(", ")
        );
    }
}

fn cut(slicing: &SliceArgs, keeps_project: bool) -> impl Iterator<Item = &'static str> {
    given([
        (
            "--layer-height",
            slicing.layer_height.is_some() && !keeps_project,
        ),
        ("--exposure-at", !slicing.exposure_at.is_empty()),
        ("--adaptive", slicing.adaptive),
        ("--min-layer-height", slicing.min_layer_height.is_some()),
        ("--samples-per-layer", slicing.samples_per_layer.get() > 1),
        ("--check-drainage", slicing.check_drainage),
    ])
}

fn masked(raster: &RasterArgs, keeps_project: bool) -> impl Iterator<Item = &'static str> {
    given([
        ("--anti-alias", raster.anti_alias),
        ("--no-anti-alias", raster.no_anti_alias),
        ("--smooth-layer-steps", raster.smooth_layer_steps),
        ("--no-smooth-layer-steps", raster.no_smooth_layer_steps),
        ("--grey-levels", raster.grey_levels.is_some()),
        ("--grey-range", raster.grey_range.is_some()),
        ("--blur", raster.blur.is_some()),
        ("--remove-islands", raster.remove_islands && !keeps_project),
        ("--ctb-version", raster.ctb_version.is_some()),
    ])
}

/// The names of the flags given, of each with whether it was.
pub(crate) fn given<const N: usize>(
    flags: [(&'static str, bool); N],
) -> impl Iterator<Item = &'static str> {
    (flags.into_iter()).filter_map(|(flag, given)| given.then_some(flag))
}
