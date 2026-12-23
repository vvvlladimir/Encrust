//! `plate.toml`: a plate of several models written by hand or by a script, each with its
//! own placement, supports and wall. The format is `docs/cli.md`; ADR 0179.

use std::ops::RangeInclusive;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use core_edit::ranges;
use core_engine::SupportPlan;
use core_geometry::{Scalar, Vec2, Vec3};
use serde::Deserialize;

use crate::args::JobArgs;
use crate::hollowing::Mode;
use crate::numbers::{finite, positive};
use crate::pipeline::Watch;
use crate::profiles::{self, Selection};
use crate::stage::{Shaping, Staged, plate_of, refuse_one_model_flags};

/// The whole file. A key it does not know is refused, so a typo is not a setting quietly
/// left at its default.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlateFile {
    pub printer: Option<String>,
    pub resin: Option<String>,
    pub layer_height_mm: Option<Scalar>,
    #[serde(default)]
    pub arrange: bool,
    #[serde(rename = "model")]
    pub models: Vec<ModelEntry>,
}

/// One model on the plate.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ModelEntry {
    /// The mesh, relative to the plate file.
    pub path: PathBuf,
    /// Degrees around X, Y and Z, in that order.
    pub rotate: Option<[Scalar; 3]>,
    pub scale: Option<Scale>,
    /// Where the middle of the footprint goes, plate millimetres.
    pub position: Option<[Scalar; 2]>,
    /// The support profile this model is held up by, by catalogue id.
    pub supports: Option<String>,
    pub hollow: Option<Wall>,
}

impl ModelEntry {
    /// Every number it places the model by, with its key.
    fn placing(&self) -> Vec<(&'static str, Scalar)> {
        let scale = self.scale.map(|scale| match scale {
            Scale::Uniform(factor) => [factor; 3],
            Scale::PerAxis(factors) => factors,
        });
        let named = |name, values: &[Scalar]| values.iter().map(|value| (name, *value)).collect();
        let of = |name, values: Option<&[Scalar]>| -> Vec<_> {
            values.map_or_else(Vec::new, |values| named(name, values))
        };
        [
            of("rotate", self.rotate.as_ref().map(<[Scalar; 3]>::as_slice)),
            of("scale", scale.as_ref().map(<[Scalar; 3]>::as_slice)),
            of(
                "position",
                self.position.as_ref().map(<[Scalar; 2]>::as_slice),
            ),
        ]
        .concat()
    }
}

/// One factor for every axis, or one each.
#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(untagged)]
pub enum Scale {
    Uniform(Scalar),
    PerAxis([Scalar; 3]),
}

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Wall {
    pub wall_mm: Scalar,
    #[serde(default)]
    pub mode: Mode,
    /// Opens the shell through the floor it stands on, as `--hollow-open-floor` does.
    #[serde(default)]
    pub open_floor: bool,
    /// Keeps the wall solid wherever the model is thinner than this, mm, as
    /// `--keep-solid-under` does.
    pub keep_solid_under_mm: Option<Scalar>,
}

/// Reads a plate file.
pub fn read(path: &Path) -> Result<PlateFile> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    let plate: PlateFile =
        toml::from_str(&text).with_context(|| format!("{} is not a plate file", path.display()))?;
    if plate.models.is_empty() {
        bail!("{} names no [[model]]", path.display());
    }
    check_numbers(&plate).with_context(|| format!("in {}", path.display()))?;
    Ok(plate)
}

/// Refuses a number no flag for the same setting takes.
fn check_numbers(plate: &PlateFile) -> Result<()> {
    let held = |name: &str, value: Option<Scalar>, range: RangeInclusive<Scalar>| match value {
        Some(value) if !range.contains(&value) => {
            bail!(
                "`{name}` is {value}, not from {} to {}",
                range.start(),
                range.end()
            )
        }
        _ => Ok(()),
    };
    for wall in plate
        .models
        .iter()
        .filter_map(|model| model.hollow.as_ref())
    {
        held("wall_mm", Some(wall.wall_mm), ranges::WALL_MM)?;
        held(
            "keep_solid_under_mm",
            wall.keep_solid_under_mm,
            ranges::SOLID_UNDER_MM,
        )?;
    }
    if let Some(layer_height_mm) = plate.layer_height_mm {
        positive(&layer_height_mm.to_string())
            .map_err(|why| anyhow!("`layer_height_mm`: {why}"))?;
    }
    let placed = plate.models.iter().flat_map(ModelEntry::placing);
    placed.into_iter().try_for_each(|(name, value)| {
        finite(&value.to_string())
            .map(|_| ())
            .map_err(|why| anyhow!("`{name}`: {why}"))
    })
}

/// The files the plate `path` describes reads its models from.
pub fn model_paths(path: &Path) -> Result<Vec<PathBuf>> {
    let beside = path.parent().unwrap_or(Path::new("."));
    let plate = read(path)?;
    Ok(plate
        .models
        .iter()
        .map(|model| beside.join(&model.path))
        .collect())
}

/// Stages the plate `path` describes. A flag wins over the file, and the file over the
/// profiles.
pub fn stage(path: &Path, arrange: bool, job: &JobArgs, watch: &Watch) -> Result<Staged> {
    let plate = read(path)?;
    let arrange = arrange || plate.arrange;
    if arrange && plate.models.iter().any(|model| model.position.is_some()) {
        bail!("a plate that is arranged places every model itself; drop `position` or `arrange`");
    }

    let flags = &job.profile;
    // The standard machine stands in for both, the file's resin with it.
    let named = (!flags.standard_machine).then_some(&plate);
    let chosen = profiles::resolve(&Selection {
        printer_id: (flags.printer_id()).or(named.and_then(|plate| plate.printer.as_deref())),
        printer_path: flags.profile.as_deref(),
        resin_id: (flags.resin.as_deref()).or(named.and_then(|plate| plate.resin.as_deref())),
        resin_path: flags.material.as_deref(),
    })?;
    let layer_height_mm = job.slicing.layer_height.or(plate.layer_height_mm);
    let chosen = flags.printed(chosen, layer_height_mm)?;

    if !job.only.is_empty() {
        bail!(
            "--only names objects of a plate, and a plate file shapes each model by its own keys"
        );
    }
    let base = Shaping::of(job)?;
    if plate.models.len() > 1 {
        refuse_one_model_flags(&base, false)?;
    }
    let beside = path.parent().unwrap_or(Path::new("."));
    let entries: Vec<_> = plate
        .models
        .iter()
        .map(|model| {
            let shaping = shaping_of(&base, model, job.supports.support_cavity)?;
            Ok((beside.join(&model.path), shaping))
        })
        .collect::<Result<_>>()?;
    let held_inside = |shaping: &Shaping| shaping.hollow.wanted() && shaping.supports.is_some();
    if job.supports.support_cavity
        && job.recipe_asked().is_none()
        && !entries.iter().any(|(_, shaping)| held_inside(shaping))
    {
        bail!(
            "--support-cavity holds up a hollowed model's cavity, and no model is both hollowed and supported"
        );
    }
    plate_of(&entries, arrange, job, &chosen, watch)
}

/// What the flags ask of every model, with this entry's own settings where a flag was not
/// given; supports the entry names hold up its cavity with `cavity`.
fn shaping_of(flags: &Shaping, model: &ModelEntry, cavity: bool) -> Result<Shaping> {
    let mut shaping = flags.clone();
    let transform = &mut shaping.import.transform;
    transform.rotate = transform.rotate.or(model.rotate.map(Vec3::from_array));
    transform.scale = transform.scale.or(model.scale.map(|scale| match scale {
        Scale::Uniform(factor) => Vec3::splat(factor),
        Scale::PerAxis(factors) => Vec3::from_array(factors),
    }));
    if shaping.supports.is_none()
        && let Some(id) = model.supports.as_deref()
    {
        shaping.supports = Some(SupportPlan {
            cavity,
            ..crate::profiles::plan_of(id)?
        });
        shaping.supports_id = Some(id.to_owned());
        shaping.keyed.supports = true;
    }
    if !shaping.hollow.wanted()
        && let Some(wall) = model.hollow
    {
        shaping.hollow.thickness_mm = Some(wall.wall_mm);
        shaping.hollow.mode = wall.mode;
        shaping.hollow.open_floor = wall.open_floor;
        shaping.keyed.hollow = true;
        if let Some(under_mm) = wall.keep_solid_under_mm {
            let kept = &mut shaping.hollow.keep_solid.under_mm;
            *kept = kept.or(Some(under_mm));
        }
    }
    shaping.position = model.position.map(Vec2::from_array);
    Ok(shaping)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plate_file_reads_every_key_it_documents() {
        let plate: PlateFile = toml::from_str(
            r#"
            printer = "elegoo-mars-4-ultra"
            resin = "my-grey"
            layer_height_mm = 0.03
            [[model]]
            path = "a.stl"
            rotate = [0, 0, 45]
            scale = 1.5
            position = [60, 40]
            supports = "medium"
            [[model]]
            path = "b.stl"
            scale = [1, 2, 1]
            hollow = { wall_mm = 2.0, mode = "internal", open_floor = true }
            [[model]]
            path = "c.stl"
            hollow = { wall_mm = 1.0, mode = "external", keep_solid_under_mm = 6 }
            "#,
        )
        .expect("the documented example parses");

        assert_eq!(plate.models.len(), 3);
        assert_eq!(plate.models[0].rotate, Some([0.0, 0.0, 45.0]));
        assert!(matches!(plate.models[0].scale, Some(Scale::Uniform(factor)) if factor == 1.5));
        assert!(matches!(
            plate.models[1].hollow,
            Some(Wall {
                mode: Mode::Internal,
                open_floor: true,
                ..
            })
        ));
        assert!(matches!(
            plate.models[2].hollow,
            Some(Wall {
                mode: Mode::External,
                keep_solid_under_mm: Some(6.0),
                ..
            })
        ));
    }

    #[test]
    fn a_misspelt_key_is_refused_rather_than_ignored() {
        let read = toml::from_str::<PlateFile>("[[model]]\npath = \"a.stl\"\nrotation = [0, 0, 1]");
        assert!(read.is_err(), "`rotation` is not a key; `rotate` is");
    }
}
