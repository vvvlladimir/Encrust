use core_geometry::{Mesh, Scalar, Vec2, Vec3};

use crate::fit::{Change, Face, Fit, Shown};
use crate::fixing::{
    AUTO_DIAMETER_MM, AUTO_LENGTH, CLEAR_MM, Fixing, LENGTH_MM, LOWER, SINK_MM, STEP_MM,
    THIN_WALL_MM, UPPER, WALL_MM, fixing_for,
};
use crate::join::{Dowel, Planned};
use crate::probe::Probe;
use crate::seam::Seam;
use crate::section::{Frame, Section};
use crate::settings::{JointKind, Joints};
use crate::shapes;
use crate::size::Size;
use crate::spots::spread;

/// The narrower peg of a keyed set, as a share of the others' width, and its least, mm.
const KEYED_SHARE: Scalar = 0.7;
const KEYED_LEAST_MM: Scalar = 0.75;

/// One peg or magnet as it was put in: where on the cut, how wide, how long, how far the
/// seam rises and falls round it, and the pillars standing under it in a hollow model, one
/// each half.
#[derive(Debug, Clone, Copy)]
struct Placed {
    at: Vec3,
    radius_mm: Scalar,
    length_mm: Scalar,
    rise_mm: Scalar,
    pillars: [Option<Scalar>; 2],
}

/// A face read for pegs or magnets.
pub(crate) struct PegSite<'a> {
    section: Section,
    context: Context<'a>,
}

/// Where pegs or magnets go on a face, and where pieces of it take none.
pub(crate) struct PegsFound {
    placed: Vec<Placed>,
    /// Where one as asked is drawn on each piece that takes none.
    refused: Vec<Placed>,
    asked: usize,
    changes: Vec<Change>,
}

impl PegsFound {
    pub fn tally(&self) -> Fit {
        Fit {
            asked: self.asked,
            placed: self.placed.len(),
            bare: self.refused.len(),
            changes: self.changes.clone(),
            ..Fit::default()
        }
    }
}

impl<'a> PegSite<'a> {
    /// `face` read, or none where the cut left no cap.
    pub fn of(face: Face<'a>) -> Option<Self> {
        let plane = face.seam.plane;
        let outside = face.solid.map(|solid| core_geometry::cut(solid, plane));
        let whole = outside.as_ref().unwrap_or(face.cut);
        let section = Section::of(whole, plane, Scalar::MAX)?;
        let printed = face
            .solid
            .and_then(|_| Section::of(face.cut, plane, Scalar::MAX));
        let shell = face.solid.map(|_| Probe::new(face.printed));
        let context = Context {
            frame: section.frame,
            seam: face.seam,
            material: Probe::new(face.solid.unwrap_or(face.printed)),
            shell: shell.zip(printed),
        };
        Some(Self { section, context })
    }

    /// Where `joints`' pegs or magnets go on each piece of the face.
    pub fn find(&self, joints: &Joints) -> PegsFound {
        let mut found = PegsFound {
            placed: Vec::new(),
            refused: Vec::new(),
            asked: 0,
            changes: Vec::new(),
        };
        let section = &self.section;
        let pieces = section.cells_by_piece();
        let largest = pieces.iter().map(Vec::len).max().unwrap_or(0);
        let mut thin = false;
        for cells in &pieces {
            let (count, fixing) = fixing_for(section, cells, joints);
            let (spots, wall_mm) = self.piece_spots(cells, (count, fixing), joints);
            if spots.is_empty() && section.is_scrap(cells, largest) {
                continue;
            }
            found.asked += count;
            thin |= !spots.is_empty() && wall_mm < WALL_MM;
            if spots.is_empty() && count > 0 {
                found.refused.extend(self.refused(cells, &fixing));
            }
            found.placed.extend(spots);
        }
        let pegged = joints.kind != Some(JointKind::Magnets);
        if pegged && !joints.pegs.auto_size {
            found.changes.extend(shortened(&found.placed, joints));
        }
        if thin {
            found.changes.push(Change::ThinWall {
                wall_mm: THIN_WALL_MM,
            });
        }
        if pegged && joints.pegs.keyed && found.placed.len() > 1 {
            let radius_mm = found.placed[0].radius_mm;
            let least_mm = (KEYED_LEAST_MM / 2.0).min(radius_mm);
            found.placed[0].radius_mm = (radius_mm * KEYED_SHARE).max(least_mm);
        }
        found
    }

    /// What one piece of the face takes, and the wall it keeps: of the sizes `fixing` may be,
    /// the widest that fits in as many places as any does.
    fn piece_spots(
        &self,
        cells: &[usize],
        (count, mut fixing): (usize, Fixing),
        joints: &Joints,
    ) -> (Vec<Placed>, Scalar) {
        let magnets = fixing.kind == JointKind::Magnets;
        let shrinks = !magnets && joints.pegs.auto_size;
        let mut best = Vec::new();
        // Half a millimetre narrower each turn, so the loop ends within the sizes' range.
        loop {
            let spots = spread(&self.section, cells, count, fixing.room(), |point| {
                self.context.fit(point, &fixing)
            });
            if spots.len() > best.len() {
                best = spots.into_iter().map(|(_, placed)| placed).collect();
            }
            let radius_mm = fixing.radius_mm - STEP_MM / 2.0;
            if best.is_empty() && magnets && fixing.wall_mm > THIN_WALL_MM {
                fixing.wall_mm = THIN_WALL_MM;
                continue;
            }
            if best.len() >= count || !shrinks || 2.0 * radius_mm < AUTO_DIAMETER_MM.0 {
                return (best, fixing.wall_mm);
            }
            fixing.radius_mm = radius_mm;
            fixing.length_mm = 2.0 * radius_mm * AUTO_LENGTH;
        }
    }

    /// `fixing` as asked, in the widest place of a piece that takes none.
    fn refused(&self, cells: &[usize], fixing: &Fixing) -> Option<Placed> {
        let depth = |cell: &usize| self.section.distance[*cell];
        let widest = cells.iter().max_by(|a, b| depth(a).total_cmp(&depth(b)))?;
        let on_plane = self.context.frame.lift(self.section.point(*widest));
        Some(Placed {
            at: self.context.seam.onto(on_plane),
            radius_mm: fixing.radius_mm,
            length_mm: fixing.length_mm,
            rise_mm: 0.0,
            pillars: [None; 2],
        })
    }

    /// The fixings themselves, as they stand across the seam.
    pub fn shown(&self, joints: &Joints, found: &PegsFound) -> Shown {
        let normal = self.context.frame.normal;
        let bodies = |placed: &[Placed]| {
            let mut mesh = Mesh::default();
            for peg in placed {
                // A pin stands on the seam, a dowel half in either side, a magnet in each.
                let (under, long) = match joints.kind {
                    Some(JointKind::Pins) => (0.0, peg.length_mm),
                    Some(JointKind::Dowels) => (peg.length_mm / 2.0, peg.length_mm),
                    _ => (peg.length_mm, 2.0 * peg.length_mm),
                };
                let from = peg.at - normal * under;
                mesh.append(&shapes::bar(from, normal, peg.radius_mm, long));
            }
            mesh
        };
        Shown {
            stands: bodies(&found.placed),
            refused: bodies(&found.refused),
        }
    }

    /// The pegs, sockets, pillars and loose dowels of what was found.
    pub fn built(&self, joints: &Joints, found: &PegsFound) -> Planned {
        let Some(kind) = joints.kind else {
            return Planned::default();
        };
        built(
            &found.placed,
            kind,
            &self.context.frame,
            clearance(kind, joints),
        )
    }
}

/// The pegs of `placed` shorter than `joints` asks, at the shortest.
fn shortened(placed: &[Placed], joints: &Joints) -> Option<Change> {
    let asked_mm = joints.pegs.length_mm;
    let built_mm = placed
        .iter()
        .map(|peg| peg.length_mm)
        .fold(asked_mm, Scalar::min);
    (built_mm < asked_mm - LENGTH_MM).then_some(Change::Smaller {
        size: Size::PegLength,
        asked_mm,
        built_mm,
    })
}

fn clearance(kind: JointKind, joints: &Joints) -> Scalar {
    match kind {
        JointKind::Magnets => joints.magnets.clearance_mm,
        _ => joints.pegs.clearance_mm,
    }
}

/// What a spot is sounded against: the seam it stands on, the model's material, and in a
/// hollow model its shell with the face the shell was cut to, to tell where a pillar has to
/// carry the socket.
struct Context<'a> {
    frame: Frame,
    seam: &'a Seam,
    material: Probe,
    shell: Option<(Probe, Section)>,
}

impl Context<'_> {
    /// The peg a spot takes, sized to the material either side of it, or `None`.
    fn fit(&self, point: Vec2, fixing: &Fixing) -> Option<Placed> {
        let on_plane = self.frame.lift(point);
        let at = on_plane + self.frame.normal * self.seam.height_at(on_plane);
        let into = [-self.frame.normal, self.frame.normal];
        let rim = fixing.socket_radius();
        let rise_mm = self.seam.rise_round(at, rim);
        let sounded = |direction| self.material.sound(at, (self.seam, direction), rim, false);
        let length_mm = fixing.length_for(into.map(sounded), rise_mm)?;
        let pillars = [LOWER, UPPER].map(|side| {
            let need = fixing.socket_depth(side, length_mm) + WALL_MM;
            self.pillar(point, at, into[side], rim, need)
        });
        Some(Placed {
            at,
            radius_mm: fixing.radius_mm,
            length_mm,
            rise_mm,
            pillars,
        })
    }

    /// How long a pillar has to be under a socket at `at` for the shell to hold it, or
    /// `None` where the shell is already thick enough there, or the model solid.
    fn pillar(
        &self,
        point: Vec2,
        at: Vec3,
        direction: Vec3,
        rim: Scalar,
        need: Scalar,
    ) -> Option<Scalar> {
        let (shell, face) = self.shell.as_ref()?;
        let wide = face.distance_at(point) >= rim + WALL_MM;
        if wide && shell.sound(at, (self.seam, direction), rim, false) >= need {
            return None;
        }
        let most = (self.material).sound(at, (self.seam, direction), rim + WALL_MM, true);
        Some(most + CLEAR_MM)
    }
}

/// The pegs, sockets, pillars and loose dowels for what was placed.
fn built(placed: &[Placed], kind: JointKind, frame: &Frame, clearance_mm: Scalar) -> Planned {
    let mut pegged = Planned::default();
    let into = [-frame.normal, frame.normal];
    for peg in placed {
        let socket_radius = peg.radius_mm + clearance_mm;
        for (side, work) in [(LOWER, &mut pegged.below), (UPPER, &mut pegged.above)] {
            if let Some(length) = peg.pillars[side] {
                let radius = socket_radius + WALL_MM;
                work.pillars
                    .append(&shapes::bar(peg.at, into[side], radius, length));
            }
            if kind == JointKind::Pins && side == LOWER {
                let sink = SINK_MM + peg.rise_mm;
                let pin = shapes::pin(peg.at, frame.normal, peg.radius_mm, peg.length_mm, sink);
                work.pegs.append(&pin);
                continue;
            }
            let fixing = Fixing {
                kind,
                radius_mm: peg.radius_mm,
                length_mm: peg.length_mm,
                clearance_mm,
                wall_mm: WALL_MM,
            };
            let depth = fixing.socket_depth(side, peg.length_mm);
            let clear = CLEAR_MM + peg.rise_mm;
            let socket = shapes::socket(peg.at, into[side], socket_radius, depth, clear);
            work.sockets.append(&socket);
        }
        if kind == JointKind::Dowels {
            pegged.loose.push(Dowel {
                mesh: shapes::dowel(peg.radius_mm, peg.length_mm),
                radius_mm: peg.radius_mm,
            });
        }
    }
    pegged
}
