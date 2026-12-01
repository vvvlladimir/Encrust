//! A line as the pieces it is drawn as, and which step between its points each is of.

use core_geometry::Vec3;

/// The pieces of `run`, round to its first point where `closed`.
pub fn pieces(run: &[Vec3], closed: bool) -> impl Iterator<Item = [Vec3; 2]> + '_ {
    let last = run.last().zip(run.first()).filter(|_| closed);
    (run.windows(2).map(|pair| [pair[0], pair[1]])).chain(last.map(|(last, first)| [*last, *first]))
}

/// Where among `points` one put down on piece `piece` of `run`, the line through them, goes.
pub fn place_on(points: &[Vec3], run: &[Vec3], piece: usize) -> usize {
    let nearest = |point: &Vec3| {
        let off = |at: usize| run[at].distance_squared(*point);
        (0..run.len()).min_by(|a, b| off(*a).total_cmp(&off(*b)))
    };
    let passed = points.iter().filter(|point| nearest(point) <= Some(piece));
    passed.count().max(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_goes_into_the_step_its_piece_is_of() {
        let at = |x: f32, y: f32| Vec3::new(x, y, 0.0);
        let points = [at(0.0, 0.0), at(4.0, 0.0), at(4.0, 4.0)];
        // Walked: a point half way along each step, the closing one's among them.
        let run = [
            points[0],
            at(2.0, 0.0),
            points[1],
            at(4.0, 2.0),
            points[2],
            at(2.0, 2.0),
        ];
        let placed: Vec<usize> = (0..pieces(&run, true).count())
            .map(|piece| place_on(&points, &run, piece))
            .collect();
        assert_eq!(placed, [1, 1, 2, 2, 3, 3]);
        assert_eq!(
            pieces(&run, false).count(),
            5,
            "an open line has no closing piece"
        );
    }
}
