//! A model's cuts carried onto a surface an edit remade (ADR 0486, 0487).

use core_geometry::{Bvh, Mat3, Mat4, Mesh, Scalar, Transform, Vec3, smallest_scale};

use super::ModelHollow;
use crate::{Channel, DrainHole, HoleKind, lift_for, turn_in_model};

/// The move an edit pressed into a model's own space, with what a cut's sizes and turns need.
struct Carry {
    matrix: Mat4,
    linear: Mat3,
    /// The inverse of `linear`, `None` for a carry scaled flat.
    back: Option<Mat3>,
    /// Widths were divided by the least scale on the way in (`blocker_at`, `drain_at`).
    least: Scalar,
}

impl Carry {
    fn of(carry: Transform) -> Self {
        let linear = carry.linear();
        Self {
            matrix: carry.to_matrix(),
            linear,
            back: carry.inverse_matrix().map(Mat3::from_mat4),
            least: smallest_scale(linear),
        }
    }

    /// A polygon's turn about `axis` as carried: its first corner's, which the carry moves.
    fn turned(&self, axis: Vec3, turn_deg: Scalar) -> Scalar {
        (self.back).map_or(turn_deg, |back| turn_in_model(axis, turn_deg, back))
    }

    /// `hole` carried onto `mesh`, lifted off it again unless its lift is its supports'.
    fn drain(&self, hole: &DrainHole, (mesh, bvh): (&Mesh, &Bvh)) -> DrainHole {
        let at = self.matrix.transform_point3(hole.at);
        let along = self.linear * hole.axis.normalize_or_zero();
        let axis = along.try_normalize().unwrap_or(hole.axis);
        let diameter_mm = hole.diameter_mm * self.least;
        let depth_mm = hole.depth_mm * along.length();
        // A support hole's lift was measured on the supports, which `mesh` is not.
        let lift_mm = match hole.kind {
            HoleKind::Support => hole.lift_mm * along.length(),
            _ => lift_for(mesh, bvh, at, axis, diameter_mm, depth_mm),
        };
        DrainHole {
            at,
            axis,
            diameter_mm,
            depth_mm,
            lift_mm,
            turn_deg: self.turned(axis, hole.turn_deg),
            ..*hole
        }
    }

    fn channel(&self, channel: &Channel) -> Channel {
        let points: Vec<Vec3> = (channel.points.iter())
            .map(|point| self.matrix.transform_point3(*point))
            .collect();
        let along = points.get(1).zip(points.first()).map(|(b, a)| *b - *a);
        Channel {
            turn_deg: along.map_or(channel.turn_deg, |along| {
                self.turned(along, channel.turn_deg)
            }),
            points,
            diameter_mm: channel.diameter_mm * self.least,
            ..*channel
        }
    }
}

impl ModelHollow {
    /// These blockers, holes and channels carried onto `mesh`: the model's surface remade
    /// with `carry` pressed into it. Solid, for a shell to be kept or cut again under it.
    #[must_use]
    pub fn carried_onto(&self, mesh: &Mesh, bvh: &Bvh, carry: Transform) -> Self {
        let carry = Carry::of(carry);
        Self::restored(
            (self.blockers.iter())
                .map(|blocker| blocker.carried(carry.matrix, carry.least))
                .collect(),
            (self.drains.iter())
                .map(|hole| carry.drain(hole, (mesh, bvh)))
                .collect(),
            (self.channels.iter())
                .map(|channel| carry.channel(channel))
                .collect(),
        )
    }

    /// The blockers, holes and channels of every one of `hollows`, gathered on one solid model.
    #[must_use]
    pub fn gathered(hollows: &[Self]) -> Self {
        Self::restored(
            hollows.iter().flat_map(Self::blockers).copied().collect(),
            hollows.iter().flat_map(Self::drains).copied().collect(),
            hollows.iter().flat_map(Self::channels).cloned().collect(),
        )
    }
}
