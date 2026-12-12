use core_geometry::{Aabb, Scalar, Vec3};

use crate::drain::{DrainHole, MOUTH_LIFT_MM, body_of};
use crate::drilled::meets;

/// For each of `wanted`, the index among `laid` of the same hole whose plug, cut for a wall of
/// `wall_mm`, still holds: the earlier holes reaching it are the same, so it would cut the same.
pub fn plugs_kept(
    laid: &[DrainHole],
    wanted: &[DrainHole],
    wall_mm: Option<Scalar>,
) -> Vec<Option<usize>> {
    let (laid_reach, wanted_reach) = (reach_of(laid, wall_mm), reach_of(wanted, wall_mm));
    (wanted.iter().enumerate())
        .map(|(index, hole)| {
            let before = laid.iter().position(|old| old == hole)?;
            let now = reaching(wanted, &wanted_reach, index);
            (now == reaching(laid, &laid_reach, before)).then_some(before)
        })
        .collect()
}

/// The box each of `holes` cuts, grown by as far as a plug of `wall_mm` reaches past it.
fn reach_of(holes: &[DrainHole], wall_mm: Option<Scalar>) -> Vec<Option<Aabb>> {
    let past = Vec3::splat(wall_mm.unwrap_or(0.0).max(0.0) + MOUTH_LIFT_MM);
    (holes.iter())
        .map(|hole| {
            let bounds = body_of(hole)?.aabb()?;
            Some(Aabb::new(bounds.mins - past, bounds.maxs + past))
        })
        .collect()
}

/// The holes before `index` whose cut meets the reach of the plug of hole `index`, in order.
fn reaching<'a>(
    holes: &'a [DrainHole],
    reach: &[Option<Aabb>],
    index: usize,
) -> Vec<&'a DrainHole> {
    let Some(own) = reach[index] else {
        return Vec::new();
    };
    (0..index)
        .filter(|&earlier| reach[earlier].is_some_and(|other| meets(&own, &other)))
        .map(|earlier| &holes[earlier])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drain::{HoleKind, HoleShape};

    /// A 4 mm hole drilled 6 mm down into the top at `(x, y)`.
    fn hole_at(x: Scalar, y: Scalar) -> DrainHole {
        DrainHole {
            at: Vec3::new(x, y, 10.0),
            axis: Vec3::NEG_Z,
            diameter_mm: 4.0,
            depth_mm: 6.0,
            taper: 1.0,
            lift_mm: 0.0,
            shape: HoleShape::Round,
            turn_deg: 0.0,
            kind: HoleKind::Drain,
        }
    }

    #[test]
    fn a_hole_added_far_off_keeps_every_plug_laid() {
        let laid = [hole_at(0.0, 0.0), hole_at(30.0, 0.0)];
        let wanted = [laid[0], laid[1], hole_at(60.0, 0.0)];
        assert_eq!(
            plugs_kept(&laid, &wanted, Some(2.0)),
            vec![Some(0), Some(1), None]
        );
    }

    #[test]
    fn a_hole_taken_away_keeps_the_plugs_it_never_reached() {
        let laid = [hole_at(0.0, 0.0), hole_at(30.0, 0.0), hole_at(60.0, 0.0)];
        let wanted = [laid[0], laid[2]];
        assert_eq!(
            plugs_kept(&laid, &wanted, Some(2.0)),
            vec![Some(0), Some(2)]
        );
    }

    #[test]
    fn a_plug_an_earlier_hole_now_reaches_is_cut_again() {
        let laid = [hole_at(30.0, 0.0)];
        let wanted = [hole_at(32.0, 0.0), laid[0]];
        assert_eq!(plugs_kept(&laid, &wanted, Some(2.0)), vec![None, None]);
    }

    #[test]
    fn a_hole_moved_is_cut_again() {
        let laid = [hole_at(0.0, 0.0)];
        assert_eq!(plugs_kept(&laid, &[hole_at(1.0, 0.0)], None), vec![None]);
    }
}
