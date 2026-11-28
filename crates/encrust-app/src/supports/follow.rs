//! The plate's groups following the saved profiles they are built to, wherever the profile
//! is saved from; see `docs/decisions/0468`.

use std::collections::BTreeMap;

use core_engine::project::{Link, link_of, own_carried};
use printer_profiles::{AutoProfile, Catalogue, Entry, ProfileError, SupportProfile};

use super::SupportTool;
use crate::scene::Scene;

/// The catalogue's support and automatic profiles as the plate last followed them, by id;
/// empty before the first look, which only takes note.
#[derive(Debug, Default)]
pub(super) struct Known {
    supports: BTreeMap<String, SupportProfile>,
    autos: BTreeMap<String, AutoProfile>,
}

/// Each of `entries` whose profile changed since `known` was taken, with what it was then;
/// `known` then holds them as they are.
fn moved<'a, T: Clone + PartialEq + 'a, I: Iterator<Item = &'a Entry<T>>>(
    known: &mut BTreeMap<String, T>,
    entries: impl Fn() -> I,
) -> Vec<(String, T)> {
    let mut seen = 0;
    let level = entries().all(|entry| {
        seen += 1;
        known.get(&entry.id) == Some(&entry.profile)
    });
    if level && seen == known.len() {
        return Vec::new();
    }
    let moved = entries()
        .filter_map(|entry| {
            let was = known.get(&entry.id)?;
            (*was != entry.profile).then(|| (entry.id.clone(), was.clone()))
        })
        .collect();
    *known = entries()
        .map(|entry| (entry.id.clone(), entry.profile.clone()))
        .collect();
    moved
}

impl SupportTool {
    /// Takes up every profile saved since the last look into the groups built to it as it
    /// was, what the plate edited kept; a group nothing stands in takes it up whenever it moved.
    pub fn follow_catalogue(
        &mut self,
        catalogue: &Catalogue,
        scene: &mut Scene,
    ) -> Result<(), ProfileError> {
        self.link_unlinked(catalogue);
        self.follow_autos(catalogue);
        for (id, was) in moved(&mut self.known.supports, || catalogue.supports()) {
            let Ok(saved) = catalogue.support(&id) else {
                continue;
            };
            let level = |link: &Link| link.id == id && !link.is_behind(&was);
            let groups: Vec<u16> = (0u16..)
                .zip(&self.groups)
                .filter(|(_, group)| group.link.as_ref().is_some_and(level))
                .map(|(group, _)| group)
                .collect();
            for group in groups {
                self.take_up_saved(group, &saved.profile, scene)?;
            }
        }
        self.follow_empty(catalogue, scene)
    }

    /// Whether group `group` is linked to a profile `catalogue` saved again since it took it
    /// up: what the picker marks and offers to take up.
    pub fn is_behind(&self, group: u16, catalogue: &Catalogue) -> bool {
        self.saved_for(group, catalogue)
            .is_some_and(|(link, saved)| link.is_behind(saved))
    }

    /// The names of the groups supports stand in whose profile was saved again since they
    /// took it up: what a project opened as it was saved says it holds.
    pub fn behind_held(&self, catalogue: &Catalogue, scene: &Scene) -> Vec<String> {
        (0u16..)
            .zip(&self.groups)
            .filter(|(group, _)| {
                self.is_behind(*group, catalogue) && self.group_holds(*group, scene) > 0
            })
            .map(|(_, entry)| entry.name.clone())
            .collect()
    }

    /// Takes up into `group` the profile it is linked to as `catalogue` has it now, what the
    /// plate edited kept, each model's own numbers of it carried along.
    pub fn take_up_latest(
        &mut self,
        group: u16,
        catalogue: &Catalogue,
        scene: &mut Scene,
    ) -> Result<(), ProfileError> {
        let Some((_, saved)) = self.saved_for(group, catalogue) else {
            return Ok(());
        };
        let saved = saved.clone();
        self.take_up_saved(group, &saved, scene)
    }

    fn saved_for<'a>(
        &'a self,
        group: u16,
        catalogue: &'a Catalogue,
    ) -> Option<(&'a Link, &'a SupportProfile)> {
        let link = self.groups.get(usize::from(group))?.link.as_ref()?;
        let saved = catalogue.support(&link.id).ok()?;
        Some((link, &saved.profile))
    }

    /// Carries `group`'s numbers onto `saved`, and each model's own numbers of it after them.
    fn take_up_saved(
        &mut self,
        group: u16,
        saved: &SupportProfile,
        scene: &mut Scene,
    ) -> Result<(), ProfileError> {
        let active = group == self.active;
        let Some(entry) = self.groups.get_mut(usize::from(group)) else {
            return Ok(());
        };
        let was = if active {
            self.profile.clone()
        } else {
            entry.profile.clone()
        };
        let Some(link) = &mut entry.link else {
            return Ok(());
        };
        let now = link.take_up(&was, saved)?;
        if entry.name == was.name {
            entry.name.clone_from(&now.name);
        }
        entry.profile.clone_from(&now);
        if active {
            self.profile.clone_from(&now);
        }
        for object in scene.objects_mut() {
            let Some(own) = object.own.supports.get(&group) else {
                continue;
            };
            match own_carried(&was, own, &now)? {
                Some(carried) => object.own.supports.insert(group, carried),
                None => object.own.supports.remove(&group),
            };
        }
        Ok(())
    }

    /// A group nothing stands in has nothing to keep as it was: it takes up its profile.
    fn follow_empty(
        &mut self,
        catalogue: &Catalogue,
        scene: &mut Scene,
    ) -> Result<(), ProfileError> {
        for group in 0..self.groups.len() as u16 {
            if self.is_behind(group, catalogue) && self.group_holds(group, scene) == 0 {
                self.take_up_latest(group, catalogue, scene)?;
            }
        }
        Ok(())
    }

    /// Links each group with no link to the saved profile it was built to, as an older
    /// project or a front end that names none leaves it.
    fn link_unlinked(&mut self, catalogue: &Catalogue) {
        let active = usize::from(self.active);
        for (index, group) in self.groups.iter_mut().enumerate() {
            if group.link.is_none() {
                let profile = if index == active {
                    &self.profile
                } else {
                    &group.profile
                };
                group.link = link_of(profile, catalogue);
            }
        }
    }

    /// The automatic profile in hand or set aside follows a copy saved over it wherever it
    /// still reads as that copy did (ADR 0325).
    fn follow_autos(&mut self, catalogue: &Catalogue) {
        for (id, was) in moved(&mut self.known.autos, || catalogue.autos()) {
            let Some(saved) = catalogue.autos().find(|entry| entry.id == id) else {
                continue;
            };
            for kept in [&mut self.auto, &mut self.parked_auto]
                .into_iter()
                .flatten()
            {
                if *kept == was {
                    kept.clone_from(&saved.profile);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests;
