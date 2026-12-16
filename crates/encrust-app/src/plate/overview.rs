//! The plates of a project laid in rows for the overview, each at its own printer's size,
//! the one in front where it always stands (ADR 0498).

use core_geometry::{Aabb, Vec2, Vec3};

use super::BuildPlate;

/// How far apart two plates stand, as a share of the widest and at least `MIN_GAP_MM`: a
/// model between them is plainly on neither.
const GAP_SHARE: f32 = 0.2;
const MIN_GAP_MM: f32 = 20.0;

/// The whole's width over its depth the overview aims at: a wide window, looking down at a
/// slant, sees depth foreshortened.
const ASPECT: f32 = 2.0;

/// A plate drawn beside the one in front: its index, how far it stands from the one in
/// front, mm, and the build volume of its printer.
#[derive(Debug, Clone, PartialEq)]
pub struct Beside {
    pub plate: u32,
    pub offset: Vec3,
    pub build: BuildPlate,
}

impl Beside {
    /// Whether `point`, plate millimetres of the plate in front, stands over this plate.
    pub fn holds(&self, point: Vec2) -> bool {
        let low = self.offset.truncate();
        let high = low + Vec2::new(self.build.x_mm, self.build.y_mm);
        point.cmpge(low).all() && point.cmple(high).all()
    }

    /// The plate as it stands beside the one in front, floor to the top of its volume.
    pub fn bounds(&self) -> Aabb {
        let size = Vec3::new(self.build.x_mm, self.build.y_mm, self.build.z_mm);
        Aabb::new(self.offset, self.offset + size)
    }
}

/// What is written on a plate in the overview: its number, large, its printer under it and
/// the resin it prints in, where it names one.
#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub offset: Vec3,
    pub build: BuildPlate,
    pub number: String,
    pub resin: Option<String>,
}

impl Tag {
    /// The texts it writes, which have to be laid out before it is drawn.
    pub fn texts(&self) -> Vec<String> {
        let named = [self.number.clone(), self.build.display_name()];
        named.into_iter().chain(self.resin.clone()).collect()
    }
}

/// Every plate but `active`, `builds[plate]` each, laid in plate-bar order in the rows whose
/// whole is nearest `ASPECT`, each plate in the middle of its cell; each row stands in front
/// of the one before. Offsets are from the plate in front, which stays at the origin.
pub fn beside(builds: &[BuildPlate], active: u32) -> Vec<Beside> {
    let widest = builds.iter().map(|build| build.x_mm).fold(0.0, f32::max);
    let gap_mm = (widest * GAP_SHARE).max(MIN_GAP_MM);
    let Some(grid) = (1..=builds.len())
        .map(|columns| Grid::of(builds, columns, gap_mm))
        .min_by(|a, b| a.off_aspect().total_cmp(&b.off_aspect()))
    else {
        return Vec::new();
    };
    let origin = grid.at(builds, (active as usize).min(builds.len() - 1));
    (builds.iter().enumerate())
        .filter(|(index, _)| *index as u32 != active)
        .map(|(index, build)| Beside {
            plate: index as u32,
            offset: grid.at(builds, index) - origin,
            build: build.clone(),
        })
        .collect()
}

/// Plates in rows of `columns`: where each column starts and how wide it is, where each row
/// starts at the front and how deep it is, mm.
struct Grid {
    columns: usize,
    xs: Vec<(f32, f32)>,
    ys: Vec<(f32, f32)>,
}

impl Grid {
    fn of(builds: &[BuildPlate], columns: usize, gap_mm: f32) -> Self {
        let widest_in = |column: usize| {
            (builds.iter().skip(column).step_by(columns)).fold(0.0, |most, b| b.x_mm.max(most))
        };
        let deepest_in = |row: usize| {
            (builds.iter().skip(row * columns).take(columns)).fold(0.0, |most, b| b.y_mm.max(most))
        };
        let xs = (0..columns)
            .scan(0.0, |next, column| {
                let start = *next;
                *next += widest_in(column) + gap_mm;
                Some((start, widest_in(column)))
            })
            .collect();
        // A row in front stands its own depth and a gap before the row behind it.
        let ys = (0..builds.len().div_ceil(columns))
            .scan(0.0, |front, row| {
                if row > 0 {
                    *front -= deepest_in(row) + gap_mm;
                }
                Some((*front, deepest_in(row)))
            })
            .collect();
        Self { columns, xs, ys }
    }

    /// How far the whole's width over its depth is from `ASPECT`, as a log so that twice as
    /// wide and twice as deep are as far.
    fn off_aspect(&self) -> f32 {
        let (Some(&(right, last_w)), Some(&(_, back_d)), Some(&(front, _))) =
            (self.xs.last(), self.ys.first(), self.ys.last())
        else {
            return f32::INFINITY;
        };
        let (width, depth) = (right + last_w, back_d - front);
        (width / depth.max(f32::EPSILON) / ASPECT).ln().abs()
    }

    /// The front left corner of plate `index`, `builds[index]`, in the middle of its cell.
    fn at(&self, builds: &[BuildPlate], index: usize) -> Vec3 {
        let ((x, width), (y, depth)) =
            (self.xs[index % self.columns], self.ys[index / self.columns]);
        let build = &builds[index];
        Vec3::new(
            x + (width - build.x_mm) / 2.0,
            y + (depth - build.y_mm) / 2.0,
            0.0,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wide(x_mm: f32) -> BuildPlate {
        BuildPlate {
            x_mm,
            y_mm: 100.0,
            z_mm: 200.0,
            ..BuildPlate::default()
        }
    }

    #[test]
    fn three_plates_stand_two_in_a_row_and_the_third_in_front() {
        let laid = beside(&[wide(100.0), wide(200.0), wide(150.0)], 0);
        // 40 mm apart, a fifth of the widest; the first column is as wide as the third plate,
        // and the first stands 25 mm into it.
        assert_eq!(
            laid[0].offset,
            Vec3::new(165.0, 0.0, 0.0),
            "beside the first, 150 + 40 - 25"
        );
        assert_eq!(
            laid[1].offset,
            Vec3::new(-25.0, -140.0, 0.0),
            "in front of the first"
        );
    }

    #[test]
    fn a_narrow_plate_stands_in_the_middle_of_its_column() {
        let laid = beside(&[wide(100.0), wide(100.0), wide(200.0)], 2);
        assert_eq!(
            laid[0].offset,
            Vec3::new(50.0, 140.0, 0.0),
            "behind the wide plate, 50 mm in from either side"
        );
    }

    #[test]
    fn deep_plates_stand_in_one_row() {
        let deep = BuildPlate {
            y_mm: 400.0,
            ..wide(100.0)
        };
        let laid = beside(&vec![deep; 4], 0);
        assert!(
            laid.iter().all(|plate| plate.offset.y == 0.0),
            "460 by 400 mm in a row is nearer twice as wide as deep than 220 by 820 in two"
        );
    }

    #[test]
    fn small_plates_stand_no_closer_than_the_least_gap() {
        let laid = beside(&[wide(50.0), wide(50.0)], 0);
        assert_eq!(
            laid[0].offset.x,
            50.0 + MIN_GAP_MM,
            "two plates stand in one row"
        );
    }

    #[test]
    fn a_point_over_a_plate_beside_is_held_by_it_and_the_gap_by_none() {
        let laid = beside(&[wide(100.0), wide(100.0)], 0);
        assert!(
            laid[0].holds(Vec2::new(130.0, 50.0)),
            "10 mm onto the second plate"
        );
        assert!(!laid[0].holds(Vec2::new(110.0, 50.0)), "in the gap");
    }
}
