//! A flat ring of points: its winding and what it encloses.

use crate::{Scalar, Vec2};

/// Twice the signed area a ring of points encloses, positive where it runs anticlockwise.
pub fn ring_area<I>(ring: I) -> Scalar
where
    I: IntoIterator<Item = Vec2>,
    I::IntoIter: Clone,
{
    let points = ring.into_iter();
    points
        .clone()
        .zip(points.cycle().skip(1))
        .map(|(a, b)| a.perp_dot(b))
        .sum()
}

/// Whether a ring of points encloses `point`, by the crossing number.
pub fn ring_contains<I>(ring: I, point: Vec2) -> bool
where
    I: IntoIterator<Item = Vec2>,
    I::IntoIter: Clone,
{
    let points = ring.into_iter();
    (points.clone().zip(points.cycle().skip(1)))
        .filter(|(a, b)| crosses_ray(*a, *b, point))
        .count()
        % 2
        == 1
}

/// Whether the side `a`–`b` crosses the ray from `point` toward +x.
fn crosses_ray(a: Vec2, b: Vec2, point: Vec2) -> bool {
    (a.y > point.y) != (b.y > point.y)
        && point.x < (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x
}

/// A ring with its sides kept in bands across y, so whether it holds a point asks only the
/// sides crossing that point's band, not every side.
pub(crate) struct BandedRing {
    ring: Vec<Vec2>,
    low_y: Scalar,
    band_mm: Scalar,
    bands: Vec<Vec<u32>>,
}

impl BandedRing {
    /// `ring` in about as many bands as it has sides.
    pub fn of(ring: Vec<Vec2>) -> Self {
        let count = ring.len();
        let (low_y, high_y) = (ring.iter()).fold((Scalar::MAX, Scalar::MIN), |(low, high), at| {
            (low.min(at.y), high.max(at.y))
        });
        let mut banded = Self {
            band_mm: ((high_y - low_y) / count.max(1) as Scalar).max(Scalar::MIN_POSITIVE),
            low_y,
            bands: vec![Vec::new(); count.max(1)],
            ring,
        };
        for side in 0..count {
            let (a, b) = banded.side(side);
            let (first, last) = (banded.band_of(a.y.min(b.y)), banded.band_of(a.y.max(b.y)));
            for band in &mut banded.bands[first..=last] {
                band.push(side as u32);
            }
        }
        banded
    }

    /// Whether the ring encloses `point`, by the crossing number.
    pub fn contains(&self, point: Vec2) -> bool {
        (self.bands[self.band_of(point.y)].iter())
            .filter(|side| {
                let (a, b) = self.side(**side as usize);
                crosses_ray(a, b, point)
            })
            .count()
            % 2
            == 1
    }

    fn side(&self, at: usize) -> (Vec2, Vec2) {
        (self.ring[at], self.ring[(at + 1) % self.ring.len()])
    }

    /// The band `y` falls in, those past either end in the last band that end.
    fn band_of(&self, y: Scalar) -> usize {
        let band = ((y - self.low_y) / self.band_mm).floor().max(0.0) as usize;
        band.min(self.bands.len() - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: [Vec2; 4] = [
        Vec2::new(0.0, 0.0),
        Vec2::new(2.0, 0.0),
        Vec2::new(2.0, 2.0),
        Vec2::new(0.0, 2.0),
    ];

    #[test]
    fn a_square_run_anticlockwise_has_twice_its_area_and_reversed_the_negative() {
        assert!(
            (ring_area(SQUARE) - 8.0).abs() < 1e-6,
            "a 2 mm square is 4 mm², twice 8"
        );
        assert!((ring_area(SQUARE.into_iter().rev()) + 8.0).abs() < 1e-6);
    }

    #[test]
    fn a_square_holds_its_middle_and_not_a_point_beside_it() {
        assert!(ring_contains(SQUARE, Vec2::ONE));
        assert!(!ring_contains(SQUARE, Vec2::new(3.0, 1.0)));
    }

    #[test]
    fn a_banded_ring_holds_what_the_ring_holds() {
        let star: Vec<Vec2> = (0..40)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as Scalar / 40.0;
                let radius = if step % 2 == 0 { 10.0 } else { 4.0 };
                Vec2::from_angle(turn) * radius
            })
            .collect();
        let banded = BandedRing::of(star.clone());
        for x in -12..=12 {
            for y in -12..=12 {
                let point = Vec2::new(x as Scalar + 0.25, y as Scalar + 0.5);
                assert_eq!(
                    banded.contains(point),
                    ring_contains(star.iter().copied(), point),
                    "a star of 40 points at {point}"
                );
            }
        }
        assert!(!banded.contains(Vec2::new(0.0, 30.0)), "far above the star");
    }
}
