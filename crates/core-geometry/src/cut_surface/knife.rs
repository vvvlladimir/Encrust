//! A knife's sheet and a loop pressed straight through, both swept along the view.

use crate::{Aabb, Mesh, Scalar, Vec2, Vec3, ring_area};

use super::{CutLineError, Cutter, Frame, apart, crosses_itself, margin_mm, shadow, span, stood};

/// Nearer than this, mm, two points of a line seen along the view are one.
const SAME_POINT_MM: Scalar = 1e-3;

/// The cutter on the right of `points`, as seen along `toward` where they were drawn: their
/// line carried out past the model at both ends, closed round that side and swept through.
pub(super) fn knife(points: &[Vec3], toward: Vec3, bounds: &Aabb) -> Result<Cutter, CutLineError> {
    let frame = Frame::new(
        Vec3::ZERO,
        toward.try_normalize().ok_or(CutLineError::NoDirection)?,
    );
    let line = apart(
        points.iter().map(|point| frame.flat(*point)),
        SAME_POINT_MM,
        false,
    );
    let count = line.len();
    if count < 2 {
        return Err(CutLineError::TooFewPoints {
            needed: 2,
            got: count,
        });
    }
    let square = Square::around(bounds, &frame, &line);
    let entry = square.exit(line[0], line[0] - line[1]);
    let exit = square.exit(line[count - 1], line[count - 1] - line[count - 2]);
    let mut ring = vec![entry];
    ring.extend(&line);
    ring.push(exit);
    ring.extend(square.corners_between(exit, entry));
    if crosses_itself(&ring) {
        return Err(CutLineError::SelfCrossing);
    }
    // Anticlockwise about the view is clockwise as seen: the ring holds the line's right.
    let chord = line[count - 1] - line[0];
    let toward_part = (chord.perp().try_normalize()).map(|left| frame.lift(left, 0.0));
    Ok(Cutter {
        mesh: swept(&ring, &frame, bounds)?,
        seam: wall(&ring[..count + 2], &frame, bounds, false),
        toward_part,
        ..Cutter::default()
    })
}

/// The cutter that is the closed loop of `points` pressed along `toward` through the model.
pub(super) fn through(
    points: &[Vec3],
    toward: Vec3,
    bounds: &Aabb,
) -> Result<Cutter, CutLineError> {
    let frame = Frame::new(
        Vec3::ZERO,
        toward.try_normalize().ok_or(CutLineError::NoDirection)?,
    );
    let mut ring = apart(
        points.iter().map(|point| frame.flat(*point)),
        SAME_POINT_MM,
        true,
    );
    if ring.len() < 3 {
        return Err(CutLineError::TooFewPoints {
            needed: 3,
            got: ring.len(),
        });
    }
    if crosses_itself(&ring) {
        return Err(CutLineError::SelfCrossing);
    }
    let area = ring_area(ring.iter().copied());
    if area.abs() <= SAME_POINT_MM * SAME_POINT_MM {
        return Err(CutLineError::FlatLoop);
    }
    if area < 0.0 {
        ring.reverse();
    }
    Ok(Cutter {
        mesh: swept(&ring, &frame, bounds)?,
        seam: wall(&ring, &frame, bounds, true),
        ..Cutter::default()
    })
}

/// `ring` stood along the view through the whole depth of `bounds`, and past it.
fn swept(ring: &[Vec2], frame: &Frame, bounds: &Aabb) -> Result<Mesh, CutLineError> {
    let margin = margin_mm(bounds);
    let (low, high) = span(bounds, frame.origin, frame.along);
    stood(ring, frame, low - margin, high + margin)
}

/// The sheet `path` sweeps along the view through the model's depth: the surface a cut
/// along it runs on, its faces all turned to the path's left.
fn wall(path: &[Vec2], frame: &Frame, bounds: &Aabb, closed: bool) -> Mesh {
    let margin = margin_mm(bounds);
    let (low, high) = span(bounds, frame.origin, frame.along);
    let count = path.len() as u32;
    let mut vertices: Vec<Vec3> = path
        .iter()
        .map(|point| frame.lift(*point, low - margin))
        .collect();
    vertices.extend(path.iter().map(|point| frame.lift(*point, high + margin)));
    let sides = if closed {
        count
    } else {
        count.saturating_sub(1)
    };
    let faces = (0..sides)
        .flat_map(|from| {
            let to = (from + 1) % count;
            [[from, to, to + count], [from, to + count, from + count]]
        })
        .collect();
    Mesh::new(vertices, faces)
}

/// A square across the view round the model and the line, with room to spare.
struct Square {
    centre: Vec2,
    half: Scalar,
}

impl Square {
    fn around(bounds: &Aabb, frame: &Frame, line: &[Vec2]) -> Self {
        let (low, high) = shadow(bounds, frame, line);
        Self {
            centre: (low + high) / 2.0,
            half: (high - low).max_element() / 2.0,
        }
    }

    /// Where the ray from `from`, inside the square, along `direction` leaves it.
    fn exit(&self, from: Vec2, direction: Vec2) -> Vec2 {
        let direction = direction.normalize_or_zero();
        let reach = |at: Scalar, toward: Scalar| {
            if toward.abs() < Scalar::EPSILON {
                Scalar::MAX
            } else {
                (self.half * toward.signum() - at) / toward
            }
        };
        let offset = from - self.centre;
        from + direction * reach(offset.x, direction.x).min(reach(offset.y, direction.y))
    }

    /// The corners met going anticlockwise round the square from `from` to `to`, both on it.
    fn corners_between(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let side = 2.0 * self.half;
        let perimeter = 4.0 * side;
        let ahead = |point: Scalar| (point - self.around_at(from)).rem_euclid(perimeter);
        let until = ahead(self.around_at(to));
        let mut met: Vec<(Scalar, Vec2)> = (0..4)
            .map(|corner| (ahead(corner as Scalar * side), self.corner(corner)))
            .filter(|(distance, _)| *distance > 0.0 && *distance < until)
            .collect();
        met.sort_by(|a, b| a.0.total_cmp(&b.0));
        met.into_iter().map(|(_, corner)| corner).collect()
    }

    /// Corner `index`, anticlockwise from the lowest left.
    fn corner(&self, index: usize) -> Vec2 {
        let signs = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)][index];
        self.centre + Vec2::new(signs.0, signs.1) * self.half
    }

    /// How far round the square `point` on it is, anticlockwise from the lowest left corner.
    fn around_at(&self, point: Vec2) -> Scalar {
        let (offset, half, side) = (point - self.centre, self.half, 2.0 * self.half);
        if offset.y.abs() >= offset.x.abs() {
            if offset.y < 0.0 {
                offset.x + half
            } else {
                2.0 * side + half - offset.x
            }
        } else if offset.x > 0.0 {
            side + offset.y + half
        } else {
            3.0 * side + half - offset.y
        }
    }
}
