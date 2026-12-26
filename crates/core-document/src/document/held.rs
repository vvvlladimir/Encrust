//! The support group a run takes up on the plate, and who else on it stands in that group.

use core_edit::ObjectId;
use core_engine::project::{AutoSizing, Group, ObjectState, OwnSupportState};
use printer_profiles::{AutoProfile, SupportProfile};

use super::Document;

impl Document {
    /// Takes `group` up in hand in place of the plate's group of its name; answers its number.
    /// One naming no link keeps the one it replaces: what differs is the plate's edit (ADR 0468).
    pub(super) fn hold_group(&mut self, mut group: Group) -> u16 {
        let supports = &mut self.project.manifest.supports;
        let named =
            (supports.groups.iter()).position(|held| held.profile.name == group.profile.name);
        let at = if let Some(at) = named {
            let replaced = &mut supports.groups[at];
            if group.link.is_none() {
                group.link = replaced.link.take();
            }
            *replaced = group;
            at
        } else {
            supports.groups.push(group);
            supports.groups.len() - 1
        };
        supports.active = at as u16;
        supports.active
    }

    /// Takes `group` up in hand for object `id` alone: every other object standing in the group
    /// keeps the profile it was built to as its own; the raft is left alone (ADR 0253).
    pub fn hold_group_for(&mut self, id: ObjectId, group: Group) -> u16 {
        let held = (self.project.manifest.supports.groups.iter())
            .find(|held| held.profile.name == group.profile.name)
            .map(|held| held.profile.clone());
        let profile = group.profile.clone();
        let at = self.hold_group(group);
        if let Some(held) = held.filter(|held| *held != profile) {
            for object in &mut self.project.manifest.objects {
                keep_as_own(object, at, &held);
            }
        }
        if let Some(index) = self.index_of(id) {
            self.project.manifest.objects[index]
                .own_supports
                .retain(|own| own.group != at);
        }
        at
    }

    /// Stands object `id` alone on the raft of `profile`, as a profile named for it brings one;
    /// a profile with no raft takes the plate's off it.
    pub fn stand_on_raft_of(&mut self, id: ObjectId, profile: &SupportProfile) {
        let plate_raft = self.project.manifest.supports.raft;
        if let Some(index) = self.index_of(id) {
            let object = &mut self.project.manifest.objects[index];
            let stands_on = object.own_raft.or(plate_raft);
            let has_raft = stands_on.is_some_and(|raft| raft.enabled);
            if (profile.raft.enabled || has_raft) && stands_on != Some(profile.raft) {
                object.own_raft = Some(profile.raft);
            }
        }
    }

    /// Sizes the plate's automatic supports by `auto`, unless the plate keeps a sizing of its own.
    pub fn hold_sizing(&mut self, auto: &AutoProfile) {
        let sizing = &mut self.project.manifest.supports.sizing;
        sizing.get_or_insert_with(|| AutoSizing {
            on: true,
            profile: auto.clone(),
        });
    }
}

/// Keeps `profile` as `object`'s own for `group`, where it stands in it and has none.
fn keep_as_own(object: &mut ObjectState, group: u16, profile: &SupportProfile) {
    let held = &object.supports;
    let mut trees = held.frozen.iter().chain(&held.grown);
    let stands = held.points.iter().any(|point| point.group == group)
        || trees.any(|tree| tree.group() == group || tree.tip_groups().any(|tip| tip == group));
    if stands && object.own_supports.iter().all(|own| own.group != group) {
        object.own_supports.push(OwnSupportState {
            group,
            profile: profile.clone(),
        });
    }
}

#[cfg(test)]
mod tests {
    use core_geometry::Vec3;
    use core_supports::SupportPoint;

    use super::*;
    use crate::fixtures::heap;

    fn group(tip_mm: f32, raft: bool) -> Group {
        let mut profile = SupportProfile {
            name: "Medium".to_owned(),
            ..SupportProfile::default()
        };
        profile.tip.contact_diameter_mm = tip_mm;
        profile.raft.enabled = raft;
        Group {
            name: profile.name.clone(),
            profile,
            link: None,
        }
    }

    /// Two cubes, each with a contact of a group of 0.4 mm tips.
    fn both_standing() -> Document {
        let mut document = heap(2, 10.0);
        let at = document.hold_group(group(0.4, false));
        for object in &mut document.project.manifest.objects {
            object.own_supports.clear();
            object.supports.points = vec![SupportPoint::new(Vec3::ZERO).in_group(at)];
        }
        document
    }

    #[test]
    fn a_neighbour_keeps_the_profile_its_supports_were_built_to() {
        let mut document = both_standing();
        let at = document.hold_group_for(ObjectId(2), group(1.5, false));
        let own = |index: usize| {
            (document.objects()[index].own_supports.iter())
                .find(|own| own.group == at)
                .map(|own| own.profile.tip.contact_diameter_mm)
        };
        assert_eq!(own(0), Some(0.4), "the neighbour stands as it was built");
        assert_eq!(own(1), None, "the object asked for takes the group's");
        assert_eq!(
            document.support_state().groups[usize::from(at)]
                .profile
                .tip
                .contact_diameter_mm,
            1.5
        );
    }

    #[test]
    fn the_same_profile_taken_up_again_leaves_a_neighbour_alone() {
        let mut document = both_standing();
        document.hold_group_for(ObjectId(2), group(0.4, false));
        assert!(document.objects()[0].own_supports.is_empty());
    }

    #[test]
    fn taking_a_group_up_leaves_the_raft_alone() {
        let mut document = both_standing();
        document.project.manifest.supports.raft = Some(group(1.5, true).profile.raft);
        document.hold_group_for(ObjectId(2), group(1.5, false));
        assert_eq!(
            document.objects()[1].own_raft,
            None,
            "it stands on the plate's"
        );
    }

    #[test]
    fn a_profile_with_a_raft_brings_it_to_the_object_alone() {
        let mut document = both_standing();
        document.stand_on_raft_of(ObjectId(2), &group(1.5, true).profile);
        assert_eq!(document.objects()[0].own_raft, None);
        assert!((document.objects()[1].own_raft).is_some_and(|raft| raft.enabled));
    }

    #[test]
    fn a_profile_with_no_raft_takes_the_plates_off_the_object_alone() {
        let mut document = both_standing();
        document.project.manifest.supports.raft = Some(group(1.5, true).profile.raft);
        document.stand_on_raft_of(ObjectId(2), &group(1.5, false).profile);
        assert_eq!(document.objects()[0].own_raft, None);
        assert!((document.objects()[1].own_raft).is_some_and(|raft| !raft.enabled));
    }
}
