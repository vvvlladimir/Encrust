pub mod overview;
mod resin;
mod standing;

pub use resin::{KeptResin, kept_resin};
pub use standing::{Astray, astray, bounds};

use crate::i18n::tr;
use core_geometry::{Aabb, Quat, Vec2, Vec3, center_over_area};
use core_plate::PlateFit;
use std::sync::LazyLock;

use printer_profiles::{Catalogue, FrontEdge, PlateInset, PrinterProfile, STANDARD_PRINTER};

/// The build volume the viewport draws and models are placed on, in millimetres.
///
/// Named for the platform, not for what stands on it: what a run cuts and writes is
/// `core_engine::Plate`.
///
/// Plate coordinates put the origin at the front left corner of the plate, so a model
/// standing on it has `z >= 0` and `x`, `y` inside the plate extent. This is the same
/// convention the rasteriser uses, so a model that looks placed here rasterises placed.
#[derive(Debug, Clone, PartialEq)]
pub struct BuildPlate {
    /// The printer this volume belongs to, or `None` until a profile is loaded. Not
    /// having a printer is a state, not a printer called "no printer".
    pub name: Option<String>,
    pub x_mm: f32,
    pub y_mm: f32,
    pub z_mm: f32,
    pub front_edge: FrontEdge,
    /// The band along the edges a model is marked in, though it still slices whole.
    pub inset: PlateInset,
}

impl Default for BuildPlate {
    /// The standard printer's plate under no name, used until a profile is loaded: the one the
    /// command line places on without a printer (ADR 0489).
    fn default() -> Self {
        STANDARD_PLATE.clone()
    }
}

/// Read once: the shipped catalogue is parsed whole to find it.
static STANDARD_PLATE: LazyLock<BuildPlate> = LazyLock::new(|| {
    let catalogue = Catalogue::bundled().unwrap_or_default();
    let standard = catalogue
        .printer(STANDARD_PRINTER)
        .map(|entry| &entry.profile);
    BuildPlate {
        name: None,
        ..BuildPlate::from_profile(standard.unwrap_or(&PrinterProfile::default()))
    }
});

impl BuildPlate {
    pub fn from_profile(profile: &PrinterProfile) -> Self {
        Self {
            name: Some(format!("{} {}", profile.manufacturer, profile.name)),
            x_mm: profile.build_volume.x,
            y_mm: profile.build_volume.y,
            z_mm: profile.build_volume.z,
            front_edge: profile.front_edge,
            inset: profile.plate_inset.unwrap_or_default(),
        }
    }

    /// What to call the plate on screen, which is an invitation while there is no
    /// profile behind it.
    pub fn display_name(&self) -> String {
        self.name
            .clone()
            .unwrap_or_else(|| tr!("plate-select-printer"))
    }

    /// Middle of the plate surface, the point the camera looks at when nothing is loaded.
    pub fn center(&self) -> Vec3 {
        Vec3::new(self.x_mm / 2.0, self.y_mm / 2.0, 0.0)
    }

    /// The turn about Z carrying the plate's `-Y` side onto the machine's front.
    pub fn front_turn(&self) -> Quat {
        Quat::from_rotation_z(self.front_edge.turn_rad())
    }

    /// The low and high corners of the plate inside its inset, where a model stands unmarked.
    pub fn usable_area(&self) -> (Vec2, Vec2) {
        let [low, high] = self.inset.area_mm(self.x_mm, self.y_mm);
        (Vec2::from_array(low), Vec2::from_array(high))
    }

    /// How far `bounds` move to stand over the middle of the usable area, as the maker's
    /// slicer centres a part (ADR 0481).
    pub fn centring(&self, bounds: &Aabb) -> Vec3 {
        let (low, high) = self.usable_area();
        center_over_area(bounds, low, high)
    }

    /// The same corners as what packing a plate works in.
    pub fn plate_area(&self) -> core_plate::PlateArea {
        let (low_mm, high_mm) = self.usable_area();
        core_plate::PlateArea { low_mm, high_mm }
    }

    /// How `bounds`, plate millimetres, sit in the build volume and against the inset.
    pub fn fit(&self, bounds: &Aabb) -> PlateFit {
        let (low, high) = self.usable_area();
        PlateFit::of(
            bounds,
            Vec3::new(self.x_mm, self.y_mm, self.z_mm),
            [low, high],
        )
    }

    /// Longest straight line through the build volume, used to size the default view.
    pub fn diagonal_mm(&self) -> f32 {
        Vec3::new(self.x_mm, self.y_mm, self.z_mm).length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    const SAMPLE: &str = r#"
name = "Test"
manufacturer = "Acme"

[display]
width_px = 100
height_px = 50
width_mm = 10.0
height_mm = 5.0

[build_volume]
x = 10.0
y = 5.0
z = 100.0
"#;

    #[test]
    fn a_profile_sets_the_build_volume() {
        let profile = PrinterProfile::from_toml_str(SAMPLE, Path::new("inline.toml"))
            .expect("the sample profile is valid");
        let plate = BuildPlate::from_profile(&profile);
        assert_eq!(plate.name.as_deref(), Some("Acme Test"));
        assert_eq!((plate.x_mm, plate.y_mm, plate.z_mm), (10.0, 5.0, 100.0));
    }

    #[test]
    fn a_plate_without_a_profile_invites_one() {
        assert_eq!(BuildPlate::default().display_name(), "Select a printer");
    }

    #[test]
    fn a_plate_without_a_profile_is_the_standard_printers_as_the_command_line_takes_it() {
        let catalogue = Catalogue::bundled().expect("the shipped catalogue reads");
        let standard = &catalogue
            .printer(STANDARD_PRINTER)
            .expect("it ships")
            .profile;
        let plate = BuildPlate::default();
        assert_eq!(plate.name, None, "no printer is named");
        assert_eq!(
            plate.usable_area(),
            BuildPlate::from_profile(standard).usable_area(),
            "the stand-in is the standard printer's usable area"
        );
    }

    #[test]
    fn the_center_sits_on_the_plate_surface() {
        let plate = BuildPlate {
            name: None,
            x_mm: 10.0,
            y_mm: 6.0,
            z_mm: 100.0,
            ..BuildPlate::default()
        };
        assert_eq!(plate.center(), Vec3::new(5.0, 3.0, 0.0));
    }

    #[test]
    fn the_diagonal_is_the_box_diagonal() {
        let plate = BuildPlate {
            name: None,
            x_mm: 3.0,
            y_mm: 4.0,
            z_mm: 12.0,
            ..BuildPlate::default()
        };
        // 3-4-12 is a Pythagorean quadruple: the space diagonal is exactly 13.
        assert!((plate.diagonal_mm() - 13.0).abs() < 1e-5);
    }
}
