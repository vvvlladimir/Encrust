//! A border's corners evened out: it runs round faces, and a cut along their teeth shows.

use core_geometry::{Bvh, Scalar, Vec3};

/// Each of `points` moved to the middle of the border `half_mm` to either side of it, or as
/// near an arc's end as it stands, and back onto the surface of `bvh`.
pub(super) fn evened(points: &[Vec3], closed: bool, half_mm: Scalar, bvh: &Bvh) -> Vec<Vec3> {
    (evened_off(points, closed, half_mm).into_iter())
        .map(|middle| bvh.closest(middle).map_or(middle, |closest| closest.point))
        .collect()
}

/// [`evened`] left where the middles fall, off the surface: to measure a border, not cut it.
pub(super) fn evened_off(points: &[Vec3], closed: bool, half_mm: Scalar) -> Vec<Vec3> {
    let Some(last) = points.len().checked_sub(1) else {
        return Vec::new();
    };
    let along = Along::of(points, closed);
    (0..points.len())
        .map(|at| {
            let from_ends = along.at_mm[at].min(along.at_mm[last] - along.at_mm[at]);
            let half_mm = if closed {
                half_mm
            } else {
                half_mm.min(from_ends)
            };
            along.middle(at, half_mm).unwrap_or(points[at])
        })
        .collect()
}

/// A run of points by how far along it each lies.
struct Along<'p> {
    points: &'p [Vec3],
    at_mm: Vec<Scalar>,
    /// The way round to the first point again; none for an arc.
    round: Option<Scalar>,
}

impl<'p> Along<'p> {
    fn of(points: &'p [Vec3], closed: bool) -> Self {
        let mut at_mm = vec![0.0; points.len()];
        for at in 1..points.len() {
            at_mm[at] = at_mm[at - 1] + points[at].distance(points[at - 1]);
        }
        let ends = points.last().zip(points.first());
        let closing_mm = ends.map_or(0.0, |(last, first)| last.distance(*first));
        Self {
            round: closed.then(|| at_mm.last().copied().unwrap_or_default() + closing_mm),
            points,
            at_mm,
        }
    }

    /// The middle of what lies `half_mm` to either side of point `at`; none where that is
    /// nothing.
    fn middle(&self, at: usize, half_mm: Scalar) -> Option<Vec3> {
        let (ahead, ahead_mm) = self.reach(at, half_mm, 1);
        let (behind, behind_mm) = self.reach(at, half_mm, self.points.len() - 1);
        let length_mm = ahead_mm + behind_mm;
        (length_mm > 0.0).then(|| (ahead + behind) / length_mm)
    }

    /// The sum of the points along the way out from `at`, each by the length it stands for,
    /// and that length: `half_mm`, or the run's end. `step` is one, or one less than a round.
    fn reach(&self, at: usize, half_mm: Scalar, step: usize) -> (Vec3, Scalar) {
        let count = self.points.len();
        let (mut sum, mut left_mm, mut now) = (Vec3::ZERO, half_mm, at);
        // Once round at most, so a run shorter than it reaches ends too.
        for _ in 0..count {
            let next = (now + step) % count;
            let wraps = if step == 1 { next == 0 } else { now == 0 };
            if left_mm <= 0.0 || (wraps && self.round.is_none()) {
                break;
            }
            let (from, to) = (self.points[now], self.points[next]);
            let length_mm = from.distance(to);
            let taken_mm = length_mm.min(left_mm);
            let end = from + (to - from) * (taken_mm / length_mm.max(Scalar::MIN_POSITIVE));
            sum += (from + end) / 2.0 * taken_mm;
            left_mm -= taken_mm;
            now = next;
        }
        (sum, half_mm - left_mm.max(0.0))
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::cuboid;

    use super::*;

    /// The top of a wide box, and a saw along x over it, a tooth a step of `tooth_mm`.
    fn saw(tooth_mm: Scalar) -> (Bvh, Vec<Vec3>) {
        let body = cuboid(Vec3::ZERO, Vec3::new(40.0, 10.0, 10.0));
        let points = (0..=80).map(|step| {
            let y = if step % 2 == 0 { 5.0 } else { 5.0 + tooth_mm };
            Vec3::new(step as Scalar * 0.5, y, 10.0)
        });
        (Bvh::build(&body), points.collect())
    }

    #[test]
    fn a_saw_comes_out_straight_and_an_arc_keeps_its_ends() {
        let (bvh, points) = saw(0.5);
        let even = evened(&points, false, 2.0, &bvh);

        assert_eq!(
            (even[0], even[80]),
            (points[0], points[80]),
            "the ends stay"
        );
        for point in &even[8..73] {
            let off_mm = (point.y - 5.25).abs();
            assert!(off_mm < 0.07, "the middle of the teeth, 5.25; off {off_mm}");
            assert!((point.z - 10.0).abs() < 1e-4, "on the top, got {point}");
        }
    }

    #[test]
    fn a_closed_loop_is_evened_across_where_it_starts() {
        let body = cuboid(Vec3::ZERO, Vec3::new(40.0, 40.0, 10.0));
        let round: Vec<Vec3> = (core_geometry::turns(64).enumerate())
            .map(|(at, turn)| {
                let radius = if at % 2 == 0 { 10.0 } else { 11.0 };
                Vec3::new(20.0 + turn.x * radius, 20.0 + turn.y * radius, 10.0)
            })
            .collect();
        for point in evened(&round, true, 3.0, &Bvh::build(&body)) {
            let radius = point.distance(Vec3::new(20.0, 20.0, 10.0));
            assert!(
                (radius - 10.35).abs() < 0.2,
                "between 10 and 11, less the bow of 3 mm to a side; got {radius}"
            );
        }
    }
}
