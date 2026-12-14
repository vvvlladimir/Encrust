//! A plane cut's direction, read as a vector or, as written before a cut could tilt, as the
//! plate axis it was square to (ADR 0493).

use core_geometry::Vec3;
use serde::{Deserialize, Deserializer};

use crate::Axis;

#[derive(Deserialize)]
#[serde(untagged)]
enum Written {
    Axis(Axis),
    Vector(Vec3),
}

/// The normal a cut was written with, by vector or by axis.
pub(crate) fn normal_or_axis<'de, D: Deserializer<'de>>(reader: D) -> Result<Vec3, D::Error> {
    Ok(match Written::deserialize(reader)? {
        Written::Axis(axis) => axis.unit(),
        Written::Vector(normal) => normal,
    })
}
