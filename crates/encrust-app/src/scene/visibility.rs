//! Which models show, and so which a slice of the plate takes.

use super::Scene;

impl Scene {
    /// Hides the picked models, or shows them again when every one of them is hidden.
    pub fn toggle_selected_shown(&mut self) {
        let selected = &self.selected;
        let picked: Vec<_> = self
            .objects
            .iter_mut()
            .filter(|object| selected.contains(&object.id))
            .collect();
        let show = picked.iter().all(|object| !object.visible);
        for object in picked {
            object.visible = show;
        }
    }

    /// Shows every model on the plate being edited.
    pub fn show_all_here(&mut self) {
        for object in self.here_mut() {
            object.visible = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;

    use super::super::fixtures::scene_of_boxes;
    use super::*;

    fn three_boxes() -> Scene {
        scene_of_boxes(&[
            (Vec3::ZERO, Vec3::ONE),
            (Vec3::splat(2.0), Vec3::splat(3.0)),
            (Vec3::splat(4.0), Vec3::splat(5.0)),
        ])
    }

    fn shown(scene: &Scene) -> Vec<bool> {
        scene
            .objects()
            .iter()
            .map(|object| object.visible)
            .collect()
    }

    #[test]
    fn toggling_hides_only_the_picked_models() {
        let mut scene = three_boxes();
        let ids: Vec<_> = scene.objects().iter().map(|object| object.id).collect();
        scene.select_many(&ids[..2]);
        scene.toggle_selected_shown();
        assert_eq!(shown(&scene), [false, false, true]);
    }

    #[test]
    fn a_picked_model_still_shown_makes_toggling_hide_them_all() {
        let mut scene = three_boxes();
        let ids: Vec<_> = scene.objects().iter().map(|object| object.id).collect();
        scene.objects_mut()[0].visible = false;
        scene.select_many(&ids[..2]);
        scene.toggle_selected_shown();
        assert_eq!(shown(&scene), [false, false, true]);
    }

    #[test]
    fn toggling_shows_the_picked_models_when_all_are_hidden() {
        let mut scene = three_boxes();
        let ids: Vec<_> = scene.objects().iter().map(|object| object.id).collect();
        scene.select_many(&ids);
        scene.toggle_selected_shown();
        scene.toggle_selected_shown();
        assert_eq!(shown(&scene), [true, true, true]);
    }

    #[test]
    fn toggling_with_nothing_picked_changes_nothing() {
        let mut scene = three_boxes();
        scene.objects_mut()[1].visible = false;
        scene.clear_selection();
        scene.toggle_selected_shown();
        assert_eq!(shown(&scene), [true, false, true]);
    }

    #[test]
    fn showing_all_brings_back_every_hidden_model() {
        let mut scene = three_boxes();
        for object in scene.objects_mut() {
            object.visible = false;
        }
        scene.show_all_here();
        assert_eq!(shown(&scene), [true, true, true]);
    }

    #[test]
    fn showing_all_leaves_other_plates_hidden() {
        let mut scene = three_boxes();
        let last = scene.objects()[2].id;
        let other = scene.add_plate();
        scene.move_to_plate(last, other);
        scene.show_plate(0);
        for object in scene.objects_mut() {
            object.visible = false;
        }
        scene.show_all_here();
        assert_eq!(shown(&scene), [true, true, false]);
    }
}
