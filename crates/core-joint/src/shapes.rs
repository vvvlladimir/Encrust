//! What is put into and taken out of the halves, each stood on the cut along the seam's
//! normal; see `docs/design/joints.md`, "The shapes".

use core_geometry::{Mesh, Scalar, Vec3, revolve};

use crate::fixing::Fixing;
use crate::outline;

/// Where a fixing stands and the way the upper half lies from it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Stand {
    pub at: Vec3,
    pub normal: Vec3,
}

/// The least the far end of a socket or a pin is across, as a radius, mm.
const LEAST_END_MM: Scalar = 0.05;

/// The chamfer on a peg's ends, mm, which leads it in and clears the flare of a
/// socket's first layers.
fn chamfer(radius_mm: Scalar) -> Scalar {
    (0.25 * radius_mm).min(0.4)
}

/// A pin standing on a half: `sink_mm` of it inside the half so the two are one solid, the
/// rest out of it, narrowing by its lean, its tip chamfered and its side vented.
pub(crate) fn pin(stand: Stand, peg: &Fixing, sink_mm: Scalar) -> Mesh {
    let (radius, length) = (peg.radius_mm, peg.length_mm);
    let tip = (radius - length * peg.lean).max(LEAST_END_MM);
    let cut = chamfer(tip);
    let mut rings = vec![(-sink_mm, radius)];
    if peg.lean > 0.0 {
        rings.push((0.0, radius));
    }
    rings.push((length - cut, tip + cut * peg.lean));
    rings.push((length, tip - cut));
    let outline = outline::peg(peg.profile, peg.turn_rad, radius);
    revolve(stand.at, stand.normal, &rings, &outline)
}

/// A loose dowel standing on the plate at the origin, chamfered at both ends and vented.
pub(crate) fn dowel(peg: &Fixing) -> Mesh {
    let (radius, length) = (peg.radius_mm, peg.length_mm);
    let end = chamfer(radius);
    let rings = [
        (0.0, radius - end),
        (end, radius),
        (length - end, radius),
        (length, radius - end),
    ];
    let outline = outline::peg(peg.profile, 0.0, radius);
    revolve(Vec3::ZERO, Vec3::Z, &rings, &outline)
}

/// What `peg`'s socket takes out of the upper half, or out of the lower where `downward`,
/// `depth_mm` deep, its mouth widened by a 45° chamfer. It starts `clear_mm` outside the half,
/// so its end is not on the half's face, where a boolean would decide two coincident faces.
pub(crate) fn socket(
    stand: Stand,
    peg: &Fixing,
    (depth_mm, clear_mm): (Scalar, Scalar),
    downward: bool,
) -> Mesh {
    let radius = peg.socket_radius();
    let flare = (0.2 * radius).min(0.3);
    let narrowed = |along: Scalar| (radius - along * peg.lean).max(LEAST_END_MM);
    let mut rings = [
        (-clear_mm, radius + flare + clear_mm),
        (flare, narrowed(flare)),
        (depth_mm, narrowed(depth_mm)),
    ];
    if downward {
        rings.reverse();
        rings = rings.map(|(along, radius)| (-along, radius));
    }
    let sizes = (peg.radius_mm, peg.clearance_mm);
    let outline = outline::socket(peg.profile, peg.turn_rad, sizes);
    revolve(stand.at, stand.normal, &rings, &outline)
}

/// `peg`'s own body from `under_mm` below the cut to `over_mm` above it, the same all along.
pub(crate) fn body(stand: Stand, peg: &Fixing, under_mm: Scalar, over_mm: Scalar) -> Mesh {
    let rings = [(-under_mm, peg.radius_mm), (over_mm, peg.radius_mm)];
    let outline = outline::peg(peg.profile, peg.turn_rad, peg.radius_mm);
    revolve(stand.at, stand.normal, &rings, &outline)
}

/// A plain round bar from `from` along `axis` for `length_mm`.
pub(crate) fn bar(from: Vec3, axis: Vec3, radius_mm: Scalar, length_mm: Scalar) -> Mesh {
    let rings = [(0.0, radius_mm), (length_mm, radius_mm)];
    revolve(from, axis, &rings, &outline::round(radius_mm))
}

#[cfg(test)]
mod tests {
    use core_geometry::{diagnose, signed_volume};

    use super::*;
    use crate::settings::{JointKind, Profile};

    const STAND: Stand = Stand {
        at: Vec3::ZERO,
        normal: Vec3::Z,
    };

    fn peg(profile: Profile, lean: Scalar) -> Fixing {
        Fixing {
            profile,
            lean,
            radius_mm: 2.0,
            length_mm: 5.0,
            clearance_mm: 0.1,
            ..Fixing::plain(JointKind::Pins)
        }
    }

    fn closed(mesh: &Mesh, what: &str) -> Scalar {
        let report = diagnose(mesh);
        assert_eq!(report.boundary_edges, 0, "{what} is open: {report:?}");
        let volume = signed_volume(mesh);
        assert!(volume > 0.0, "{what} is wound inward: {volume}");
        volume
    }

    #[test]
    fn a_bar_has_the_volume_of_its_cylinder() {
        let volume = closed(&bar(Vec3::ZERO, Vec3::X, 2.0, 5.0), "a bar");
        // The flats come within 0.01 mm of the circle, so the area is short by under 1%.
        let expected = std::f32::consts::PI * 4.0 * 5.0;
        assert!(
            (volume - expected).abs() / expected < 0.01,
            "pi r2 h is {expected}, got {volume}"
        );
    }

    #[test]
    fn a_vented_pin_is_a_closed_solid_a_little_under_its_cylinder() {
        let volume = closed(&pin(STAND, &peg(Profile::Round, 0.0), 0.1), "a pin");
        let cylinder = std::f32::consts::PI * 4.0 * 5.1;
        assert!(
            volume < cylinder && volume > 0.9 * cylinder,
            "the vent and the chamfer take a few percent off {cylinder}, got {volume}"
        );
    }

    #[test]
    fn every_profile_closes_as_a_pin_a_dowel_and_a_socket_either_way() {
        for profile in Profile::ALL {
            for lean in [0.0, 0.2] {
                let peg = peg(profile, lean);
                closed(&pin(STAND, &peg, 0.1), "a pin");
                closed(&dowel(&peg), "a dowel");
                let up = closed(&socket(STAND, &peg, (4.0, 0.5), false), "a socket");
                let down = closed(&socket(STAND, &peg, (4.0, 0.5), true), "a socket");
                assert!((up - down).abs() / up < 1e-3, "{profile:?}: {up}, {down}");
            }
        }
    }
}
