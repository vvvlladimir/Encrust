//! Measures of a line of points in space, open or closed into a loop.

use crate::{Scalar, Vec3};

/// The length along `points`, the chord back to the first counted where `closed`, mm.
pub fn polyline_length_mm(points: &[Vec3], closed: bool) -> Scalar {
    let open: Scalar = points
        .windows(2)
        .map(|pair| pair[0].distance(pair[1]))
        .sum();
    match (closed, points.first(), points.last()) {
        (true, Some(first), Some(last)) => open + last.distance(*first),
        _ => open,
    }
}

/// The vector area of `points` closed into a loop about their mean: its length the area,
/// mm², its way the normal the loop turns anticlockwise about.
pub fn loop_vector_area(points: &[Vec3]) -> Vec3 {
    if points.is_empty() {
        return Vec3::ZERO;
    }
    let middle = points.iter().sum::<Vec3>() / points.len() as Scalar;
    let next = points.iter().cycle().skip(1);
    let twice: Vec3 = (points.iter().zip(next))
        .map(|(a, b)| (*a - middle).cross(*b - middle))
        .sum();
    twice / 2.0
}

/// `points` kept at least `step_mm` apart from the one kept before; a loop's last dropped
/// where it comes back within a step of its first, an open line's own last always kept.
pub fn spaced_along(points: &[Vec3], step_mm: Scalar, closed: bool) -> Vec<Vec3> {
    let mut kept: Vec<Vec3> = Vec::new();
    for point in points {
        if kept
            .last()
            .is_none_or(|last| last.distance(*point) >= step_mm)
        {
            kept.push(*point);
        }
    }
    let near_start = |last: &Vec3| kept.len() > 3 && kept[0].distance(*last) < step_mm;
    if closed && kept.last().is_some_and(near_start) {
        kept.pop();
    }
    if let Some(end) = points
        .last()
        .filter(|end| !closed && kept.last() != Some(end))
    {
        kept.push(*end);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unit_square() -> [Vec3; 4] {
        [Vec3::ZERO, Vec3::X, Vec3::X + Vec3::Y, Vec3::Y]
    }

    #[test]
    fn a_unit_square_is_four_round_and_three_along() {
        let square = unit_square();
        assert!(
            (polyline_length_mm(&square, true) - 4.0).abs() < 1e-6,
            "4 mm round"
        );
        assert!(
            (polyline_length_mm(&square, false) - 3.0).abs() < 1e-6,
            "3 mm along"
        );
    }

    #[test]
    fn an_anticlockwise_unit_square_faces_up_with_its_area() {
        let area = loop_vector_area(&unit_square());
        assert!((area - Vec3::Z).length() < 1e-6, "+Z of 1 mm², got {area}");
    }

    #[test]
    fn an_open_line_keeps_its_end_and_a_loop_drops_a_last_beside_its_first() {
        let line: Vec<Vec3> = (0..=10).map(|at| Vec3::X * (at as Scalar * 0.1)).collect();
        let kept = spaced_along(&line, 0.3, false);
        assert_eq!(kept.last(), line.last(), "the line's end");
        let mut ring: Vec<Vec3> = unit_square().to_vec();
        ring.push(Vec3::new(0.0, 0.1, 0.0));
        assert_eq!(
            spaced_along(&ring, 0.5, true).len(),
            4,
            "the point beside the first"
        );
    }
}
