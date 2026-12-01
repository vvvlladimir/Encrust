use core_geometry::{Mesh, Scalar, Vec3};

use crate::band::band;
use crate::fit::{Change, Fit, Shown};
use crate::join::{Planned, Work};
use crate::probe::Probe;
use crate::seam::Seam;
use crate::section::Section;
use crate::settings::{Joints, Key};
use crate::site::Face;
use crate::size::Size;

/// Least resin the groove keeps outside it, mm, and the least a thin wall is let down to
/// before the tongue is narrowed to fit.
const WALL_MM: Scalar = 0.8;
const THIN_WALL_MM: Scalar = 0.4;

/// How far the tongue reaches back into its half, and the groove's cutter starts outside
/// its own, mm.
const SINK_MM: Scalar = 0.1;
const CLEAR_MM: Scalar = 0.5;

/// On a curved seam: the heights a tongue is tried at, as shares of the one asked, and the
/// least width, mm, or half the one asked, a piece of the face has to keep to take one.
const HEIGHTS: [Scalar; 3] = [1.0, 0.75, 0.5];
const LEAST_WIDTH_MM: Scalar = 0.6;

/// Cells across the tongue, at least: a cell's centre reads the edge to within half a
/// cell, so twelve keep a 1.2 mm tongue's width to some 0.1 mm.
const CELLS_ACROSS: Scalar = 12.0;

/// The tongue's field and the groove's over a face, and what of its pieces took one.
struct Fields {
    tongue: Vec<Scalar>,
    groove: Vec<Scalar>,
    /// Whether each piece of the face took one.
    taken: Vec<bool>,
    bare: usize,
    /// The narrowest the tongue is at its widest on any piece, and the least wall outside it.
    width_mm: Scalar,
    wall_mm: Scalar,
}

/// The tongue's field and the groove's over `section`, positive where each stands, on
/// the pieces that take a tongue `least_mm` wide.
fn fields(section: &Section, key: Key, least_mm: Scalar) -> Fields {
    let clearance = key.clearance_mm;
    let pieces = section.cells_by_piece();
    let largest = pieces.iter().map(Vec::len).max().unwrap_or(0);
    // Off every piece the fields stay below zero, as the distance itself is there.
    let mut fields = Fields {
        tongue: section.distance.clone(),
        groove: section.distance.clone(),
        taken: Vec::with_capacity(pieces.len()),
        bare: 0,
        width_mm: key.width_mm,
        wall_mm: WALL_MM,
    };
    let band_of = |distance: Scalar, from: Scalar, to: Scalar| (distance - from).min(to - distance);
    for cells in &pieces {
        let widest = section.widest_mm(cells);
        // A wall too thin for the tongue and both its walls keeps the tongue in its middle.
        let inset = (WALL_MM + clearance)
            .min(widest - key.width_mm / 2.0)
            .max(THIN_WALL_MM + clearance);
        let outer = inset + key.width_mm;
        let mut half_mm: Scalar = 0.0;
        for cell in cells {
            let distance = section.distance[*cell];
            fields.tongue[*cell] = band_of(distance, inset, outer);
            fields.groove[*cell] = band_of(distance, inset - clearance, outer + clearance);
            half_mm = half_mm.max(fields.tongue[*cell]);
        }
        let takes = half_mm > least_mm / 2.0;
        fields.taken.push(takes);
        if takes {
            // Cells read the band's middle to within half a cell either side.
            let full = 2.0 * half_mm + 2.0 * section.cell_mm >= key.width_mm;
            let width_mm = if full { key.width_mm } else { 2.0 * half_mm };
            fields.width_mm = fields.width_mm.min(width_mm);
            fields.wall_mm = fields.wall_mm.min(inset - clearance);
            continue;
        }
        for cell in cells {
            fields.tongue[*cell] = -1.0;
            fields.groove[*cell] = -1.0;
        }
        fields.bare += usize::from(!section.is_scrap(cells, largest));
    }
    fields
}

/// How deep the groove for a tongue goes past the seam, `glue_mm` of it under the tongue, mm.
fn groove_mm(key: Key, glue_mm: Scalar) -> Scalar {
    key.height_mm + key.clearance_mm + glue_mm
}

/// Narrows `section` to where `material` is deep enough over `seam` for a groove `depth_mm`
/// deep and its floor, so it nowhere comes out of a side that leans in.
fn keep_deep(section: &mut Section, (seam, material): (&Seam, &Probe), depth_mm: Scalar) {
    let frame = section.frame;
    section.narrow(|point| {
        let at = seam.onto(frame.lift(point));
        material.depth(at, frame.normal) >= depth_mm + WALL_MM
    });
}

/// From `foot_mm` under `seam` over `at`, a point of its plane, to `top_mm` over it: the foot
/// carried past what the seam rises within `cell_mm`, the top within `round_mm`.
fn stood(
    (seam, at): (&Seam, Vec3),
    (foot_mm, top_mm): (Scalar, Scalar),
    (cell_mm, round_mm): (Scalar, Scalar),
) -> (Scalar, Scalar) {
    let height = seam.height_at(at);
    (
        height - foot_mm - seam.rise_round(at, cell_mm),
        height + top_mm + seam.rise_round(at, round_mm),
    )
}

/// A face read for a key.
pub(crate) struct KeySite<'a> {
    face: Face<'a>,
    /// The model's material, where the seam is curved.
    material: Option<Probe>,
}

/// A key as it goes on a face.
pub(crate) struct KeyFound {
    section: Section,
    asked: Key,
    /// As built, its height what the face is deep enough for and its gap as drawn.
    key: Key,
    glue_mm: Scalar,
    fields: Fields,
}

impl KeyFound {
    pub fn tally(&self) -> Fit {
        let placed = self.fields.taken.iter().filter(|taken| **taken).count();
        let smaller = |size, asked_mm: Scalar, built_mm: Scalar| {
            (placed > 0 && built_mm < asked_mm).then_some(Change::Smaller {
                size,
                asked_mm,
                built_mm,
            })
        };
        let wall_mm = self.fields.wall_mm;
        let thin = placed > 0 && wall_mm < WALL_MM - self.section.cell_mm;
        let changes = [
            smaller(Size::KeyWidth, self.asked.width_mm, self.fields.width_mm),
            smaller(Size::KeyHeight, self.asked.height_mm, self.key.height_mm),
            thin.then_some(Change::ThinWall { wall_mm }),
        ];
        Fit {
            asked: placed + self.fields.bare,
            placed,
            bare: self.fields.bare,
            changes: changes.into_iter().flatten().collect(),
            ..Fit::default()
        }
    }
}

impl<'a> KeySite<'a> {
    pub fn of(face: Face<'a>) -> Self {
        let material = face.seam.is_curved().then(|| Probe::new(face.printed));
        Self { face, material }
    }

    /// Where the key of `joints` goes; none where the cut left no cap.
    pub fn find(&self, joints: &Joints) -> Option<KeyFound> {
        let key = Key {
            clearance_mm: joints.drawn_mm(),
            ..joints.key
        };
        let finest = key.width_mm / CELLS_ACROSS;
        let mut section = Section::of(self.face.cut, self.face.seam.plane, finest)?;
        let (built, fields) = match &self.material {
            Some(material) => self.fitted(&mut section, material, (key, joints.glue_mm)),
            None => (key, fields(&section, key, 0.0)),
        };
        Some(KeyFound {
            section,
            asked: key,
            key: built,
            glue_mm: joints.glue_mm,
            fields,
        })
    }

    /// The tongue a curved seam takes: of the heights tried, the first that leaves fewest
    /// pieces of the face bare, with its fields over `section`.
    fn fitted(
        &self,
        section: &mut Section,
        material: &Probe,
        (key, glue_mm): (Key, Scalar),
    ) -> (Key, Fields) {
        let least_mm = LEAST_WIDTH_MM.min(key.width_mm / 2.0);
        let mut best: Option<(Key, Fields)> = None;
        for share in HEIGHTS {
            let shorter = Key {
                height_mm: key.height_mm * share,
                ..key
            };
            let deep = groove_mm(shorter, glue_mm);
            keep_deep(section, (self.face.seam, material), deep);
            let found = fields(section, shorter, least_mm);
            let done = found.bare == 0;
            if (best.as_ref()).is_none_or(|(_, best)| found.bare < best.bare) {
                best = Some((shorter, found));
            }
            if done {
                break;
            }
        }
        best.unwrap_or_else(|| (key, fields(section, key, least_mm)))
    }

    /// A tongue round the lower half's cut face and the groove in the upper it goes into.
    pub fn built(&self, found: &KeyFound) -> Planned {
        let (key, frame) = (found.key, found.section.frame);
        let (seam, cell_mm) = (self.face.seam, found.section.cell_mm);
        let groove = band(&found.section, &found.fields.groove, |point| {
            let over = (seam, frame.lift(point));
            // The groove's top clears the tongue's a clearance to the side as well as over it.
            let round_mm = key.clearance_mm + cell_mm;
            let deep = groove_mm(key, found.glue_mm);
            stood(over, (CLEAR_MM, deep), (cell_mm, round_mm))
        });
        Planned {
            below: Work {
                pegs: self.tongue(&found.section, &found.fields.tongue, key),
                ..Work::default()
            },
            above: Work {
                sockets: groove,
                ..Work::default()
            },
            loose: Vec::new(),
        }
    }

    fn tongue(&self, section: &Section, field: &[Scalar], key: Key) -> Mesh {
        let (frame, cell_mm) = (section.frame, section.cell_mm);
        band(section, field, |point| {
            let over = (self.face.seam, frame.lift(point));
            stood(over, (SINK_MM, key.height_mm), (cell_mm, 0.0))
        })
    }

    /// The tongue as it stands, and as `asked` where a piece of the face takes none.
    pub fn shown(&self, asked: Key, found: &KeyFound) -> Shown {
        let stands = self.tongue(&found.section, &found.fields.tongue, found.key);
        if found.fields.bare == 0 {
            return Shown {
                stands,
                refused: Mesh::default(),
            };
        }
        let mut section = found.section.clone();
        // The whole face again: what it was narrowed to is what left the piece bare.
        section.narrow(|_| true);
        let mut whole = fields(&section, asked, 0.0).tongue;
        for (cells, taken) in section.cells_by_piece().iter().zip(&found.fields.taken) {
            if *taken {
                for cell in cells {
                    whole[*cell] = -1.0;
                }
            }
        }
        Shown {
            stands,
            refused: self.tongue(&section, &whole, asked),
        }
    }
}
