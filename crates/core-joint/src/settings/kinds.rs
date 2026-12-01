use core_geometry::Scalar;
use serde::{Deserialize, Serialize};

/// What holds the halves together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum JointKind {
    /// Pegs standing on the lower half, into sockets in the upper.
    Pins,
    /// Sockets in both halves, and loose dowels printed beside them.
    Dowels,
    /// Pegs that narrow towards their tips, so the halves find their own place.
    Frustum,
    /// Sockets in both halves for disc magnets.
    Magnets,
    /// Holes in both halves for a length of metal rod, glued in.
    Rod,
    /// A tongue round the lower half's cut face, into a groove in the upper.
    Key,
    /// A rail wider at its top across the lower half's flat cut face, into a groove in the
    /// upper it slides along.
    Dovetail,
    /// A ball standing on the lower half, held in a cup in the upper it turns in.
    Ball,
}

impl JointKind {
    /// Every kind, in the order a picker lists them.
    pub const ALL: [Self; 8] = [
        Self::Dowels,
        Self::Pins,
        Self::Frustum,
        Self::Magnets,
        Self::Rod,
        Self::Key,
        Self::Dovetail,
        Self::Ball,
    ];

    /// Whether one half carries what goes into the other, so the two may change places.
    pub fn is_carried(self) -> bool {
        !matches!(self, Self::Dowels | Self::Magnets | Self::Rod)
    }

    /// Whether it is made of fixings that each stand in a spot of their own.
    pub fn stands_in_spots(self) -> bool {
        !matches!(self, Self::Key | Self::Dovetail)
    }
}

/// The outline a peg is seen to have down its axis; all but the round one keep the halves
/// from turning about a single peg.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Profile {
    #[default]
    Round,
    /// Round with one side cut flat.
    D,
    Hexagon,
    Square,
    Triangle,
}

impl Profile {
    /// Every profile, in the order a picker lists them.
    pub const ALL: [Self; 5] = [
        Self::Round,
        Self::D,
        Self::Hexagon,
        Self::Square,
        Self::Triangle,
    ];
}

/// Pegs, standing on a half as pins or loose as dowels.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Pegs {
    /// Pegs on each separate piece of the cut face.
    pub per_piece: u32,
    /// Sized from the width of each piece of the face, the numbers below set aside.
    pub auto_size: bool,
    /// Of the circle round its outline, mm.
    pub diameter_mm: Scalar,
    pub length_mm: Scalar,
    /// Gap between a peg and its socket, millimetres a side.
    pub clearance_mm: Scalar,
    /// Whether one peg is narrower than the rest, so the halves go together one way only.
    pub keyed: bool,
    pub profile: Profile,
    /// How far the profile is turned about the peg's axis, degrees.
    pub rotation_deg: Scalar,
}

impl Default for Pegs {
    fn default() -> Self {
        Self {
            per_piece: 2,
            auto_size: true,
            diameter_mm: 4.0,
            length_mm: 6.0,
            clearance_mm: 0.1,
            keyed: true,
            profile: Profile::Round,
            rotation_deg: 0.0,
        }
    }
}

/// Pegs that narrow towards their tips.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Frustum {
    /// Its diameter is at the cut, where it is widest.
    pub pegs: Pegs,
    /// How far its sides lean in from upright, degrees.
    pub taper_deg: Scalar,
}

impl Default for Frustum {
    fn default() -> Self {
        Self {
            pegs: Pegs {
                diameter_mm: 6.0,
                profile: Profile::Hexagon,
                ..Pegs::default()
            },
            taper_deg: 10.0,
        }
    }
}

/// Disc magnets, one socket for each in either half.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Magnets {
    pub per_piece: u32,
    pub diameter_mm: Scalar,
    pub thickness_mm: Scalar,
    /// Gap between a magnet and its socket's wall, millimetres a side.
    pub clearance_mm: Scalar,
}

impl Magnets {
    /// The disc magnets sold most, diameter by thickness, mm.
    pub const SOLD_MM: [[Scalar; 2]; 9] = [
        [3.0, 1.0],
        [3.0, 2.0],
        [4.0, 2.0],
        [5.0, 2.0],
        [5.0, 3.0],
        [6.0, 2.0],
        [6.0, 3.0],
        [8.0, 3.0],
        [10.0, 3.0],
    ];
}

impl Default for Magnets {
    fn default() -> Self {
        Self {
            per_piece: 2,
            diameter_mm: 5.0,
            thickness_mm: 2.0,
            clearance_mm: 0.1,
        }
    }
}

/// A metal rod glued into both halves, for a limb too thin for a peg of resin.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Rod {
    pub per_piece: u32,
    pub diameter_mm: Scalar,
    /// How far the rod goes into each half, mm.
    pub depth_mm: Scalar,
    /// Gap for glue round the rod, millimetres a side.
    pub clearance_mm: Scalar,
}

impl Rod {
    /// The rods sold most and a paper clip, by diameter, mm.
    pub const SOLD_MM: [Scalar; 4] = [0.8, 1.0, 1.5, 2.0];
}

impl Default for Rod {
    fn default() -> Self {
        Self {
            per_piece: 1,
            diameter_mm: 1.0,
            depth_mm: 5.0,
            clearance_mm: 0.1,
        }
    }
}

/// A tongue following the edge of the cut face, for a face too thin to take a peg.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Key {
    /// Across the tongue, millimetres; a wall thinner than it takes a narrower one.
    pub width_mm: Scalar,
    /// How far the tongue stands off the cut, millimetres.
    pub height_mm: Scalar,
    /// Gap between the tongue and its groove, millimetres a side.
    pub clearance_mm: Scalar,
}

impl Default for Key {
    fn default() -> Self {
        Self {
            width_mm: 1.2,
            height_mm: 2.0,
            clearance_mm: 0.1,
        }
    }
}

/// A rail across a flat cut face, wider at its top, that the other half slides along.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Dovetail {
    /// Across the rail at the cut, where it is narrowest, mm.
    pub width_mm: Scalar,
    /// How far it stands off the cut, mm.
    pub depth_mm: Scalar,
    /// How far its flanks lean out from upright, degrees.
    pub flank_deg: Scalar,
    /// How far it is turned from the long way of the cut face, degrees.
    pub direction_deg: Scalar,
    /// Gap between the rail and its groove, millimetres a side.
    pub clearance_mm: Scalar,
}

impl Default for Dovetail {
    fn default() -> Self {
        Self {
            width_mm: 4.0,
            depth_mm: 3.0,
            flank_deg: 15.0,
            direction_deg: 0.0,
            clearance_mm: 0.1,
        }
    }
}

/// A ball held in a cup, for a head or an arm that turns.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ball {
    pub diameter_mm: Scalar,
    /// How much of the ball's height the cup holds, percent.
    pub grip_pct: Scalar,
    /// How far the half leans over on the ball, degrees; nought only spins.
    pub swing_deg: Scalar,
    /// Gap between the ball and its cup, millimetres a side.
    pub clearance_mm: Scalar,
}

impl Default for Ball {
    fn default() -> Self {
        Self {
            diameter_mm: 6.0,
            grip_pct: 70.0,
            swing_deg: 15.0,
            clearance_mm: 0.1,
        }
    }
}
