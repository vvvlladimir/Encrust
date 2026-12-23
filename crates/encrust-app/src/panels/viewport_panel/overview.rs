//! The overview: every plate of the project beside the one in front, a click on one bringing
//! it to the front and a model moved over one set down on it (ADR 0498).

use core_geometry::{Aabb, Ray, Scalar, Vec2, Vec3, raycast_placed};

use super::*;
use crate::pick::ray_through;
use crate::plate::overview::{self, Beside, Tag};

/// The plates drawn beside the one in front: none while the overview is off or the project
/// has one plate.
pub(crate) fn beside(window: &Window) -> Vec<Beside> {
    let scene = &window.doc.scene;
    if !window.view.options.all_plates || scene.plates().len() < 2 {
        return Vec::new();
    }
    overview::beside(&builds(window), scene.active_plate())
}

/// Each plate's build volume: its printer's, or the one in front's where the catalogue has
/// none of the id it names.
fn builds(window: &Window) -> Vec<BuildPlate> {
    let scene = &window.doc.scene;
    let catalogue = &window.machine.slicing.catalogue;
    (scene.plates().iter().enumerate())
        .map(|(index, plate)| {
            let own = (index as u32 != scene.active_plate())
                .then(|| catalogue.printer(plate.entry.printer.as_deref()?).ok())
                .flatten();
            own.map_or_else(
                || window.doc.plate.clone(),
                |entry| BuildPlate::from_profile(&entry.profile),
            )
        })
        .collect()
}

/// Turns the overview on, the camera taking in every plate, or off, the camera back on the
/// plate in front.
pub fn toggle_all_plates(window: &mut Window) {
    let options = &mut window.view.options;
    options.all_plates = !options.all_plates;
    window.view.turn = None;
    let laid = beside(window);
    let plate = &window.doc.plate;
    if laid.is_empty() {
        frame_view(&window.doc.scene, plate, &mut window.view.camera);
        return;
    }
    let front = Aabb::new(Vec3::ZERO, Vec3::new(plate.x_mm, plate.y_mm, plate.z_mm));
    let every = (laid.iter().map(Beside::bounds)).fold(front, |all, one| {
        Aabb::new(all.mins.min(one.mins), all.maxs.max(one.maxs))
    });
    window.view.camera.frame(&every);
}

/// Brings a plate beside that is clicked to the front, its model under the cursor picked and
/// the view held. Answers whether it took the click; the plate in front's is the tool's.
pub(super) fn click(window: &mut Window, rect: egui::Rect, cursor: egui::Pos2) -> bool {
    let laid = beside(window);
    let Some(ray) = ray_through(&window.view.camera, rect, cursor).filter(|_| !laid.is_empty())
    else {
        return false;
    };
    let scene = &window.doc.scene;
    let in_front = nearest_model(scene, scene.active_plate(), &ray).map(|(_, at)| at);
    let under = laid
        .iter()
        .filter_map(|plate| under_cursor(scene, plate, &ray));
    let Some((plate, picked, at)) = under.min_by(|a, b| a.2.total_cmp(&b.2)) else {
        return false;
    };
    if in_front.is_some_and(|front| front < at) {
        return false;
    }
    window.view.camera.target -= plate.offset;
    window.doc.scene.show_plate(plate.plate);
    window.doc.scene.select(picked);
    true
}

/// The model of `plate` under `ray`, or else its floor, and how far along the ray.
fn under_cursor<'a>(
    scene: &Scene,
    plate: &'a Beside,
    ray: &Ray,
) -> Option<(&'a Beside, Option<ObjectId>, Scalar)> {
    let shifted = Ray::new(ray.origin - plate.offset, ray.direction);
    if let Some((id, at)) = nearest_model(scene, plate.plate, &shifted) {
        return Some((plate, Some(id), at));
    }
    let at = (shifted.direction.z != 0.0).then(|| -shifted.origin.z / shifted.direction.z)?;
    let floor = (ray.origin + ray.direction * at).truncate();
    (at > 0.0 && plate.holds(floor)).then_some((plate, None, at))
}

/// The visible model of `plate` nearest along `ray`, in that plate's own millimetres.
fn nearest_model(scene: &Scene, plate: u32, ray: &Ray) -> Option<(ObjectId, Scalar)> {
    scene
        .printable(plate)
        .filter_map(|object| {
            let (surface, bvh) = object.support_surface();
            let hit = raycast_placed(surface, bvh, object.transform, ray)?;
            Some((object.id, hit.distance))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

/// Sets each picked model moved off the plate in front and over a plate beside down on that
/// plate, where it stands; what is between the plates stays where it was put.
pub(super) fn set_down(window: &mut Window) {
    let laid = beside(window);
    let plate = &window.doc.plate;
    let front =
        |at: Vec2| at.cmpge(Vec2::ZERO).all() && at.cmple(Vec2::new(plate.x_mm, plate.y_mm)).all();
    let scene = &mut window.doc.scene;
    for id in scene.selection().to_vec() {
        let Some(middle) = scene.get(id).and_then(|object| object.world_bounds()) else {
            continue;
        };
        let middle = middle.center().truncate();
        let Some(onto) = laid
            .iter()
            .find(|beside| !front(middle) && beside.holds(middle))
        else {
            continue;
        };
        if let Some(object) = scene.get_mut(id) {
            object.transform.translation -= onto.offset;
        }
        scene.move_to_plate(id, onto.plate);
    }
}

/// What is written on each plate, the one in front with the rest: none while the overview
/// draws no plate beside it.
pub(crate) fn tags(window: &Window) -> Vec<Tag> {
    let laid = beside(window);
    if laid.is_empty() {
        return Vec::new();
    }
    let resins: Vec<Option<String>> = crate::profiles::plate_machine_names(window)
        .into_iter()
        .map(|(_, resin)| resin)
        .collect();
    let active = window.doc.scene.active_plate();
    let front = Beside {
        plate: active,
        offset: Vec3::ZERO,
        build: window.doc.plate.clone(),
    };
    std::iter::once(front)
        .chain(laid)
        .map(|plate| Tag {
            offset: plate.offset,
            number: (plate.plate + 1).to_string(),
            resin: resins.get(plate.plate as usize).cloned().flatten(),
            build: plate.build,
        })
        .collect()
}

/// After the plate bar brought another plate to the front while `was` stood there: the view
/// first held where it stood, then flown over the plate now in front, as it looks on it.
pub fn fly_to_front(ui: &egui::Ui, window: &mut Window, was: u32) {
    if let Some((held, to)) = flight_to_front(window, was) {
        window.view.camera = held;
        super::marks::fly(ui, window, to);
    }
}

/// The camera holding the view on `was`, now beside the plate in front, and the camera over
/// the middle of that plate; none while the overview is off.
fn flight_to_front(window: &Window, was: u32) -> Option<(OrbitCamera, OrbitCamera)> {
    let old = beside(window)
        .into_iter()
        .find(|plate| plate.plate == was)?;
    let camera = window.view.camera;
    let held = OrbitCamera {
        target: camera.target + old.offset,
        ..camera
    };
    let to = OrbitCamera {
        target: window.doc.plate.center(),
        ..camera
    };
    Some((held, to))
}

#[cfg(test)]
mod tests;
