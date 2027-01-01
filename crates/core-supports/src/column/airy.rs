use super::room::spaced;
use super::{Column, column_at, face_normal, has_head};
use crate::air::{Meets, has_air};
use crate::clear::Beam;
use crate::mesher::LEAST_AIR_MM;
use crate::placed::Placed;
use core_geometry::{Scalar, Vec3};
use printer_profiles::SupportProfile;

/// `column` where its head keeps the profile's clearance, else stepped along its face from
/// `asked` to where a head as straight does; never turned for air (ADR 0528).
pub(super) fn aired(
    placed: &Placed,
    asked: Vec3,
    column: Column,
    profile: &SupportProfile,
) -> Column {
    let Column {
        point,
        group,
        contact,
        neck,
        landing,
        ..
    } = column;
    // A contact with no head is a small pillar's, which looks for its own air.
    if !has_head(contact, neck) {
        return column;
    }
    for air_mm in airs_mm(profile) {
        if head_has_air(placed, (contact, neck), profile, air_mm) {
            return column;
        }
        let found = spaced(placed, asked, profile)
            .filter(|head| head_has_air(placed, *head, profile, air_mm))
            .map(|head| column_at(placed, point, group, head, profile))
            // Air is no gain to a support that then has nothing to stand on.
            .find(|aired| aired.landing.is_some() || landing.is_none());
        if let Some(aired) = found {
            return Column {
                stepped_from: Some((contact, neck)),
                ..aired
            };
        }
    }
    column
}

/// The air a head is stood with, mm, the first it finds a place for: its profile's clearance,
/// then the least that keeps it off a wall.
fn airs_mm(profile: &SupportProfile) -> impl Iterator<Item = Scalar> + use<> {
    let clearance_mm = profile.clearance_mm;
    let least = (clearance_mm > LEAST_AIR_MM).then_some(LEAST_AIR_MM);
    (clearance_mm > 0.0)
        .then_some(clearance_mm)
        .into_iter()
        .chain(least)
}

/// Whether the head from `contact` to `neck` keeps `air_mm` from all but the face it holds.
pub(crate) fn head_has_air(
    placed: &Placed,
    (contact, neck): (Vec3, Vec3),
    profile: &SupportProfile,
    air_mm: Scalar,
) -> bool {
    let head = Beam {
        from: contact,
        to: neck,
        from_radius_mm: profile.contact_radius_mm(),
        to_radius_mm: profile.pillar_radius_mm(),
    };
    let meets = face_normal(placed, contact).map(|normal| Meets {
        at: contact,
        normal,
    });
    has_air(placed, &head, meets.as_slice(), air_mm)
}

#[cfg(test)]
mod tests;
