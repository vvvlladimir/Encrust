//! Which saved support profile a group is built to, so a profile saved again reaches the
//! plate and an edit made on the plate survives it; see `docs/decisions/0468`.

use printer_profiles::{Catalogue, ProfileError, SupportProfile, rebase};
use serde::{Deserialize, Serialize};

use super::Manifest;

/// The catalogue id of the profile a group is built to, and that profile as the group last
/// took it up: a field the group holds otherwise is an edit made on the plate.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Link {
    pub id: String,
    pub base: SupportProfile,
}

impl Link {
    /// A link to `profile`, saved under `id`, as it stands now.
    pub fn to(id: &str, profile: &SupportProfile) -> Self {
        Self {
            id: id.to_owned(),
            base: profile.clone(),
        }
    }

    /// Whether `saved`, the profile under this id now, moved on since the group took it up.
    pub fn is_behind(&self, saved: &SupportProfile) -> bool {
        // The raft is the plate's, written into every group (ADR 0253), so it is no edit.
        let saved = SupportProfile {
            raft: self.base.raft,
            ..saved.clone()
        };
        self.base != saved
    }

    /// `profile`, the group's numbers, carried onto `saved`: what the plate edited stays,
    /// every other field is `saved`'s. The link then stands at `saved`.
    pub fn take_up(
        &mut self,
        profile: &SupportProfile,
        saved: &SupportProfile,
    ) -> Result<SupportProfile, ProfileError> {
        let carried = rebase(&self.base, profile, saved)?;
        self.base.clone_from(saved);
        Ok(carried)
    }
}

/// Whether a group linked by `link`, built to a profile called `name`, is built to the saved
/// profile `id`, called `wanted`: by the link, or by name while it has none.
pub fn is_built_to(link: Option<&Link>, name: &str, (id, wanted): (&str, &str)) -> bool {
    link.map_or(name == wanted, |link| link.id == id)
}

/// A model's `own` numbers of a group carried from the group's `was` onto its `now`, or
/// `None` where they are the group's again.
pub fn own_carried(
    was: &SupportProfile,
    own: &SupportProfile,
    now: &SupportProfile,
) -> Result<Option<SupportProfile>, ProfileError> {
    let carried = rebase(was, own, now)?;
    Ok((carried != *now).then_some(carried))
}

/// The name of a group called `name`, built to `was` and now to `now`: the profile's new
/// name where the group still carried its old one, else its own.
pub fn renamed(name: &str, was: &SupportProfile, now: &SupportProfile) -> String {
    if name == was.name {
        now.name.clone()
    } else {
        name.to_owned()
    }
}

/// A link for a group built to `profile` with none: to the profile of `catalogue` of its
/// very numbers, else to one of its name, which a file written before links knew it by.
pub fn link_of(profile: &SupportProfile, catalogue: &Catalogue) -> Option<Link> {
    let equal = catalogue.supports().find(|entry| entry.profile == *profile);
    let named = || {
        catalogue
            .supports()
            .find(|entry| entry.profile.name == profile.name)
    };
    let entry = equal.or_else(named)?;
    Some(Link::to(&entry.id, profile))
}

/// Links every group of `manifest` that has none to the profile of `catalogue` it was built to.
pub fn link_groups(manifest: &mut Manifest, catalogue: &Catalogue) {
    for group in &mut manifest.supports.groups {
        if group.link.is_none() {
            group.link = link_of(&group.profile, catalogue);
        }
    }
}

/// Takes up into every group of `manifest` the profile of `catalogue` it is linked to where
/// that moved on, each model's own numbers of it carried along; answers the groups taken up.
pub fn follow_profiles(
    manifest: &mut Manifest,
    catalogue: &Catalogue,
) -> Result<Vec<u16>, ProfileError> {
    let mut followed = Vec::new();
    for (index, group) in (0u16..).zip(&mut manifest.supports.groups) {
        let Some(link) = &mut group.link else {
            continue;
        };
        let Ok(saved) = catalogue.support(&link.id) else {
            continue;
        };
        if !link.is_behind(&saved.profile) {
            continue;
        }
        let was = group.profile.clone();
        group.profile = link.take_up(&was, &saved.profile)?;
        group.name = renamed(&group.name, &was, &group.profile);
        for object in &mut manifest.objects {
            carry_own(&mut object.own_supports, index, (&was, &group.profile))?;
        }
        followed.push(index);
    }
    Ok(followed)
}

/// Carries the own numbers of group `index` in `own` from the group's `was` onto its `now`.
fn carry_own(
    own: &mut Vec<super::OwnSupportState>,
    index: u16,
    (was, now): (&SupportProfile, &SupportProfile),
) -> Result<(), ProfileError> {
    let mut kept = Vec::with_capacity(own.len());
    for mut entry in own.drain(..) {
        if entry.group == index {
            let Some(carried) = own_carried(was, &entry.profile, now)? else {
                continue;
            };
            entry.profile = carried;
        }
        kept.push(entry);
    }
    *own = kept;
    Ok(())
}

#[cfg(test)]
mod tests;
