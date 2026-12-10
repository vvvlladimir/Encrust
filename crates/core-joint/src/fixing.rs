use core_geometry::Scalar;

use crate::ball::BallShape;
use crate::outline;
use crate::section::Section;
use crate::settings::{Ball, JointKind, Joints, LEAST_TIP_MM, Pegs, Profile};
use crate::spots::Room;

/// Least resin a socket keeps round it and under its floor, mm.
pub(crate) const WALL_MM: Scalar = 0.8;
/// What a magnet or a rod, which cannot be made smaller, is let down to where 0.8 mm leaves
/// no room.
pub(crate) const THIN_WALL_MM: Scalar = 0.4;
/// How far a pin reaches back into its half, so the two are one solid, mm.
pub(crate) const SINK_MM: Scalar = 0.1;
/// How far a socket's cutter starts outside its half and a pillar runs on into the far
/// wall, mm, so neither ends on a face the boolean would have to split hairs over.
pub(crate) const CLEAR_MM: Scalar = 0.5;

/// An automatic peg's diameter as a share of the widest circle its piece of the face
/// holds, and the bounds it is kept within, mm; its length is twice its diameter.
pub(crate) const AUTO_SHARE: Scalar = 0.6;
pub(crate) const AUTO_DIAMETER_MM: (Scalar, Scalar) = (1.5, 12.0);
pub(crate) const AUTO_LENGTH: Scalar = 2.0;
/// An automatic frustum's height as a share of its diameter, and the least share of its
/// width its tip keeps.
const AUTO_HEIGHT: Scalar = 1.5;
const AUTO_TIP: Scalar = 0.4;
/// What an automatic peg's diameter is rounded to, and shrunk by where none fits, mm.
pub(crate) const STEP_MM: Scalar = 0.5;

/// A peg shortened to fit keeps at least this share of its length, or the spot is refused.
pub(crate) const SHORTEST_SHARE: Scalar = 0.5;
/// A peg this much shorter than asked, mm, is as asked: rounding of its depth.
pub(crate) const LENGTH_MM: Scalar = 0.01;

/// The two halves' sides, into the lower one and into the upper.
pub(crate) const LOWER: usize = 0;
pub(crate) const UPPER: usize = 1;

/// One kind of fixing, as far as placing and building it goes: how wide its socket is and how
/// deep each half needs to be for a peg of some length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fixing {
    pub kind: JointKind,
    pub profile: Profile,
    /// How far the profile is turned about the seam's normal.
    pub turn_rad: Scalar,
    /// How far the circle round it narrows for each millimetre off the cut.
    pub lean: Scalar,
    pub radius_mm: Scalar,
    pub length_mm: Scalar,
    /// As drawn, which the resin's drift may have taken below nought.
    pub clearance_mm: Scalar,
    /// Least resin kept round its socket and under its floor.
    pub wall_mm: Scalar,
    pub ball: BallShape,
}

impl Fixing {
    /// A fixing of `kind` with no size yet.
    pub fn plain(kind: JointKind) -> Self {
        Self {
            kind,
            profile: Profile::Round,
            turn_rad: 0.0,
            lean: 0.0,
            radius_mm: 0.0,
            length_mm: 0.0,
            clearance_mm: 0.0,
            wall_mm: WALL_MM,
            ball: BallShape::of(&Ball::default()),
        }
    }

    /// The circle round its socket at the cut, where it is widest.
    pub fn socket_radius(&self) -> Scalar {
        // A taper turns the gap square to the side, so it is wider square to the axis.
        let inner = outline::inner_share(self.profile);
        let gap = self.clearance_mm * (1.0 + (self.lean * inner).powi(2)).sqrt();
        outline::socket_radius(self.profile, self.radius_mm, gap)
    }

    pub fn room(&self) -> Room {
        let reach_mm = self.socket_radius() + self.wall_mm;
        Room {
            reach_mm,
            gap_mm: 2.0 * reach_mm + CLEAR_MM,
        }
    }

    /// Its diameter and length, mm.
    pub fn size_mm(&self, rise_mm: Scalar) -> [Scalar; 2] {
        let length = if self.kind == JointKind::Ball {
            self.ball.top_mm(rise_mm)
        } else {
            self.length_mm
        };
        [2.0 * self.radius_mm, length]
    }

    /// The halves it stands out of the seam into as the parts are pushed together over it.
    pub fn stands_into(&self) -> &'static [usize] {
        match self.kind {
            JointKind::Pins | JointKind::Frustum | JointKind::Ball => &[UPPER],
            JointKind::Dowels | JointKind::Rod => &[LOWER, UPPER],
            _ => &[],
        }
    }

    /// Whether it is let down to a thinner wall, as it cannot be made smaller.
    pub fn is_bought(&self) -> bool {
        matches!(self.kind, JointKind::Magnets | JointKind::Rod)
    }

    /// How deep the socket in one half is for a peg `length_mm` long where the seam rises
    /// `rise_mm`, or how far what stands on the lower half reaches into it.
    pub fn socket_depth(&self, side: usize, length_mm: Scalar, rise_mm: Scalar) -> Scalar {
        match (self.kind, side) {
            (JointKind::Pins | JointKind::Frustum | JointKind::Ball, LOWER) => SINK_MM,
            (JointKind::Pins | JointKind::Frustum, _) => length_mm + self.clearance_mm.max(0.0),
            (JointKind::Ball, _) => self.ball.top_mm(rise_mm) + self.clearance_mm,
            (JointKind::Dowels | JointKind::Rod, _) => length_mm / 2.0 + self.clearance_mm.max(0.0),
            _ => length_mm + self.clearance_mm,
        }
    }

    /// The longest peg the material `depth` into each half takes, or `None` where it is
    /// too short to hold, or would lie clear of one half where the seam rises `rise_mm`.
    pub fn length_for(&self, depth: [Scalar; 2], rise_mm: Scalar) -> Option<Scalar> {
        let room = |side: usize| depth[side] - self.wall_mm - self.socket_depth(side, 0.0, rise_mm);
        let holds = |need: Scalar| room(LOWER).min(room(UPPER)) >= need;
        let length = match self.kind {
            JointKind::Pins | JointKind::Frustum => room(UPPER).min(self.length_mm),
            JointKind::Dowels | JointKind::Rod => {
                (2.0 * room(LOWER).min(room(UPPER))).min(self.length_mm)
            }
            JointKind::Ball => {
                let seated = room(UPPER) >= 0.0 && depth[LOWER] >= SINK_MM + rise_mm + self.wall_mm;
                let top = self.ball.top_mm(rise_mm);
                return (seated && rise_mm < top).then_some(self.length_mm);
            }
            _ => {
                return (holds(self.length_mm) && rise_mm < self.length_mm)
                    .then_some(self.length_mm);
            }
        };
        // A pin sinks past the seam's fall round it.
        let seated = depth[LOWER] >= SINK_MM + rise_mm + self.wall_mm
            && rise_mm < self.socket_depth(UPPER, length, rise_mm);
        let tip = (self.radius_mm - length * self.lean) * outline::inner_share(self.profile);
        let tipped = self.lean <= 0.0 || tip >= LEAST_TIP_MM - LENGTH_MM;
        let held = length >= SHORTEST_SHARE * self.length_mm && tipped;
        (seated && held).then_some(length)
    }

    /// The same half a millimetre narrower; at the least an automatic peg is, once as long as
    /// it is wide, a peg that locates more than it holds; then none.
    pub fn narrower(&self) -> Option<Self> {
        let radius_mm = self.radius_mm - STEP_MM / 2.0;
        if 2.0 * radius_mm >= AUTO_DIAMETER_MM.0 {
            return Some(Self {
                radius_mm,
                length_mm: auto_length(self.kind, 2.0 * radius_mm, self.lean),
                ..*self
            });
        }
        let stubby = 2.0 * self.radius_mm;
        (self.length_mm > stubby).then_some(Self {
            length_mm: stubby,
            ..*self
        })
    }
}

/// How long a peg sized from its face is.
fn auto_length(kind: JointKind, diameter_mm: Scalar, lean: Scalar) -> Scalar {
    if kind != JointKind::Frustum {
        return AUTO_LENGTH * diameter_mm;
    }
    let tallest = if lean > 0.0 {
        (1.0 - AUTO_TIP) * diameter_mm / 2.0 / lean
    } else {
        Scalar::MAX
    };
    (AUTO_HEIGHT * diameter_mm).min(tallest)
}

/// A peg of `kind` as `pegs` sets it, or as the width of the piece of `cells` suggests.
fn peg_for(
    section: &Section,
    cells: &[usize],
    (kind, pegs): (JointKind, &Pegs),
    lean: Scalar,
) -> Fixing {
    let (diameter_mm, length_mm) = if pegs.auto_size {
        let widest = section.widest_mm(cells);
        let (least, most) = AUTO_DIAMETER_MM;
        // `widest` is a radius.
        let diameter = (AUTO_SHARE * 2.0 * widest / STEP_MM).floor() * STEP_MM;
        let diameter = diameter.clamp(least, most);
        (diameter, auto_length(kind, diameter, lean))
    } else {
        (pegs.diameter_mm, pegs.length_mm)
    };
    Fixing {
        profile: pegs.profile,
        turn_rad: pegs.rotation_deg.to_radians(),
        lean,
        radius_mm: diameter_mm / 2.0,
        length_mm,
        ..Fixing::plain(kind)
    }
}

/// How many fixings one piece of the face takes, and their size: as set, or the pegs' as the
/// width of the piece suggests.
pub(crate) fn fixing_for(section: &Section, cells: &[usize], joints: &Joints) -> (usize, Fixing) {
    let kind = joints.kind.unwrap_or(JointKind::Pins);
    let (count, fixing) = match kind {
        JointKind::Magnets => (
            joints.magnets.per_piece,
            Fixing {
                radius_mm: joints.magnets.diameter_mm / 2.0,
                length_mm: joints.magnets.thickness_mm,
                ..Fixing::plain(kind)
            },
        ),
        JointKind::Rod => (
            joints.rod.per_piece,
            Fixing {
                radius_mm: joints.rod.diameter_mm / 2.0,
                length_mm: 2.0 * joints.rod.depth_mm,
                ..Fixing::plain(kind)
            },
        ),
        JointKind::Ball => (
            1,
            Fixing {
                radius_mm: joints.ball.diameter_mm / 2.0,
                ball: BallShape::of(&joints.ball),
                ..Fixing::plain(kind)
            },
        ),
        JointKind::Frustum => {
            let pegs = &joints.frustum.pegs;
            let side = joints.frustum.taper_deg.to_radians().tan();
            let lean = side / outline::inner_share(pegs.profile);
            (pegs.per_piece, peg_for(section, cells, (kind, pegs), lean))
        }
        _ => {
            let pegs = &joints.pegs;
            (pegs.per_piece, peg_for(section, cells, (kind, pegs), 0.0))
        }
    };
    let fixing = Fixing {
        clearance_mm: joints.drawn_mm(),
        ..fixing
    };
    (count as usize, fixing)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_least_automatic_peg_steps_down_once_to_as_long_as_it_is_wide() {
        let least = Fixing {
            radius_mm: AUTO_DIAMETER_MM.0 / 2.0,
            length_mm: AUTO_LENGTH * AUTO_DIAMETER_MM.0,
            ..Fixing::plain(JointKind::Pins)
        };
        let stubby = least.narrower().expect("a 3 mm pin may be 1.5 mm long");
        assert_eq!(
            stubby.size_mm(0.0),
            [1.5, 1.5],
            "as wide as before, as long as wide"
        );
        assert!(stubby.narrower().is_none(), "nothing past the stubby peg");
    }
}
