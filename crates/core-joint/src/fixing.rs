use core_geometry::Scalar;

use crate::section::Section;
use crate::settings::{JointKind, Joints};
use crate::spots::Room;

/// Least resin a socket keeps round it and under its floor, mm.
pub(crate) const WALL_MM: Scalar = 0.8;
/// What a magnet, which cannot be made smaller, is let down to where 0.8 mm leaves no room.
pub(crate) const THIN_WALL_MM: Scalar = 0.4;
/// Socket depth past the peg's end, mm, where spare glue goes.
pub(crate) const GLUE_MM: Scalar = 0.2;
/// How far a pin reaches back into its half, so the two are one solid, mm.
pub(crate) const SINK_MM: Scalar = 0.1;
/// How far a socket's cutter starts outside its half and a pillar runs on into the far
/// wall, mm, so neither ends on a face the boolean would have to split hairs over.
pub(crate) const CLEAR_MM: Scalar = 0.5;

/// An automatic peg's diameter as a share of the widest circle its piece of the face
/// holds, and the bounds it is kept within, mm; its length is half as much again.
pub(crate) const AUTO_SHARE: Scalar = 0.5;
pub(crate) const AUTO_DIAMETER_MM: (Scalar, Scalar) = (1.5, 6.0);
pub(crate) const AUTO_LENGTH: Scalar = 1.5;
/// What an automatic peg's diameter is rounded to, and shrunk by where none fits, mm.
pub(crate) const STEP_MM: Scalar = 0.5;

/// A peg shortened to fit keeps at least this share of its length, or the spot is refused.
pub(crate) const SHORTEST_SHARE: Scalar = 0.5;
/// A peg this much shorter than asked, mm, is as asked: rounding of its depth.
pub(crate) const LENGTH_MM: Scalar = 0.01;

/// The two halves' sides, into the lower one and into the upper.
pub(crate) const LOWER: usize = 0;
pub(crate) const UPPER: usize = 1;

/// One kind of fixing, as far as placing it goes: how wide its socket is and how deep each
/// half needs to be for a peg of some length.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Fixing {
    pub kind: JointKind,
    pub radius_mm: Scalar,
    pub length_mm: Scalar,
    pub clearance_mm: Scalar,
    /// Least resin kept round its socket and under its floor.
    pub wall_mm: Scalar,
}

impl Fixing {
    pub fn socket_radius(&self) -> Scalar {
        self.radius_mm + self.clearance_mm
    }

    pub fn room(&self) -> Room {
        let reach_mm = self.socket_radius() + self.wall_mm;
        Room {
            reach_mm,
            gap_mm: 2.0 * reach_mm + CLEAR_MM,
        }
    }

    /// How deep the socket in one half is for a peg `length_mm` long, or how far the pin
    /// reaches into the lower half.
    pub fn socket_depth(&self, side: usize, length_mm: Scalar) -> Scalar {
        match (self.kind, side) {
            (JointKind::Pins, LOWER) => SINK_MM,
            (JointKind::Pins, _) => length_mm + self.clearance_mm + GLUE_MM,
            (JointKind::Dowels, _) => length_mm / 2.0 + self.clearance_mm + GLUE_MM,
            _ => length_mm + self.clearance_mm,
        }
    }

    /// The longest peg the material `depth` into each half takes, or `None` where it is
    /// too short to hold, or would lie clear of one half where the seam rises `rise_mm`.
    pub fn length_for(&self, depth: [Scalar; 2], rise_mm: Scalar) -> Option<Scalar> {
        let room = |side: usize| depth[side] - self.wall_mm - self.socket_depth(side, 0.0);
        let length = match self.kind {
            JointKind::Pins => room(UPPER).min(self.length_mm),
            JointKind::Dowels => (2.0 * room(LOWER).min(room(UPPER))).min(self.length_mm),
            _ => {
                let holds = room(LOWER).min(room(UPPER)) >= self.length_mm;
                return (holds && rise_mm < self.length_mm).then_some(self.length_mm);
            }
        };
        // A pin sinks past the seam's fall round it.
        let seated = depth[LOWER] >= SINK_MM + rise_mm + self.wall_mm
            && rise_mm < self.socket_depth(UPPER, length);
        (seated && length >= SHORTEST_SHARE * self.length_mm).then_some(length)
    }
}

/// How many fixings one piece of the face takes, and their size: the magnet's, the pegs'
/// as set, or the pegs' as the width of the piece suggests.
pub(crate) fn fixing_for(section: &Section, cells: &[usize], joints: &Joints) -> (usize, Fixing) {
    let (pegs, magnets) = (joints.pegs, joints.magnets);
    let kind = joints.kind.unwrap_or(JointKind::Pins);
    if kind == JointKind::Magnets {
        let fixing = Fixing {
            kind,
            radius_mm: magnets.diameter_mm / 2.0,
            length_mm: magnets.thickness_mm,
            clearance_mm: magnets.clearance_mm,
            wall_mm: WALL_MM,
        };
        return (magnets.per_piece as usize, fixing);
    }
    let (diameter_mm, length_mm) = if pegs.auto_size {
        let widest = section.widest_mm(cells);
        let (least, most) = AUTO_DIAMETER_MM;
        // `widest` is a radius.
        let diameter = (AUTO_SHARE * 2.0 * widest / STEP_MM).floor() * STEP_MM;
        let diameter = diameter.clamp(least, most);
        (diameter, AUTO_LENGTH * diameter)
    } else {
        (pegs.diameter_mm, pegs.length_mm)
    };
    let fixing = Fixing {
        kind,
        radius_mm: diameter_mm / 2.0,
        length_mm,
        clearance_mm: pegs.clearance_mm,
        wall_mm: WALL_MM,
    };
    (pegs.per_piece as usize, fixing)
}
