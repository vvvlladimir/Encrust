//! A rail across a flat cut face and the groove the other half slides along it by; see
//! `docs/design/joints.md`, "The dovetail".

use core_geometry::{Mesh, Scalar, Vec2, Vec3};

use crate::fit::{Change, Fit, Shown};
use crate::fixing::{CLEAR_MM, SINK_MM, WALL_MM};
use crate::join::{Planned, Work};
use crate::probe::Probe;
use crate::section::Section;
use crate::settings::Joints;
use crate::site::Face;
use crate::size::Size;

mod profile;

use profile::Rail;

/// The depths a rail is tried at, as shares of the one asked.
const DEPTHS: [Scalar; 3] = [1.0, 0.75, 0.5];
/// The groove's walls run along at least this share of the rail.
const WALLED_SHARE: Scalar = 0.5;
/// The middle of the rail the upper half has to be deep enough over, as a share of it, and
/// the places along it that is sounded at.
const DEEP_SHARE: Scalar = 0.6;
const SOUNDED: usize = 16;

/// A rail as it goes across the face: how far off the frame's origin it runs, from where to
/// where along it, and how deep.
#[derive(Debug, Clone, Copy)]
struct Laid {
    off_mm: Scalar,
    from_mm: Scalar,
    to_mm: Scalar,
    rail: Rail,
}

/// A face read for a dovetail.
pub(crate) struct DovetailSite<'a> {
    section: Section,
    face: Face<'a>,
    material: Probe,
    pieces: Vec<Vec<usize>>,
}

/// The rails across a face, and what of its pieces they join.
pub(crate) struct DovetailFound {
    along: Vec2,
    laid: Vec<Laid>,
    refused: Vec<Laid>,
    asked: usize,
    placed: usize,
    asked_mm: Scalar,
}

impl DovetailFound {
    pub fn tally(&self) -> Fit {
        let built_mm = (self.laid.iter())
            .map(|laid| laid.rail.depth_mm)
            .fold(self.asked_mm, Scalar::min);
        let shallower = (built_mm < self.asked_mm).then_some(Change::Smaller {
            size: Size::DovetailDepth,
            asked_mm: self.asked_mm,
            built_mm,
        });
        Fit {
            asked: self.asked,
            placed: self.placed,
            bare: self.asked - self.placed,
            changes: shallower.into_iter().collect(),
            ..Fit::default()
        }
    }
}

impl<'a> DovetailSite<'a> {
    /// `face` read, or none where the cut left no cap.
    pub fn of(face: Face<'a>) -> Option<Self> {
        let plane = face.seam.plane;
        let outside = face.solid.map(|solid| core_geometry::cut(solid, plane));
        let section = Section::of(outside.as_ref().unwrap_or(face.cut), plane, Scalar::MAX)?;
        let all = section.cells_by_piece();
        let largest = all.iter().map(Vec::len).max().unwrap_or(0);
        let mut pieces: Vec<Vec<usize>> = (all.into_iter())
            .filter(|cells| !section.is_scrap(cells, largest))
            .collect();
        pieces.sort_by_key(|cells| std::cmp::Reverse(cells.len()));
        Some(Self {
            section,
            material: Probe::new(face.solid.unwrap_or(face.printed)),
            face,
            pieces,
        })
    }

    /// The rails that join the pieces of the face, the largest piece first: each through the
    /// widest place of a piece no rail yet runs over.
    pub fn find(&self, joints: &Joints) -> DovetailFound {
        let dovetail = joints.dovetail;
        let turn = Vec2::from_angle(dovetail.direction_deg.to_radians());
        let along = turn.rotate(self.long_way());
        let mut found = DovetailFound {
            along,
            laid: Vec::new(),
            refused: Vec::new(),
            asked: self.pieces.len(),
            placed: 0,
            asked_mm: dovetail.depth_mm,
        };
        let wide = self.widths(along);
        let mut joined = vec![false; self.pieces.len()];
        for at in 0..self.pieces.len() {
            if joined[at] {
                continue;
            }
            let rail = Rail::of(&dovetail, joints);
            match self.laid_across(at, (along, &wide), rail, &found.laid) {
                Some((laid, over)) => {
                    for piece in over {
                        joined[piece] = true;
                    }
                    found.laid.push(laid);
                }
                None => found.refused.extend(self.unfitted(at, along, rail)),
            }
        }
        found.placed = joined.iter().filter(|joined| **joined).count();
        found
    }

    /// Unit, the way the largest piece of the face is longest.
    fn long_way(&self) -> Vec2 {
        let cells = self.pieces.first().map_or(&[][..], Vec::as_slice);
        let count = cells.len().max(1) as Scalar;
        let points = || cells.iter().map(|cell| self.section.point(*cell));
        let middle = points().sum::<Vec2>() / count;
        let (mut xx, mut xy, mut yy) = (0.0, 0.0, 0.0);
        for point in points() {
            let off = point - middle;
            xx += off.x * off.x;
            xy += off.x * off.y;
            yy += off.y * off.y;
        }
        // The longer axis of the ellipse of second moments.
        Vec2::from_angle(Scalar::atan2(2.0 * xy, xx - yy) / 2.0)
    }

    /// The widest place of piece `at`, where a rail over it runs.
    fn widest(&self, at: usize) -> Option<Vec2> {
        let depth = |cell: &usize| self.section.distance[*cell];
        let cells = &self.pieces[at];
        let widest = cells.iter().max_by(|a, b| depth(a).total_cmp(&depth(b)))?;
        Some(self.section.point(*widest))
    }

    /// A rail along `along` over piece `at`, as deep as the half over it lets it be, with
    /// every piece it joins; none where it fits none, or would cut into a piece it does not.
    fn laid_across(
        &self,
        at: usize,
        (along, wide): (Vec2, &[(Scalar, Scalar)]),
        rail: Rail,
        others: &[Laid],
    ) -> Option<(Laid, Vec<usize>)> {
        let side = across(along);
        let off_mm = self.widest(at)?.dot(side);
        DEPTHS.into_iter().find_map(|share| {
            let rail = rail.at_depth(rail.depth_mm * share);
            let apart = |other: &Laid| {
                (other.off_mm - off_mm).abs() >= rail.half_mm() + other.rail.half_mm()
            };
            if !others.iter().all(apart) {
                return None;
            }
            let mut laid = Laid {
                off_mm,
                from_mm: Scalar::MAX,
                to_mm: Scalar::MIN,
                rail,
            };
            let mut over = Vec::new();
            for (piece, (low, high)) in wide.iter().enumerate() {
                // A piece off to the side is not walked cell by cell for a rail it never meets.
                if off_mm + rail.half_mm() < *low || off_mm - rail.half_mm() > *high {
                    continue;
                }
                let Some((from, to)) = self.span(piece, along, (off_mm, rail.half_mm())) else {
                    continue;
                };
                if !self.takes(piece, along, &laid) {
                    return None;
                }
                (laid.from_mm, laid.to_mm) = (laid.from_mm.min(from), laid.to_mm.max(to));
                over.push(piece);
            }
            over.contains(&at).then_some((laid, over))
        })
    }

    /// How far off the frame's origin, square to `along`, each piece starts and ends.
    fn widths(&self, along: Vec2) -> Vec<(Scalar, Scalar)> {
        let side = across(along);
        let width = |cells: &Vec<usize>| {
            (cells.iter())
                .map(|cell| self.section.point(*cell).dot(side))
                .fold((Scalar::MAX, Scalar::MIN), |(low, high), at| {
                    (low.min(at), high.max(at))
                })
        };
        self.pieces.iter().map(width).collect()
    }

    /// From where to where along `along` piece `piece` is within `half_mm` of the line
    /// `off_mm` off the frame's origin; none where it is nowhere.
    fn span(
        &self,
        piece: usize,
        along: Vec2,
        (off_mm, half_mm): (Scalar, Scalar),
    ) -> Option<(Scalar, Scalar)> {
        let side = across(along);
        (self.pieces[piece].iter())
            .map(|cell| self.section.point(*cell))
            .filter(|point| (point.dot(side) - off_mm).abs() <= half_mm)
            .map(|point| point.dot(along))
            .fold(None, |span: Option<(Scalar, Scalar)>, at| match span {
                Some((from, to)) => Some((from.min(at), to.max(at))),
                None => Some((at, at)),
            })
    }

    /// Whether piece `piece` has room for the rail: a wall along most of it either side of the
    /// groove, and depth for it over its middle.
    fn takes(&self, piece: usize, along: Vec2, laid: &Laid) -> bool {
        let length = |off_mm: Scalar| {
            let band = (off_mm, self.section.cell_mm);
            (self.span(piece, along, band)).map_or(0.0, |(from, to)| to - from)
        };
        let (middle, half) = (length(laid.off_mm), laid.rail.half_mm());
        let walled = [-half, half]
            .iter()
            .all(|side| length(laid.off_mm + side) >= WALLED_SHARE * middle);
        walled && middle >= laid.rail.width_mm && self.is_deep(piece, along, laid)
    }

    fn is_deep(&self, piece: usize, along: Vec2, laid: &Laid) -> bool {
        let Some((from, to)) = self.span(piece, along, (laid.off_mm, self.section.cell_mm)) else {
            return false;
        };
        let (middle, reach) = (f32::midpoint(from, to), (to - from) / 2.0 * DEEP_SHARE);
        let need = laid.rail.groove_mm() + WALL_MM;
        let (frame, side) = (self.section.frame, across(along));
        (0..SOUNDED).all(|step| {
            let share = 2.0 * step as Scalar / (SOUNDED - 1) as Scalar - 1.0;
            let top = laid.rail.top_mm() / 2.0;
            [-top, 0.0, top].iter().all(|off| {
                let point = along * (middle + reach * share) + side * (laid.off_mm + off);
                let gap = self.section.distance_at(point) < 0.0;
                gap || self.material.depth(frame.lift(point), frame.normal) >= need
            })
        })
    }

    /// The rail as asked over a piece that takes none.
    fn unfitted(&self, at: usize, along: Vec2, rail: Rail) -> Option<Laid> {
        let off_mm = self.widest(at)?.dot(across(along));
        let (from_mm, to_mm) = self.span(at, along, (off_mm, self.section.cell_mm))?;
        Some(Laid {
            off_mm,
            from_mm,
            to_mm,
            rail,
        })
    }

    /// `laid` as a bar of `outline`, across and up, from `from_mm` to `to_mm` along it.
    fn bar(&self, along: Vec2, laid: &Laid, outline: &[Vec2], ends: (Scalar, Scalar)) -> Mesh {
        let frame = self.section.frame;
        let up = frame.normal;
        let run = frame.u * along.x + frame.v * along.y;
        let side = up.cross(run);
        let origin = frame.origin + side * laid.off_mm;
        let lift =
            |point: Vec2, at: Scalar| -> Vec3 { origin + run * at + side * point.x + up * point.y };
        profile::bar(outline, lift, ends)
    }

    /// The rail, cut to the model's outside so it ends flush with it, and its groove.
    pub fn built(&self, found: &DovetailFound) -> Planned {
        let mut planned = Planned::default();
        let hollow = self.face.solid.is_some();
        // The groove runs out of the model both ways, so the rail can slide out of it.
        let far = (self.face.printed.aabb()).map_or(0.0, |bounds| {
            let from = self.section.frame.origin;
            from.distance(bounds.center()) + bounds.half_extents().length() + CLEAR_MM
        });
        for laid in &found.laid {
            let rail = &laid.rail;
            let past = rail.depth_mm + CLEAR_MM;
            let ends = (laid.from_mm - past, laid.to_mm + past);
            let bar = |outline: &[Vec2], ends| self.bar(found.along, laid, outline, ends);
            let (below, above): (&mut Work, &mut Work) = (&mut planned.below, &mut planned.above);
            below.pillars.append(&bar(&rail.tail(hollow), ends));
            if hollow {
                above.pillars.append(&bar(&rail.block(), ends));
            }
            above.sockets.append(&bar(&rail.groove(), (-far, far)));
        }
        planned
    }

    /// The rails as they stand, and as asked over the pieces that take none.
    pub fn shown(&self, found: &DovetailFound) -> Shown {
        let bodies = |laid: &[Laid]| {
            let mut mesh = Mesh::default();
            for laid in laid {
                let ends = (laid.from_mm, laid.to_mm);
                mesh.append(&self.bar(found.along, laid, &laid.rail.tail(false), ends));
            }
            mesh
        };
        Shown {
            stands: bodies(&found.laid),
            refused: bodies(&found.refused),
        }
    }
}

/// Unit, square to `along`, anticlockwise of it.
fn across(along: Vec2) -> Vec2 {
    along.perp()
}

/// How far a rail's root reaches into its half, mm.
const ROOT_MM: Scalar = SINK_MM;
