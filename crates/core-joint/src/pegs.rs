use core_geometry::{Scalar, Vec2, Vec3};

use crate::fit::{Change, Fit, Shown, Spot};
use crate::fixing::{CLEAR_MM, Fixing, LENGTH_MM, LOWER, THIN_WALL_MM, UPPER, WALL_MM, fixing_for};
use crate::join::Planned;
use crate::nearby::{Claim, Nearby};
use crate::probe::Probe;
use crate::seam::Seam;
use crate::section::{Frame, Section};
use crate::settings::{JointKind, Joints};
use crate::shapes::Stand;
use crate::site::Face;
use crate::size::Size;
use crate::spots::spread;

mod build;
mod by_hand;

/// The narrower peg of a keyed set, as a share of the others' width, and its least, mm.
const KEYED_SHARE: Scalar = 0.7;
const KEYED_LEAST_MM: Scalar = 0.75;

/// Rings over a curved seam its rise is read at for a ball's half to lean over.
const LEANT_RINGS: usize = 8;

/// One fixing as it was put in: where on the cut and what, how far the seam rises and falls
/// round it, the pillars standing under it in a hollow model, one each half, and how far out
/// a ball's half needs room to lean over.
#[derive(Debug, Clone, Copy)]
struct Placed {
    at: Vec3,
    fixing: Fixing,
    rise_mm: Scalar,
    pillars: [Option<Scalar>; 2],
    out_mm: Scalar,
}

impl Placed {
    fn stand(&self, normal: Vec3) -> Stand {
        Stand {
            at: self.at,
            normal,
        }
    }

    /// The room it takes across the seam, the seam's fall round it on either side, with half
    /// its wall all round.
    fn claim(&self, normal: Vec3) -> Claim {
        let fixing = &self.fixing;
        let half_wall = fixing.wall_mm / 2.0;
        let depth = |side| {
            fixing.socket_depth(side, fixing.length_mm, self.rise_mm) + self.rise_mm + half_wall
        };
        Claim {
            axis: [
                self.at - normal * depth(LOWER),
                self.at + normal * depth(UPPER),
            ],
            radius_mm: fixing.socket_radius() + half_wall,
        }
    }
}

/// A face read for fixings that each stand in a spot of their own.
pub(crate) struct PegSite<'a> {
    section: Section,
    context: Context<'a>,
}

/// Where fixings go on a face, and where pieces of it take none.
#[derive(Default)]
pub(crate) struct PegsFound {
    placed: Vec<Placed>,
    /// Where one as asked is drawn on each piece that takes none, or each spot asked.
    refused: Vec<Placed>,
    /// The spots asked by hand, and what became of each; those found on their own elsewhere.
    asked_at: Vec<Spot>,
    asked: usize,
    bare: usize,
    changes: Vec<Change>,
    claims: Vec<Claim>,
}

impl PegsFound {
    pub fn tally(&self) -> Fit {
        let rods = (self.placed.iter()).filter(|peg| peg.fixing.kind == JointKind::Rod);
        let mut sizes = self
            .placed
            .iter()
            .map(|peg| peg.fixing.size_mm(peg.rise_mm));
        let spots = if self.asked_at.is_empty() {
            (self.placed.iter())
                .zip(sizes)
                .map(|(peg, size_mm)| Spot {
                    at_mm: peg.at,
                    refused: None,
                    size_mm: Some(size_mm),
                })
                .collect()
        } else {
            // Those taken stand in `placed` in the order they were asked.
            (self.asked_at.iter())
                .map(|spot| Spot {
                    size_mm: spot.refused.is_none().then(|| sizes.next()).flatten(),
                    ..*spot
                })
                .collect()
        };
        Fit {
            asked: self.asked,
            placed: self.placed.len(),
            bare: self.bare,
            changes: self.changes.clone(),
            spots,
            rods_mm: rods.map(|peg| peg.fixing.length_mm).collect(),
            claims: self.claims.clone(),
            ..Fit::default()
        }
    }
}

impl<'a> PegSite<'a> {
    /// `face` read, or none where the cut left no cap.
    pub fn of(face: Face<'a>) -> Option<Self> {
        let plane = face.seam.plane;
        let section = face.outside_section()?;
        let printed = face.solid.and_then(|_| Section::of(face.cut, plane));
        let shell = face.solid.map(|_| face.printed_probe());
        let context = Context {
            frame: section.frame,
            seam: face.seam,
            material: face.material(),
            nearby: face.nearby,
            free_mm: face.free_mm,
            shell: shell.zip(printed),
            corners: section.corners(),
            cell_mm: section.cell_mm,
        };
        Some(Self { section, context })
    }

    /// Where `joints`' fixings go: where they are asked, or spread over each piece of the face.
    pub fn find(&self, joints: &Joints) -> PegsFound {
        let pieces = self.section.cells_by_piece();
        let mut found = if joints.at.is_empty() {
            self.spread_over(&pieces, joints)
        } else {
            self.by_hand(&pieces, joints)
        };
        found.changes.extend(shortened(&found.placed, joints));
        let thin = |peg: &Placed| peg.fixing.wall_mm < WALL_MM;
        if found.placed.iter().any(thin) {
            found.changes.push(Change::ThinWall {
                wall_mm: THIN_WALL_MM,
            });
        }
        let keyed = joints.pegs_set().is_some_and(|pegs| pegs.keyed);
        if keyed && found.placed.len() > 1 {
            found.placed[0].fixing = keyed_of(&found.placed[0].fixing);
        }
        if joints.kind == Some(JointKind::Ball) {
            for peg in &mut found.placed {
                peg.out_mm = self.reach_of(&pieces, peg.at);
            }
        }
        let normal = self.context.frame.normal;
        found.claims = found.placed.iter().map(|peg| peg.claim(normal)).collect();
        found
    }

    fn spread_over(&self, pieces: &[Vec<usize>], joints: &Joints) -> PegsFound {
        let section = &self.section;
        let mut found = PegsFound::default();
        let largest = pieces.iter().map(Vec::len).max().unwrap_or(0);
        for cells in pieces {
            let (count, fixing) = fixing_for(section, cells, joints);
            let spots = self.piece_spots(cells, (count, fixing), joints);
            if spots.is_empty() && section.is_scrap(cells, largest) {
                continue;
            }
            found.asked += count;
            if spots.is_empty() && count > 0 {
                found.bare += 1;
                found.refused.extend(self.refused(cells, &fixing));
            }
            found.placed.extend(spots);
        }
        found
    }

    /// What one piece of the face takes: of the sizes `fixing` may be, the widest that fits in
    /// as many places as any does.
    fn piece_spots(
        &self,
        cells: &[usize],
        (count, mut fixing): (usize, Fixing),
        joints: &Joints,
    ) -> Vec<Placed> {
        let shrinks = joints.pegs_set().is_some_and(|pegs| pegs.auto_size);
        let mut best = Vec::new();
        // Half a millimetre narrower each turn, so the loop ends within the sizes' range.
        loop {
            let spots = spread(&self.section, cells, count, fixing.room(), |point| {
                let placed = self.context.fit(point, &fixing)?;
                let free = self.context.taken(&placed).is_none();
                free.then_some((placed, placed.fixing.length_mm))
            });
            if spots.len() > best.len() {
                best = spots.into_iter().map(|(_, placed)| placed).collect();
            }
            if best.is_empty() && fixing.is_bought() && fixing.wall_mm > THIN_WALL_MM {
                fixing.wall_mm = THIN_WALL_MM;
                continue;
            }
            match fixing.narrower() {
                Some(narrower) if best.len() < count && shrinks => fixing = narrower,
                _ => return best,
            }
        }
    }

    /// `fixing` as asked, in the widest place of a piece that takes none.
    fn refused(&self, cells: &[usize], fixing: &Fixing) -> Option<Placed> {
        let widest = self.section.widest_cell(cells)?;
        Some(self.unfitted(self.section.point(widest), fixing))
    }

    /// `fixing` set down on the seam at `point`, whether it fits there or not.
    fn unfitted(&self, point: Vec2, fixing: &Fixing) -> Placed {
        Placed {
            at: self.context.seam.onto(self.context.frame.lift(point)),
            fixing: *fixing,
            rise_mm: 0.0,
            pillars: [None; 2],
            out_mm: 0.0,
        }
    }

    /// How far the piece of the face `at` is on runs from it.
    fn reach_of(&self, pieces: &[Vec<usize>], at: Vec3) -> Scalar {
        let from = self.context.frame.flat(at);
        let cells = (self.section.piece_at(from)).map_or(&[][..], |piece| &pieces[piece]);
        (cells.iter())
            .map(|cell| self.section.point(*cell).distance(from))
            .fold(0.0, Scalar::max)
            + CLEAR_MM
    }

    /// The fixings themselves, as they stand across the seam.
    pub fn shown(&self, found: &PegsFound) -> Shown {
        let normal = self.context.frame.normal;
        Shown {
            stands: build::bodies(&found.placed, normal),
            refused: build::bodies(&found.refused, normal),
        }
    }

    /// The pegs, sockets, pillars and loose dowels of what was found.
    pub fn built(&self, found: &PegsFound) -> Planned {
        build::built(&found.placed, self.context.frame.normal)
    }
}

/// `peg` as the one that keeps the halves from going together two ways.
fn keyed_of(peg: &Fixing) -> Fixing {
    let least_mm = (KEYED_LEAST_MM / 2.0).min(peg.radius_mm);
    let radius_mm = (peg.radius_mm * KEYED_SHARE).max(least_mm);
    let length_mm = match peg.kind {
        // Scaled whole, so its tip is no narrower than its sides let it be.
        JointKind::Frustum => peg.length_mm * radius_mm / peg.radius_mm,
        _ => peg.length_mm,
    };
    Fixing {
        radius_mm,
        length_mm,
        ..*peg
    }
}

/// The pegs or rods of `placed` shorter than `joints` asks, at the shortest.
fn shortened(placed: &[Placed], joints: &Joints) -> Option<Change> {
    let (size, halves) = match joints.kind? {
        JointKind::Pins | JointKind::Dowels => (Size::PegLength, 1.0),
        JointKind::Frustum => (Size::ConeHeight, 1.0),
        JointKind::Rod => (Size::RodDepth, 2.0),
        _ => return None,
    };
    if !Size::set_by(joints).contains(&size) {
        return None;
    }
    let asked_mm = size.of(joints);
    let built_mm = placed
        .iter()
        .map(|peg| peg.fixing.length_mm / halves)
        .fold(asked_mm, Scalar::min);
    (built_mm < asked_mm - LENGTH_MM).then_some(Change::Smaller {
        size,
        asked_mm,
        built_mm,
    })
}

/// What a spot is sounded against: the seam it stands on, the model's material, and in a
/// hollow model its shell with the face the shell was cut to, to tell where a pillar has to
/// carry the socket.
struct Context<'a> {
    frame: Frame,
    seam: &'a Seam,
    material: Probe,
    shell: Option<(Probe, Section)>,
    nearby: &'a Nearby,
    /// How far the halves go together before they meet, mm.
    free_mm: Scalar,
    /// The corners of the box round the face, on the plane.
    corners: [Vec2; 4],
    cell_mm: Scalar,
}

impl Context<'_> {
    /// The other cut whose joint takes the room `placed` needs.
    fn taken(&self, placed: &Placed) -> Option<usize> {
        self.nearby.taken(&placed.claim(self.frame.normal))
    }

    /// The fixing a spot takes, sized to the material either side of it, or `None`.
    fn fit(&self, point: Vec2, fixing: &Fixing) -> Option<Placed> {
        let at = self.seam.onto(self.frame.lift(point));
        let into = [-self.frame.normal, self.frame.normal];
        let rise_mm = self.rise(point, at, fixing);
        let depth = self.depths(at, into, (fixing, rise_mm))?;
        let length_mm = fixing.length_for(depth, rise_mm)?;
        let pillars = [LOWER, UPPER].map(|side| {
            let need = fixing.socket_depth(side, length_mm, rise_mm) + WALL_MM;
            self.pillar((point, at), into[side], fixing, need)
        });
        Some(Placed {
            at,
            fixing: Fixing {
                length_mm,
                ..*fixing
            },
            rise_mm,
            pillars,
            out_mm: 0.0,
        })
    }

    /// How deep `fixing` may go into each half, or `None` as soon as the rings sounded refuse it:
    /// the rest only bring a depth down.
    fn depths(
        &self,
        at: Vec3,
        into: [Vec3; 2],
        (fixing, rise_mm): (&Fixing, Scalar),
    ) -> Option<[Scalar; 2]> {
        // What stands out of the seam goes no further than the halves go together.
        let stroke = self.free_mm + fixing.wall_mm + fixing.clearance_mm.max(0.0);
        let mut depth = [Scalar::MAX; 2];
        for side in fixing.stands_into() {
            depth[*side] = stroke;
        }
        // A leaning side comes to too thin a tip where it goes deep, so only the last ring tells.
        let refuses = |depth| fixing.lean <= 0.0 && fixing.length_for(depth, rise_mm).is_none();
        for ring in self.rings(fixing) {
            if refuses(depth) {
                return None;
            }
            for (depth, direction) in depth.iter_mut().zip(into) {
                *depth = depth.min(self.ring_depth(&self.material, (at, direction), ring));
            }
        }
        Some(depth)
    }

    /// The rings a socket is sounded at, each its radius, lean and how much deeper the socket's
    /// floor may go than the material there.
    fn rings(&self, fixing: &Fixing) -> [(Scalar, Scalar, Scalar); 3] {
        let (rim, wall) = (fixing.socket_radius(), fixing.wall_mm);
        // Two cells in: a spot is told its distance to the edge to within them.
        let round = rim + (wall - 2.0 * self.cell_mm).max(0.0);
        [(rim, 0.0), (rim / 2.0, 0.0), (round, wall)]
            .map(|(radius, deeper)| (radius, fixing.lean, deeper))
    }

    fn ring_depth(
        &self,
        probe: &Probe,
        (at, direction): (Vec3, Vec3),
        (radius, lean, deeper): (Scalar, Scalar, Scalar),
    ) -> Scalar {
        probe.sound(at, (self.seam, direction), (radius, lean), false) + deeper
    }

    /// How deep a socket and the floor under it may go along `direction` from `at`: no deeper
    /// than leaves the wall round it inside as far down as the socket goes.
    fn depth(&self, probe: &Probe, at: Vec3, direction: Vec3, fixing: &Fixing) -> Scalar {
        self.rings(fixing)
            .map(|ring| self.ring_depth(probe, (at, direction), ring))
            .into_iter()
            .fold(Scalar::MAX, Scalar::min)
    }

    /// How far the seam rises or falls round `fixing` at `at`: round its socket, and all over
    /// the face where a ball's half leans over it.
    fn rise(&self, point: Vec2, at: Vec3, fixing: &Fixing) -> Scalar {
        let rim = fixing.socket_radius();
        let round = self.seam.rise_round(at, rim);
        if fixing.kind != JointKind::Ball || !fixing.ball.leans() || !self.seam.is_curved() {
            return round;
        }
        let furthest = self.corners.map(|corner| corner.distance(point));
        let out = furthest.into_iter().fold(rim, Scalar::max);
        (1..=LEANT_RINGS)
            .map(|ring| rim + (out - rim) * ring as Scalar / LEANT_RINGS as Scalar)
            .map(|radius| self.seam.rise_round(at, radius))
            .fold(round, Scalar::max)
    }

    /// How long a pillar has to be under a socket at `at` for the shell to hold it, or
    /// `None` where the shell is already thick enough there, or the model solid.
    fn pillar(
        &self,
        (point, at): (Vec2, Vec3),
        direction: Vec3,
        fixing: &Fixing,
        need: Scalar,
    ) -> Option<Scalar> {
        let (shell, face) = self.shell.as_ref()?;
        let rim = fixing.socket_radius();
        let wide = face.distance_at(point) >= rim + WALL_MM;
        if wide && self.depth(shell, at, direction, fixing) >= need {
            return None;
        }
        let ring = (rim + WALL_MM, 0.0);
        let most = (self.material).sound(at, (self.seam, direction), ring, true);
        Some(most + CLEAR_MM)
    }
}
