use core_geometry::{Buckets, Scalar, Vec2};

/// How far apart an open end and the start it is joined to may stand, in mm
/// (`docs/design/slicing.md`, "What a broken mesh does").
const REACH_MM: Scalar = 0.05;

/// Starts an end looks at, at most: fragments heaped on one spot would otherwise pair up by
/// the square of their count.
const LOOKED_AT: usize = 64;

/// The longest line that may close a run of joined pieces, as a share of the run's own length.
const CLOSING_SHARE: Scalar = 0.1;

/// Joins the pieces of broken outlines end to start, the closest pair first. A run that does
/// not come round, or nearly, is left in its pieces.
pub(crate) fn join(mut pieces: Vec<Vec<Vec2>>) -> Vec<Vec<Vec2>> {
    if pieces.len() < 2 {
        return pieces;
    }
    let next = links(&pieces);
    let mut follows = vec![false; pieces.len()];
    for &to in next.iter().flatten() {
        follows[to] = true;
    }
    // A run is walked from its first piece; what no run took is a ring, walked from anywhere.
    let firsts: Vec<usize> = (0..pieces.len()).filter(|&piece| !follows[piece]).collect();
    let mut walked = vec![false; pieces.len()];
    let mut joined = Vec::new();
    for first in firsts.into_iter().chain(0..pieces.len()) {
        let run = run(&next, &mut walked, first);
        let points = run.iter().flat_map(|&piece| &pieces[piece]).copied();
        let points: Vec<Vec2> = points.collect();
        if run.len() > 1 && comes_round(&points) {
            joined.push(points);
        } else {
            joined.extend(run.iter().map(|&piece| std::mem::take(&mut pieces[piece])));
        }
    }
    joined
}

/// Whether the ends of `points` meet, or are so near that a straight line between them is a
/// small part of the outline: a longer one would run across material other pieces enclose.
fn comes_round(points: &[Vec2]) -> bool {
    let (Some(start), Some(end)) = (points.first(), points.last()) else {
        return false;
    };
    end.distance(*start) <= REACH_MM.max(CLOSING_SHARE * length(points))
}

fn length(points: &[Vec2]) -> Scalar {
    let sides = points.windows(2);
    sides.map(|side| side[0].distance(side[1])).sum()
}

/// Whether one piece is a ring but for a gap small beside it. A piece shorter than the gaps
/// around it would otherwise take its own start from its neighbour.
fn closes_itself(piece: &[Vec2], gap: Scalar) -> bool {
    gap <= CLOSING_SHARE * length(piece)
}

/// The piece each piece's end is joined to the start of.
fn links(pieces: &[Vec<Vec2>]) -> Vec<Option<usize>> {
    let mut starts = Buckets::new(REACH_MM);
    for (at, piece) in pieces.iter().enumerate() {
        if let Some(&start) = piece.first() {
            starts.insert(start, (at, start));
        }
    }
    let mut pairs = Vec::new();
    for (from, piece) in pieces.iter().enumerate() {
        let Some(&end) = piece.last() else { continue };
        // The end's own cell first: the limit must not hide a start the end meets exactly.
        let cell = starts.cell_of(end);
        let beside = starts.around(end);
        let beside = beside.filter(|&&(_, start)| starts.cell_of(start) != cell);
        for &(to, start) in starts.at(end).iter().chain(beside).take(LOOKED_AT) {
            let gap = end.distance(start);
            if gap <= REACH_MM && (from != to || closes_itself(piece, gap)) {
                pairs.push((gap, from, to));
            }
        }
    }
    pairs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));

    let mut next = vec![None; pieces.len()];
    let mut taken = vec![false; pieces.len()];
    for (_, from, to) in pairs {
        if next[from].is_none() && !taken[to] {
            next[from] = Some(to);
            taken[to] = true;
        }
    }
    next
}

/// `first` and every piece joined after it, or nothing where it was walked already.
fn run(next: &[Option<usize>], walked: &mut [bool], first: usize) -> Vec<usize> {
    let mut run = Vec::new();
    let mut at = Some(first);
    while let Some(piece) = at.filter(|&piece| !walked[piece]) {
        walked[piece] = true;
        run.push(piece);
        at = next[piece];
    }
    run
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The sides of a 10 mm square walked counter-clockwise, each ending `gap` short of the
    /// corner the next starts at.
    fn sides(gap: Scalar) -> Vec<Vec<Vec2>> {
        let corners = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)].map(Vec2::from);
        (0..4)
            .map(|side| {
                let (from, to) = (corners[side], corners[(side + 1) % 4]);
                vec![from, to - (to - from).normalize() * gap]
            })
            .collect()
    }

    #[test]
    fn pieces_a_hair_apart_become_one_ring() {
        let joined = join(sides(0.005));

        assert_eq!(joined.len(), 1, "four sides of one square");
        assert_eq!(joined[0].len(), 8, "every point of every side is kept");
    }

    #[test]
    fn the_order_of_the_pieces_does_not_matter() {
        let mut pieces = sides(0.005);
        pieces.swap(0, 2);
        pieces.swap(1, 2);

        assert_eq!(join(pieces).len(), 1);
    }

    #[test]
    fn a_wide_gap_stays_open() {
        assert_eq!(join(sides(1.0)), sides(1.0));
    }

    #[test]
    fn an_end_takes_the_closest_start() {
        let mut pieces = sides(0.005);
        let stray = vec![Vec2::new(10.0, 0.03), Vec2::new(15.0, 5.0)];
        pieces.insert(0, stray.clone());

        let joined = join(pieces);

        assert_eq!(joined.len(), 2, "the square is whole, got {joined:?}");
        assert!(joined.contains(&stray), "the start 0.03 mm away is left");
    }

    #[test]
    fn a_piece_shorter_than_the_gaps_beside_it_is_not_joined_to_itself() {
        let walls = sides(0.06);
        let pieces = (0..4).flat_map(|side| {
            let (end, start) = (walls[side][1], walls[(side + 1) % 4][0]);
            let bevel = vec![end.lerp(start, 0.35), end.lerp(start, 0.65)];
            [walls[side].clone(), bevel]
        });

        assert_eq!(join(pieces.collect()).len(), 1, "four walls, four bevels");
    }

    #[test]
    fn a_heap_of_starts_near_an_end_does_not_hide_the_one_it_meets() {
        let middle = Vec2::splat(5.0);
        // Out of reach of two opposite corners, in cells `around` comes to before theirs.
        let strays = [-0.04, 9.96].map(|at| vec![Vec2::splat(at), middle]);
        let heap = (0..LOOKED_AT).flat_map(|_| strays.clone());
        let mut pieces: Vec<_> = heap.collect();
        pieces.extend(sides(0.0));

        let joined = join(pieces);

        assert_eq!(joined.len(), 2 * LOOKED_AT + 1, "the square is whole");
    }

    #[test]
    fn a_ring_short_of_a_small_part_is_joined_all_the_same() {
        let mut pieces = sides(0.005);
        pieces[3][1] = Vec2::new(0.0, 2.0);

        assert_eq!(join(pieces).len(), 1, "2 mm of 40 are missing");
    }

    #[test]
    fn pieces_that_do_not_come_round_are_left_apart() {
        // Two parts with no back, each along a wall of a room, that touch in its corner.
        let along_x = [(10.0, 0.0), (10.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
        let along_y = [(0.0, 0.0), (-1.0, 0.0), (-1.0, -10.0), (0.0, -10.0)];
        let pieces = vec![
            along_x.map(Vec2::from).to_vec(),
            along_y.map(Vec2::from).to_vec(),
        ];

        assert_eq!(join(pieces.clone()), pieces);
    }
}
