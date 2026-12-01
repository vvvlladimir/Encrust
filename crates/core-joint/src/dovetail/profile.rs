//! A rail and its groove seen along them.

use core_geometry::{Mesh, Scalar, Vec2, Vec3, extrude, triangulate};

use super::ROOT_MM;
use crate::fixing::{CLEAR_MM, WALL_MM};
use crate::settings::{Dovetail, Joints};

/// A rail's sizes, as drawn.
#[derive(Debug, Clone, Copy)]
pub(super) struct Rail {
    /// Across it at the cut, where it is narrowest.
    pub width_mm: Scalar,
    pub depth_mm: Scalar,
    /// How far each flank leans out for a millimetre off the cut.
    lean: Scalar,
    /// The gap square to a flank, and across at one height.
    clearance_mm: Scalar,
    gap_mm: Scalar,
    glue_mm: Scalar,
}

impl Rail {
    pub fn of(dovetail: &Dovetail, joints: &Joints) -> Self {
        let flank = dovetail.flank_deg.to_radians();
        let clearance_mm = joints.drawn_mm();
        Self {
            width_mm: dovetail.width_mm,
            depth_mm: dovetail.depth_mm,
            lean: flank.tan(),
            clearance_mm,
            gap_mm: clearance_mm / flank.cos(),
            glue_mm: joints.glue_mm,
        }
    }

    pub fn at_depth(self, depth_mm: Scalar) -> Self {
        Self { depth_mm, ..self }
    }

    /// Across its top, where it is widest.
    pub fn top_mm(&self) -> Scalar {
        self.width_mm + 2.0 * self.depth_mm * self.lean
    }

    /// How deep its groove goes into the other half.
    pub fn groove_mm(&self) -> Scalar {
        self.depth_mm + self.clearance_mm.max(0.0) + self.glue_mm
    }

    /// Half the width its groove and the wall either side of it take.
    pub fn half_mm(&self) -> Scalar {
        self.groove_half(self.groove_mm()) + WALL_MM
    }

    fn groove_half(&self, over_mm: Scalar) -> Scalar {
        self.width_mm / 2.0 + self.gap_mm + over_mm * self.lean
    }

    /// The rail with its root in its half; with a block of resin round the root where the
    /// half is a hollow shell.
    pub fn tail(&self, hollow: bool) -> Vec<Vec2> {
        let (foot, top) = (self.width_mm / 2.0, self.top_mm() / 2.0);
        let head = [
            Vec2::new(foot, 0.0),
            Vec2::new(top, self.depth_mm),
            Vec2::new(-top, self.depth_mm),
            Vec2::new(-foot, 0.0),
        ];
        let half = self.half_mm();
        let root = if hollow {
            vec![
                Vec2::new(-half, 0.0),
                Vec2::new(-half, -self.depth_mm),
                Vec2::new(half, -self.depth_mm),
                Vec2::new(half, 0.0),
            ]
        } else {
            vec![Vec2::new(-foot, -ROOT_MM), Vec2::new(foot, -ROOT_MM)]
        };
        root.into_iter().chain(head).collect()
    }

    /// The groove, started outside its half.
    pub fn groove(&self) -> Vec<Vec2> {
        let (mouth, deep) = (self.groove_half(0.0), self.groove_mm());
        let floor = self.groove_half(deep);
        vec![
            Vec2::new(-mouth, -CLEAR_MM),
            Vec2::new(mouth, -CLEAR_MM),
            Vec2::new(mouth, 0.0),
            Vec2::new(floor, deep),
            Vec2::new(-floor, deep),
            Vec2::new(-mouth, 0.0),
        ]
    }

    /// The block of resin that carries the groove in a hollow shell.
    pub fn block(&self) -> Vec<Vec2> {
        let (half, top) = (self.half_mm(), self.groove_mm() + WALL_MM);
        vec![
            Vec2::new(-half, 0.0),
            Vec2::new(half, 0.0),
            Vec2::new(half, top),
            Vec2::new(-half, top),
        ]
    }
}

/// A bar of `outline`, anticlockwise seen from its far end, `lift` placing a point of it at a
/// distance along, from the first of `ends` to the second.
pub(super) fn bar(
    outline: &[Vec2],
    lift: impl Fn(Vec2, Scalar) -> Vec3,
    (from_mm, to_mm): (Scalar, Scalar),
) -> Mesh {
    let ring: Vec<u32> = (0..outline.len() as u32).collect();
    let cap = triangulate(&ring, &[], outline);
    let count = outline.len();
    extrude(
        outline,
        &cap,
        lift,
        &vec![from_mm; count],
        &vec![to_mm; count],
    )
}
