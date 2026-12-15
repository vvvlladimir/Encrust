//! The plates of a project laid in a row for the overview, each at its own printer's size,
//! the one in front where it always stands (ADR 0496).

use core_geometry::{Aabb, Vec2, Vec3};

use super::BuildPlate;

/// How far apart two plates stand, as a share of the widest and at least `MIN_GAP_MM`: a
/// model between them is plainly on neither.
const GAP_SHARE: f32 = 0.2;
const MIN_GAP_MM: f32 = 20.0;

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

/// What is written on a plate in the overview: its number, large, and its printer under it.
#[derive(Debug, Clone, PartialEq)]
pub struct Tag {
    pub offset: Vec3,
    pub build: BuildPlate,
    pub number: String,
}

impl Tag {
    /// The texts it writes, which have to be laid out before it is drawn.
    pub fn texts(&self) -> [String; 2] {
        [self.number.clone(), self.build.display_name()]
    }
}

/// Every plate but `active`, `builds[plate]` each, laid in plate-bar order in rows of
/// ⌈√n⌉, so the whole stays near a square; each row stands in front of the one before.
/// Offsets are from the plate in front, which stays at the origin.
pub fn beside(builds: &[BuildPlate], active: u32) -> Vec<Beside> {
    let widest = builds.iter().map(|build| build.x_mm).fold(0.0, f32::max);
    let gap_mm = (widest * GAP_SHARE).max(MIN_GAP_MM);
    let columns = (builds.len() as f32).sqrt().ceil().max(1.0) as usize;
    let widest_in = |column: usize| {
        (builds.iter().skip(column).step_by(columns)).fold(0.0, |most, build| build.x_mm.max(most))
    };
    let deepest_in = |row: usize| {
        (builds.iter().skip(row * columns).take(columns))
            .fold(0.0, |most, build| build.y_mm.max(most))
    };
    let xs: Vec<f32> = (0..columns)
        .scan(0.0, |next, column| {
            let start = *next;
            *next += widest_in(column) + gap_mm;
            Some(start)
        })
        .collect();
    // A row in front stands its own depth and a gap before the row behind it.
    let ys: Vec<f32> = (0..builds.len().div_ceil(columns))
        .scan(0.0, |front, row| {
            if row > 0 {
                *front -= deepest_in(row) + gap_mm;
            }
            Some(*front)
        })
        .collect();
    let at = |index: usize| Vec3::new(xs[index % columns], ys[index / columns], 0.0);
    let origin = at((active as usize).min(builds.len().saturating_sub(1)));
    (builds.iter().enumerate())
        .filter(|(index, _)| *index as u32 != active)
        .map(|(index, build)| Beside {
            plate: index as u32,
            offset: at(index) - origin,
            build: build.clone(),
        })
        .collect()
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
        // 40 mm apart, a fifth of the widest; the first column is as wide as the third plate.
        assert_eq!(
            laid[0].offset,
            Vec3::new(190.0, 0.0, 0.0),
            "beside the first, 150 + 40"
        );
        assert_eq!(
            laid[1].offset,
            Vec3::new(0.0, -140.0, 0.0),
            "in front of the first"
        );
    }

    #[test]
    fn the_seventh_plate_starts_the_third_row() {
        let laid = beside(&vec![wide(100.0); 7], 0);
        let rows: Vec<f32> = laid.iter().map(|plate| plate.offset.y).collect();
        assert_eq!(rows, [0.0, 0.0, -120.0, -120.0, -120.0, -240.0]);
    }

    #[test]
    fn the_plate_in_front_stays_at_the_origin() {
        let laid = beside(&[wide(100.0), wide(100.0), wide(100.0)], 2);
        assert_eq!(
            laid[0].offset,
            Vec3::new(0.0, 120.0, 0.0),
            "the first stands behind it"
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
