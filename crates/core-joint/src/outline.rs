//! The outlines pegs and their sockets have down their axis; see `docs/design/joints.md`, "The
//! shapes".

use core_geometry::{Scalar, Vec2, segments_for, turns};

use crate::settings::Profile;

/// Furthest a round side's flats stray from the true circle, mm: under what a panel's
/// pixel resolves.
const ROUND_MM: Scalar = 0.01;

/// Fewest flats round a peg, so a very thin one is still round enough to turn in.
const FEWEST_SIDES: usize = 24;

/// Where a peg's side is cut flat, as a share of its radius: the gap it leaves, some
/// 0.3 mm on a 4 mm peg, lets air and spare glue out of a blind socket.
const VENT: Scalar = 0.85;

/// Where a D's side is cut flat, as a share of its radius.
const D_FLAT: Scalar = 0.6;

/// An outline as [`core_geometry::revolve`] takes it: a ring of one unit across, to be scaled
/// by a radius.
pub(crate) type Outline = Vec<Vec2>;

/// How near a profile's nearest flat comes to its axis, as a share of the circle round it.
pub(crate) fn inner_share(profile: Profile) -> Scalar {
    corners(profile).map_or(1.0, |count| (std::f32::consts::PI / count as Scalar).cos())
}

/// The corners of a profile that has them.
fn corners(profile: Profile) -> Option<usize> {
    match profile {
        Profile::Round | Profile::D => None,
        Profile::Hexagon => Some(6),
        Profile::Square => Some(4),
        Profile::Triangle => Some(3),
    }
}

/// The circle round a socket `clearance_mm` wider a side than a peg of `radius_mm`.
pub(crate) fn socket_radius(profile: Profile, radius_mm: Scalar, clearance_mm: Scalar) -> Scalar {
    radius_mm + clearance_mm / inner_share(profile)
}

/// How far across a peg of `radius_mm` or its socket is round.
pub(crate) fn round(radius_mm: Scalar) -> Outline {
    turns(sides(radius_mm)).collect()
}

pub(crate) fn sides(radius_mm: Scalar) -> usize {
    segments_for(radius_mm, ROUND_MM).max(FEWEST_SIDES)
}

/// A peg's outline turned by `turn_rad`, with its vent: a flat off its round side, or off one
/// corner.
pub(crate) fn peg(profile: Profile, turn_rad: Scalar, radius_mm: Scalar) -> Outline {
    let outline = shaped(profile, radius_mm, D_FLAT);
    turned(clipped(&outline, Vec2::X, VENT), turn_rad)
}

/// The outline of a socket `clearance_mm` wider a side than a peg of `radius_mm`.
pub(crate) fn socket(
    profile: Profile,
    turn_rad: Scalar,
    (radius_mm, clearance_mm): (Scalar, Scalar),
) -> Outline {
    let around_mm = radius_mm + clearance_mm;
    let flat = (D_FLAT * radius_mm + clearance_mm) / around_mm;
    turned(shaped(profile, around_mm, flat), turn_rad)
}

/// A profile within the unit circle, a D's flat `d_flat` from its middle, away from the vent.
fn shaped(profile: Profile, radius_mm: Scalar, d_flat: Scalar) -> Outline {
    match corners(profile) {
        Some(count) => turns(count).collect(),
        None if profile == Profile::D => clipped(&round(radius_mm), Vec2::NEG_X, d_flat),
        None => round(radius_mm),
    }
}

fn turned(outline: Outline, turn_rad: Scalar) -> Outline {
    let turn = Vec2::from_angle(turn_rad);
    outline
        .into_iter()
        .map(|point| turn.rotate(point))
        .collect()
}

/// What of convex `outline` lies no further than `most` along `toward`.
fn clipped(outline: &[Vec2], toward: Vec2, most: Scalar) -> Outline {
    let mut kept = Vec::with_capacity(outline.len() + 2);
    for (index, from) in outline.iter().enumerate() {
        let to = outline[(index + 1) % outline.len()];
        let (over, next) = (from.dot(toward) - most, to.dot(toward) - most);
        if over <= 0.0 {
            kept.push(*from);
        }
        // A point on the line itself is kept already.
        if over * next < 0.0 {
            kept.push(from.lerp(to, over / (over - next)));
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use core_geometry::ring_area;

    use super::*;

    #[test]
    fn a_socket_stands_the_clearance_off_every_side_of_its_peg() {
        for profile in Profile::ALL {
            let (radius, clearance) = (3.0, 0.1);
            let around = socket_radius(profile, radius, clearance);
            let gap = |toward: Vec2| {
                let furthest = |outline: &[Vec2], radius: Scalar| {
                    (outline.iter().map(|point| point.dot(toward) * radius))
                        .fold(Scalar::MIN, Scalar::max)
                };
                furthest(&socket(profile, 0.0, (radius, clearance)), around)
                    - furthest(&shaped(profile, radius, D_FLAT), radius)
            };
            // Across the middle of a side: a D's flat, and each polygon's side opposite +X's corner.
            let toward = match profile {
                Profile::Round | Profile::D | Profile::Triangle => Vec2::NEG_X,
                Profile::Hexagon => Vec2::from_angle(std::f32::consts::FRAC_PI_6),
                Profile::Square => Vec2::from_angle(std::f32::consts::FRAC_PI_4),
            };
            assert!(
                (gap(toward) - clearance).abs() < 0.01,
                "{profile:?}: 0.1 mm a side, got {}",
                gap(toward)
            );
        }
    }

    #[test]
    fn a_vent_takes_a_little_off_one_side() {
        for profile in Profile::ALL {
            let whole = ring_area(shaped(profile, 2.0, D_FLAT)).abs();
            let vented = ring_area(peg(profile, 0.0, 2.0)).abs();
            assert!(
                vented < whole && vented > 0.9 * whole,
                "{profile:?}: {vented} of {whole}"
            );
        }
    }
}
