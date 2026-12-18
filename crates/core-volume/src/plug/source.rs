use core_csg::Solid;
use core_geometry::{Aabb, BoundingVolume, Mesh, Scalar, cuboid};

use super::reaches;
use crate::cancel::Cancel;
use crate::drain::DrainHole;
use crate::drilled::held_in;
use crate::error::VolumeError;
use crate::model_read::ModelRead;

/// How far past the holes the model read for their plugs is kept, millimetres: room for a
/// hole moved or added beside them to be cut from the same piece.
const CROP_MARGIN_MM: Scalar = 5.0;

/// The piece of a model round its holes, kept as the solid their plugs are cut from:
/// a change of gap, or a hole moved nearby, cuts only the plugs again (ADR 0321).
#[derive(Debug)]
pub struct PlugSource {
    solid: Option<Solid>,
    /// The boxes, one a hole, the solid holds the model in; `None`, all of it, where the
    /// crop failed or would keep the whole.
    regions: Option<Vec<Aabb>>,
    /// The plugs are cut from the whole model as its [`ModelRead`] holds it, not from a crop.
    whole: bool,
}

impl PlugSource {
    /// `model` round what `holes` cut through a wall of `wall_mm`, only its faces there read;
    /// `None` where that takes a read of all of it.
    fn near(
        model: &Mesh,
        holes: &[DrainHole],
        wall_mm: Option<Scalar>,
        cancel: Cancel<'_>,
    ) -> Option<Self> {
        let regions = regions(holes, wall_mm);
        Some(Self {
            solid: Some(held_in(model, &regions, cancel).ok()?),
            regions: Some(regions),
            whole: false,
        })
    }

    /// `whole`, `model` as the engine read it, kept only round what `holes` cut through a
    /// wall of `wall_mm`. A model it refused even mended holds nothing, and its plugs are sampled.
    pub(super) fn read(
        whole: Option<&Solid>,
        model: &Mesh,
        holes: &[DrainHole],
        wall_mm: Option<Scalar>,
    ) -> Self {
        let Some(whole) = whole else {
            return Self {
                solid: None,
                regions: None,
                whole: false,
            };
        };
        let regions = regions(holes, wall_mm);
        let crops = model
            .aabb()
            .is_some_and(|bounds| !regions.iter().any(|region| contains(region, &bounds)));
        match crops.then(|| cropped(whole, &regions)).flatten() {
            Some(solid) => Self {
                solid: Some(solid),
                regions: Some(regions),
                whole: false,
            },
            None => Self {
                solid: None,
                regions: None,
                whole: true,
            },
        }
    }

    /// Whether every plug `holes` ask for, at any gap, lies in what was kept.
    pub(super) fn covers(&self, holes: &[DrainHole], wall_mm: Option<Scalar>) -> bool {
        let Some(regions) = &self.regions else {
            return true;
        };
        reaches(holes, wall_mm).all(|reach| regions.iter().any(|region| contains(region, &reach)))
    }

    /// Whether it holds the whole model read, which is too big to keep for the next cut.
    pub(super) fn is_whole(&self) -> bool {
        self.whole
    }

    /// The solid plugs are cut from, where the model was read as one with an inside.
    pub(super) fn readable(&self) -> Option<&Solid> {
        self.solid.as_ref().filter(|solid| !solid.is_empty())
    }
}

/// The box kept of a model round each body `holes` could leave a plug.
fn regions(holes: &[DrainHole], wall_mm: Option<Scalar>) -> Vec<Aabb> {
    reaches(holes, wall_mm)
        .map(|reach| reach.loosened(CROP_MARGIN_MM))
        .collect()
}

/// What of `whole` lies in any of `regions`, or `None` where the engine fails.
fn cropped(whole: &Solid, regions: &[Aabb]) -> Option<Solid> {
    let boxes = regions
        .iter()
        .map(|region| Solid::new(&cuboid(region.mins, region.maxs)))
        .collect::<Result<Vec<_>, _>>()
        .ok()?;
    whole.intersection(&Solid::union_all(&boxes).ok()?).ok()
}

fn contains(outer: &Aabb, inner: &Aabb) -> bool {
    outer.mins.cmple(inner.mins).all() && outer.maxs.cmpge(inner.maxs).all()
}

/// What plugs for `holes` are cut from: the model near them alone or, where that cannot be
/// closed, a crop of all of it read.
pub(super) fn source_for(
    read: &ModelRead,
    holes: &[DrainHole],
    wall_mm: Option<Scalar>,
    cancel: Cancel<'_>,
) -> Result<PlugSource, VolumeError> {
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    if let Some(near) = PlugSource::near(read.model(), holes, wall_mm, cancel) {
        return Ok(near);
    }
    let whole = read.solid(cancel);
    // Given up, the read is no refusal to remember.
    if cancel.asked() {
        return Err(VolumeError::Cancelled);
    }
    Ok(PlugSource::read(whole.ok(), read.model(), holes, wall_mm))
}
