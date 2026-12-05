use core_geometry::{Scalar, Vec2};
use rayon::prelude::*;

use crate::section::Section;

/// Spots one piece is tried at, about: a coarser grid over a bigger piece.
const MOST_TRIED: usize = 1024;

/// What a single spot's hold is rounded to before the wider place is preferred, mm: sounding
/// a fraction of it deeper is no reason to stand nearer the edge.
const HOLD_STEP_MM: Scalar = 0.25;

/// What a spot must have round it, mm.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Room {
    /// From its centre to the edge of the face.
    pub reach_mm: Scalar,
    /// From its centre to the centre of any other spot.
    pub gap_mm: Scalar,
}

/// Up to `count` spots on one piece of `section`'s `cells` with the `room` each needs, taken
/// by `fits` with how far it holds, mm, spread apart; see `docs/design/joints.md`.
pub(crate) fn spread<T: Copy + Send + Sync>(
    section: &Section,
    cells: &[usize],
    count: usize,
    room: Room,
    fits: impl Fn(Vec2) -> Option<(T, Scalar)> + Sync,
) -> Vec<(Vec2, T)> {
    let mut open: Vec<(Candidate, T)> = (tried(section, cells, room.reach_mm).par_iter())
        .filter_map(|cell| {
            let point = section.point(*cell);
            let (fit, hold_mm) = fits(point)?;
            let candidate = Candidate {
                point,
                depth: section.distance[*cell],
                hold: (hold_mm / HOLD_STEP_MM).floor(),
                gap: Scalar::MAX,
            };
            Some((candidate, fit))
        })
        .collect();
    let mut taken = Vec::new();
    while taken.len() < count {
        let Some(best) = next(&open, taken.len(), count) else {
            break;
        };
        let (Candidate { point, .. }, fit) = open[best];
        taken.push((point, fit));
        for (candidate, _) in &mut open {
            candidate.gap = candidate.gap.min(candidate.point.distance(point));
        }
        open.retain(|(candidate, _)| candidate.gap >= room.gap_mm);
    }
    taken
}

/// The cells of `cells` at least `reach_mm` from the edge a spot is tried at: every so many of
/// the grid's rows and columns, and the widest place.
fn tried(section: &Section, cells: &[usize], reach_mm: Scalar) -> Vec<usize> {
    let wide: Vec<usize> = (cells.iter().copied())
        .filter(|cell| section.distance[*cell] >= reach_mm)
        .collect();
    let step = ((wide.len() as Scalar / MOST_TRIED as Scalar).sqrt().ceil() as usize).max(1);
    let widest =
        (wide.iter().copied()).max_by(|a, b| section.distance[*a].total_cmp(&section.distance[*b]));
    (wide.iter().copied())
        .filter(|cell| {
            let (row, column) = (cell / section.width, cell % section.width);
            (row % step == 0 && column % step == 0) || Some(*cell) == widest
        })
        .collect()
}

#[derive(Debug, Clone, Copy)]
struct Candidate {
    point: Vec2,
    /// From the edge of the face, mm.
    depth: Scalar,
    /// How far the fixing holds there, in steps of `HOLD_STEP_MM`.
    hold: Scalar,
    /// From the nearest spot taken, mm.
    gap: Scalar,
}

/// The candidate to try next: the place that holds furthest for a single spot, the widest
/// of those, the furthest from the middle for the first of several, then the furthest from
/// those taken.
fn next<T>(open: &[(Candidate, T)], taken: usize, count: usize) -> Option<usize> {
    let best = |score: &dyn Fn(&Candidate) -> Scalar| {
        open.iter()
            .enumerate()
            .max_by(|(_, (a, _)), (_, (b, _))| score(a).total_cmp(&score(b)))
            .map(|(index, _)| index)
    };
    match (taken, count) {
        (0, 1) => open
            .iter()
            .enumerate()
            .max_by(|(_, (a, _)), (_, (b, _))| {
                (a.hold.total_cmp(&b.hold)).then(a.depth.total_cmp(&b.depth))
            })
            .map(|(index, _)| index),
        (0, _) => {
            let middle = open
                .iter()
                .map(|(candidate, _)| candidate.point)
                .sum::<Vec2>()
                / open.len().max(1) as Scalar;
            best(&|candidate| candidate.point.distance(middle))
        }
        _ => best(&|candidate| candidate.gap),
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::{Plane, Vec3, cuboid, cut};

    use super::*;

    fn long_face() -> Section {
        let plane = Plane::at(Vec3::Z, 5.0).expect("+Z is a direction");
        let halves = cut(&cuboid(Vec3::ZERO, Vec3::new(40.0, 10.0, 10.0)), plane);
        Section::of(&halves, plane, 0.25).expect("the cut crosses the box")
    }

    fn room() -> Room {
        Room {
            reach_mm: 3.0,
            gap_mm: 6.0,
        }
    }

    #[test]
    fn two_spots_stand_at_the_two_ends_of_a_long_face() {
        let section = long_face();
        let cells = &section.cells_by_piece()[0];
        let spots = spread(&section, cells, 2, room(), |_| Some(((), 1.0)));
        assert_eq!(spots.len(), 2);
        let apart = spots[0].0.distance(spots[1].0);
        assert!(
            apart > 30.0,
            "a 40 mm face less 3 mm at each end leaves 34 mm, got {apart}"
        );
        for (point, ()) in &spots {
            assert!(
                section.distance_at(*point) >= 3.0 - section.cell_mm,
                "each keeps its reach from the edge"
            );
        }
    }

    #[test]
    fn a_spot_turned_down_is_replaced_by_one_elsewhere() {
        let section = long_face();
        let cells = &section.cells_by_piece()[0];
        let frame = section.frame;
        // Everything left of the middle is too shallow, say, for a socket.
        let spots = spread(&section, cells, 1, room(), |point| {
            (frame.lift(point).x > 20.0).then_some(((), 1.0))
        });
        assert_eq!(spots.len(), 1);
        assert!(frame.lift(spots[0].0).x > 20.0);
    }

    #[test]
    fn a_single_spot_stands_where_it_holds_furthest_rather_than_where_the_face_is_widest() {
        let section = long_face();
        let cells = &section.cells_by_piece()[0];
        let frame = section.frame;
        // The far end is deeper, say, as where a limb runs on straight from the cut.
        let spots = spread(&section, cells, 1, room(), |point| {
            let x = frame.lift(point).x;
            Some(((), if x > 30.0 { 6.0 } else { 3.0 }))
        });
        assert_eq!(spots.len(), 1);
        let x = frame.lift(spots[0].0).x;
        assert!(
            x > 30.0,
            "the spot holds 6 mm past x = 30 and 3 mm elsewhere, got x = {x}"
        );
    }

    #[test]
    fn a_small_place_that_takes_a_spot_is_found_past_a_rim_that_does_not() {
        let plane = Plane::at(Vec3::Z, 5.0).expect("+Z is a direction");
        let halves = cut(&cuboid(Vec3::ZERO, Vec3::new(40.0, 40.0, 10.0)), plane);
        let section = Section::of(&halves, plane, 0.25).expect("the cut crosses the box");
        let cells = &section.cells_by_piece()[0];
        let frame = section.frame;
        let middle = Vec2::splat(20.0);
        // Only a 10 mm circle about the middle is deep enough, as on a domed seam.
        let spots = spread(&section, cells, 2, room(), |point| {
            (frame.lift(point).truncate().distance(middle) < 5.0).then_some(((), 1.0))
        });
        assert_eq!(spots.len(), 2, "two spots 6 mm apart fit in 10 mm");
    }

    #[test]
    fn a_face_narrower_than_the_reach_takes_no_spot() {
        let section = long_face();
        let cells = &section.cells_by_piece()[0];
        let wide = Room {
            reach_mm: 6.0,
            gap_mm: 12.0,
        };
        assert!(spread(&section, cells, 2, wide, |_| Some(((), 1.0))).is_empty());
    }
}
