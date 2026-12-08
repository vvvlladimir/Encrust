//! The ball of a ball joint, its cup, and the room the half needs to lean over on it; see
//! `docs/design/joints.md`, "The ball".

use core_geometry::{Mesh, Scalar, revolve};

use crate::fixing::{CLEAR_MM, Fixing, SINK_MM};
use crate::outline;
use crate::settings::Ball;
use crate::shapes::Stand;

/// How far off the cup's lip the neck stays with the half leant right over, and the widest a
/// neck is, as angles from the ball's axis.
const NECK_CLEAR_RAD: Scalar = 0.087;
const WIDEST_NECK_RAD: Scalar = 0.785;

/// How near the ball's top its last ring is, as an angle.
const TOP_RAD: Scalar = 0.02;

/// A ball of the size asked as it stands over the cut.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct BallShape {
    radius_mm: Scalar,
    /// From the ball's middle down to the cup's lip.
    under_mm: Scalar,
    swing_rad: Scalar,
}

impl BallShape {
    pub fn of(ball: &Ball) -> Self {
        let radius_mm = ball.diameter_mm / 2.0;
        Self {
            radius_mm,
            under_mm: (2.0 * ball.grip_pct / 100.0 - 1.0) * radius_mm,
            swing_rad: ball.swing_deg.to_radians(),
        }
    }

    /// Whether the half leans over rather than only spins.
    pub fn leans(&self) -> bool {
        self.swing_rad > 0.0
    }

    /// The ball's radius where its cup's lip runs round it.
    fn lip_mm(&self) -> Scalar {
        (self.radius_mm.powi(2) - self.under_mm.powi(2)).sqrt()
    }

    /// The ball's middle over the cut, where the cut rises `rise_mm` within reach of it: as
    /// high as leaves the lip clear of the cut with the half leant right over.
    fn middle_mm(&self, rise_mm: Scalar) -> Scalar {
        let rise_mm = if self.leans() { rise_mm } else { 0.0 };
        self.under_mm + self.lip_mm() * self.swing_rad.tan() + rise_mm
    }

    /// The ball's top over the cut.
    pub fn top_mm(&self, rise_mm: Scalar) -> Scalar {
        self.middle_mm(rise_mm) + self.radius_mm
    }

    fn neck_mm(&self) -> Scalar {
        let lip = std::f32::consts::FRAC_PI_2 - (self.under_mm / self.radius_mm).asin();
        let widest = lip - self.swing_rad - NECK_CLEAR_RAD;
        self.radius_mm * widest.min(WIDEST_NECK_RAD).sin()
    }

    /// The ball on its neck, sunk into the half that carries it.
    pub fn ball(&self, stand: Stand, rise_mm: Scalar) -> Mesh {
        let (middle, neck) = (self.middle_mm(rise_mm), self.neck_mm());
        let sink = SINK_MM + rise_mm;
        let met = middle - (self.radius_mm.powi(2) - neck.powi(2)).sqrt();
        let start = met.max(-sink);
        let mut rings = Vec::new();
        if start > -sink {
            rings.push((-sink, neck));
        }
        let from = ((start - middle) / self.radius_mm).asin();
        rings.extend(round(self.radius_mm, middle, from));
        revolve(
            stand.at,
            stand.normal,
            &rings,
            &outline::round(self.radius_mm),
        )
    }

    /// What the cup takes out of the other half, with the wedge out to `out_mm` that lets it
    /// lean over.
    pub fn cup(&self, stand: Stand, peg: &Fixing, rise_mm: Scalar, out_mm: Scalar) -> Mesh {
        let radius = self.radius_mm + peg.clearance_mm;
        let middle = self.middle_mm(rise_mm);
        let lip_at = middle - self.under_mm;
        let lip = (radius.powi(2) - self.under_mm.powi(2)).sqrt();
        let clear = CLEAR_MM + rise_mm;
        let mut rings = Vec::new();
        if self.leans() {
            let out = out_mm.max(lip + CLEAR_MM);
            let rises = (out - lip) * self.swing_rad.tan();
            rings.extend([(-clear, out), (lip_at + rises, out)]);
        } else {
            rings.push((-clear, lip));
        }
        rings.extend(round(radius, middle, (-self.under_mm / radius).asin()));
        let widest = if self.leans() {
            out_mm.max(radius)
        } else {
            radius
        };
        revolve(stand.at, stand.normal, &rings, &outline::round(widest))
    }
}

/// The rings of a ball about `middle_mm` along its axis, from latitude `from_rad` to its top.
fn round(radius: Scalar, middle_mm: Scalar, from_rad: Scalar) -> Vec<(Scalar, Scalar)> {
    let to_rad = std::f32::consts::FRAC_PI_2 - TOP_RAD;
    let turn = std::f32::consts::TAU / outline::sides(radius) as Scalar;
    let bands = ((to_rad - from_rad) / turn).ceil().max(1.0) as usize;
    (0..=bands)
        .map(|band| {
            let latitude = from_rad + (to_rad - from_rad) * band as Scalar / bands as Scalar;
            let (sin, cos) = latitude.sin_cos();
            (middle_mm + radius * sin, radius * cos)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use core_geometry::{Vec3, diagnose, signed_volume};

    use super::*;
    use crate::settings::JointKind;

    const STAND: Stand = Stand {
        at: Vec3::ZERO,
        normal: Vec3::Z,
    };

    fn shape(swing_deg: Scalar, grip_pct: Scalar) -> BallShape {
        BallShape::of(&Ball {
            diameter_mm: 6.0,
            grip_pct,
            swing_deg,
            ..Ball::default()
        })
    }

    fn peg() -> Fixing {
        Fixing {
            clearance_mm: 0.1,
            ..Fixing::plain(JointKind::Ball)
        }
    }

    #[test]
    fn a_ball_and_its_cup_close_at_every_grip_and_swing() {
        for swing in [0.0, 1.0, 15.0, 30.0] {
            for grip in [52.0, 60.0, 75.0] {
                let shape = shape(swing, grip);
                for mesh in [
                    shape.ball(STAND, 0.0),
                    shape.ball(STAND, 0.4),
                    shape.cup(STAND, &peg(), 0.0, 20.0),
                ] {
                    let report = diagnose(&mesh);
                    assert_eq!(report.boundary_edges, 0, "{swing} {grip}: {report:?}");
                    assert!(signed_volume(&mesh) > 0.0, "{swing} {grip}");
                }
            }
        }
    }

    #[test]
    fn a_cup_that_only_spins_holds_the_share_of_the_ball_asked() {
        let shape = shape(0.0, 60.0);
        // 60 % of 6 mm stands over the cut: a cap of pi h2 (3r - h) / 3 with h 3.6, r 3.
        let expected = std::f32::consts::PI * 3.6 * 3.6 * (9.0 - 3.6) / 3.0;
        let mesh = shape.ball(STAND, 0.0);
        let sunk = signed_volume(&mesh) - expected;
        assert!(
            (0.0..0.06 * expected).contains(&sunk),
            "the cap is {expected} mm3 and its 0.1 mm of root, got {sunk} over"
        );
        assert!((shape.top_mm(0.0) - 3.6).abs() < 1e-4);
    }

    #[test]
    fn a_lip_leant_right_over_stays_off_the_cut_and_the_neck() {
        for swing in [5.0, 15.0, 30.0] {
            let shape = shape(swing, 60.0);
            let (middle, lip) = (shape.middle_mm(0.0), shape.lip_mm());
            let (sin, cos) = shape.swing_rad.sin_cos();
            // The lip's lowest point, turned about the ball's middle.
            let down = middle - shape.under_mm * cos - lip * sin;
            assert!(down >= -1e-4, "{swing}: the lip comes {down} mm to the cut");
            let toward = (shape.lip_mm() / shape.under_mm).atan() - shape.swing_rad;
            let neck = (shape.neck_mm() / shape.radius_mm).asin();
            assert!(
                neck < toward,
                "{swing}: the neck is {neck}, the lip {toward}"
            );
        }
    }
}
