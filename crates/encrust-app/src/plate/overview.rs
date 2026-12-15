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

/// Every plate but `active` laid in plate-bar order along X, front edges in line, each
/// `builds[plate]` wide; offsets are from the plate in front, which stays at the origin.
pub fn beside(builds: &[BuildPlate], active: u32) -> Vec<Beside> {
    let widest = builds.iter().map(|build| build.x_mm).fold(0.0, f32::max);
    let gap_mm = (widest * GAP_SHARE).max(MIN_GAP_MM);
    let starts: Vec<f32> = builds
        .iter()
        .scan(0.0, |next, build| {
            let start = *next;
            *next += build.x_mm + gap_mm;
            Some(start)
        })
        .collect();
    let origin = starts.get(active as usize).copied().unwrap_or(0.0);
    (builds.iter().zip(starts).enumerate())
        .filter(|(index, _)| *index as u32 != active)
        .map(|(index, (build, start))| Beside {
            plate: index as u32,
            offset: Vec3::new(start - origin, 0.0, 0.0),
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
    fn the_plates_stand_in_bar_order_the_one_in_front_at_the_origin() {
        let laid = beside(&[wide(100.0), wide(200.0), wide(150.0)], 1);
        // The widest is 200 mm, so the plates stand 40 mm apart.
        assert_eq!(laid.len(), 2, "every plate but the one in front");
        assert_eq!(laid[0].plate, 0);
        assert_eq!(
            laid[0].offset,
            Vec3::new(-140.0, 0.0, 0.0),
            "100 mm wide and 40 apart"
        );
        assert_eq!(laid[1].plate, 2);
        assert_eq!(
            laid[1].offset,
            Vec3::new(240.0, 0.0, 0.0),
            "200 mm wide and 40 apart"
        );
    }

    #[test]
    fn small_plates_stand_no_closer_than_the_least_gap() {
        let laid = beside(&[wide(50.0), wide(50.0)], 0);
        assert_eq!(laid[0].offset.x, 50.0 + MIN_GAP_MM);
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
