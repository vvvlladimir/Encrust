//! Fixings stood where they were asked to, each taken or refused with the reason.

use core_geometry::{Scalar, Vec2, Vec3};

use super::{PegSite, PegsFound, Placed};
use crate::fit::{Refusal, Spot};
use crate::fixing::{CLEAR_MM, Fixing, THIN_WALL_MM, fixing_for};
use crate::settings::{JointKind, Joints};

impl PegSite<'_> {
    /// Each point of `joints.at` in turn, set down on the seam and taken where it fits beside
    /// those taken before it.
    pub(super) fn by_hand(&self, pieces: &[Vec<usize>], joints: &Joints) -> PegsFound {
        let mut found = PegsFound {
            asked: joints.at.len(),
            ..PegsFound::default()
        };
        let shrinks = joints.pegs_set().is_some_and(|pegs| pegs.auto_size);
        let ball = joints.kind == Some(JointKind::Ball);
        let mut placed_in = vec![false; pieces.len()];
        for asked in &joints.at {
            let point = self.context.frame.flat(*asked);
            let piece = self.section.piece_at(point);
            let cells = piece.map_or(&[][..], |piece| &pieces[piece]);
            let (_, fixing) = fixing_for(&self.section, cells, joints);
            let taken = match piece {
                Some(piece) if ball && placed_in[piece] => Err(Refusal::AnotherBall),
                Some(_) => self.taken_at(point, (fixing, shrinks), &found.placed),
                None => Err(Refusal::OffFace),
            };
            let at_mm = self.at(*asked, point);
            let refused = match taken {
                Ok(placed) => {
                    if let Some(piece) = piece {
                        placed_in[piece] = true;
                    }
                    found.placed.push(placed);
                    None
                }
                Err(why) => {
                    found.refused.push(Placed {
                        at: at_mm,
                        ..self.unfitted(point, &fixing)
                    });
                    Some(why)
                }
            };
            found.asked_at.push(Spot {
                at_mm,
                refused,
                size_mm: None,
            });
        }
        found
    }

    /// Where `asked`, at `point` of the plane, is on the seam, as far as it is over it.
    fn at(&self, asked: Vec3, point: Vec2) -> Vec3 {
        if asked.is_finite() {
            self.context.seam.onto(self.context.frame.lift(point))
        } else {
            Vec3::ZERO
        }
    }

    /// `fixing` at `point` beside `others`: as asked, or else at the thinnest wall or the
    /// widest it may be made where it `shrinks`; or why not even that fits.
    fn taken_at(
        &self,
        point: Vec2,
        (mut fixing, shrinks): (Fixing, bool),
        others: &[Placed],
    ) -> Result<Placed, Refusal> {
        // Half a millimetre narrower each turn, so the loop ends within the sizes' range.
        loop {
            let refusal = match self.room_at(point, &fixing, others) {
                Some(refusal) => refusal,
                None => match self.context.fit(point, &fixing) {
                    Some(placed) => match self.context.taken(&placed) {
                        Some(cut) => Refusal::Taken { cut },
                        None => return Ok(placed),
                    },
                    None => Refusal::Shallow,
                },
            };
            if fixing.is_bought() && fixing.wall_mm > THIN_WALL_MM {
                fixing.wall_mm = THIN_WALL_MM;
                continue;
            }
            match fixing.narrower().filter(|_| shrinks) {
                Some(narrower) => fixing = narrower,
                None => return Err(refusal),
            }
        }
    }

    /// What of the face leaves `fixing` no room at `point`.
    fn room_at(&self, point: Vec2, fixing: &Fixing, others: &[Placed]) -> Option<Refusal> {
        let reach: Scalar = fixing.room().reach_mm;
        let frame = &self.context.frame;
        if self.section.distance_at(point) < reach - self.section.cell_mm / 2.0 {
            return Some(Refusal::AtEdge);
        }
        let near = |other: &Placed| {
            let gap = reach + other.fixing.room().reach_mm + CLEAR_MM;
            frame.flat(other.at).distance(point) < gap
        };
        others.iter().any(near).then_some(Refusal::Crowded)
    }
}
