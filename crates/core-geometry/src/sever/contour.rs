//! The lines the sheet crosses a model along, which of them the loop drawn is, and what each
//! side of those is joined to.

use crate::cut_surface::loop_ring::LoopRing;
use crate::ring::BandedRing;
use crate::section::closed_rings;
use crate::{Components, Scalar, Vec2, ring_area, ring_contains};

use super::split::Split;
use super::{Over, SeverError};

/// How far outside the loop, of its longest side, a line may run and still be the loop's.
const NEAR_SHARE: Scalar = 0.08;

/// How much of the loop's length a line has to run to be its cut, and not one round a scrap.
const FOLLOWED_SHARE: Scalar = 0.35;

/// The lines the sheet crosses a model along.
pub(super) struct Contours {
    /// The line each segment is on.
    pub of_segment: Vec<u32>,
    /// Each line's length, mm, and how much of it runs inside the loop or near it.
    lengths: Vec<(Scalar, Scalar)>,
}

/// Which side of the cut each face is on, and the lines the cut runs along.
pub(super) struct Sides {
    pub is_part: Vec<bool>,
    pub cuts: Vec<bool>,
}

impl Contours {
    pub fn of(split: &Split, over: &Over) -> Self {
        let mut joined = Components::new(split.mesh.vertices.len());
        for segment in &split.segments {
            joined.union(segment.from, segment.to);
        }
        let (labels, count) = joined.labels();
        let mut number = vec![u32::MAX; count];
        let mut lengths: Vec<(Scalar, Scalar)> = Vec::new();
        let near_mm = near_mm(&over.looped);
        let of_segment = (split.segments.iter())
            .map(|segment| {
                let label = &mut number[labels[segment.from as usize] as usize];
                if *label == u32::MAX {
                    *label = lengths.len() as u32;
                    lengths.push((0.0, 0.0));
                }
                let [a, b] = [segment.from, segment.to].map(|at| split.mesh.vertices[at as usize]);
                let middle = over.looped.frame.flat(a.midpoint(b));
                let (length, inside) = &mut lengths[*label as usize];
                *length += a.distance(b);
                if is_near(&over.looped, middle, near_mm) {
                    *inside += a.distance(b);
                }
                *label
            })
            .collect();
        Self {
            of_segment,
            lengths,
        }
    }

    /// The sides the model falls into when cut along the loop's own lines, and where those do
    /// not part it, along every line of the sheet.
    pub fn sides(&self, split: &Split, over: &Over) -> Result<Sides, SeverError> {
        let own = self.own(split, over)?;
        let every = vec![true; own.len()];
        (self.parted(split, &own, &own))
            .or_else(|| {
                let parted = self.parted(split, &every, &own)?;
                // A cut mostly along other lines is not the one drawn.
                let length = |of: &dyn Fn(&(Scalar, Scalar)) -> Scalar| -> Scalar {
                    (self.lengths.iter().zip(&parted.cuts))
                        .filter(|(_, cut)| **cut)
                        .map(|(line, _)| of(line))
                        .sum()
                };
                (2.0 * length(&|line| line.1) > length(&|line| line.0)).then_some(parted)
            })
            .ok_or(SeverError::Missed)
    }

    /// The lines that are the loop's: the one most of which runs inside it or near it, and what
    /// is inside that, such as a cavity's. Any other the sheet crosses on its way out is not.
    fn own(&self, split: &Split, over: &Over) -> Result<Vec<bool>, SeverError> {
        let flat = |at: u32| over.looped.frame.flat(split.mesh.vertices[at as usize]);
        // A ring round material runs clockwise, seen from over it, and one round air does not.
        let round = |line: usize| -> Option<Vec<Vec2>> {
            let segments: Vec<(u32, u32)> = self.segments_of(split, line).collect();
            let area = |ring: &Vec<Vec2>| ring_area(ring.iter().copied());
            (closed_rings(&segments).0.iter())
                .map(|ring| ring.iter().map(|at| flat(*at)).collect())
                .max_by(|a, b| area(a).abs().total_cmp(&area(b).abs()))
                .filter(|ring| area(ring) < 0.0)
        };
        let mut lines: Vec<usize> = (0..self.lengths.len())
            .filter(|line| 2.0 * self.lengths[*line].1 > self.lengths[*line].0)
            .filter(|line| self.lengths[*line].1 > FOLLOWED_SHARE * over.looped.perimeter_mm())
            .collect();
        lines.sort_by(|a, b| self.lengths[*b].1.total_cmp(&self.lengths[*a].1));
        let is_open = |line: &usize| {
            let segments: Vec<(u32, u32)> = self.segments_of(split, *line).collect();
            closed_rings(&segments).1 > 0
        };
        let none = if lines.iter().any(is_open) {
            SeverError::Open
        } else {
            SeverError::Missed
        };
        let (main, around) = (lines.into_iter())
            .find_map(|line| Some((line, round(line)?)))
            .ok_or(none)?;
        let around = BandedRing::of(around);
        let mut inside = vec![(0usize, 0usize); self.lengths.len()];
        for (segment, line) in split.segments.iter().zip(&self.of_segment) {
            let (asked, found) = &mut inside[*line as usize];
            *asked += 1;
            *found += usize::from(around.contains(flat(segment.from)));
        }
        let mut own: Vec<bool> = inside
            .iter()
            .map(|(asked, found)| 2 * found > *asked)
            .collect();
        own[main] = true;
        Ok(own)
    }

    fn segments_of(&self, split: &Split, line: usize) -> impl Iterator<Item = (u32, u32)> {
        (split.segments.iter().zip(&self.of_segment))
            .filter(move |(_, of)| **of as usize == line)
            .map(|(segment, _)| (segment.from, segment.to))
    }

    /// The faces over the `own` lines and all they are joined to, cut along the lines of
    /// `walls`; `None` where that is joined round to what is under them.
    fn parted(&self, split: &Split, walls: &[bool], own: &[bool]) -> Option<Sides> {
        let mut pieces = split.pieces(|segment| walls[self.of_segment[segment] as usize]);
        let (labels, count) = pieces.labels();
        let (mut part, mut rest) = (vec![false; count], vec![false; count]);
        for (segment, line) in split.segments.iter().zip(&self.of_segment) {
            if own[*line as usize] {
                part[labels[segment.over as usize] as usize] = true;
                rest[labels[segment.under as usize] as usize] = true;
            }
        }
        if part.iter().zip(&rest).any(|(part, rest)| *part && *rest) {
            return None;
        }
        let is_part: Vec<bool> = labels.iter().map(|label| part[*label as usize]).collect();
        let mut cuts = vec![false; walls.len()];
        for (segment, line) in split.segments.iter().zip(&self.of_segment) {
            cuts[*line as usize] |=
                is_part[segment.over as usize] != is_part[segment.under as usize];
        }
        Some(Sides { is_part, cuts })
    }
}

fn near_mm(looped: &LoopRing) -> Scalar {
    let (low, high) = looped.bounds();
    NEAR_SHARE * (high - low).max_element()
}

fn is_near(looped: &LoopRing, point: Vec2, near_mm: Scalar) -> bool {
    let (low, high) = looped.bounds();
    let room = Vec2::splat(near_mm);
    point.cmpge(low - room).all()
        && point.cmple(high + room).all()
        && (ring_contains(looped.ring.iter().copied(), point) || looped.nearest(point).0 <= near_mm)
}
