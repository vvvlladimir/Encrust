use std::sync::Arc;

use super::{Built, ModelSupports};
use crate::{
    Blocked, Clearances, Lost, Placed, Profiles, ShadedSupports, SupportPoint, SupportTree,
    columns, crowded, grow_beside, lost,
};
use core_geometry::{Bvh, Mesh, Region, Transform, Vec3};
use printer_profiles::SupportProfile;

/// What the trees of one model are grown from, taken off it so that they can be grown on
/// another thread while the window keeps drawing; see `docs/decisions/0342`.
#[derive(Debug, Clone)]
pub struct Growth {
    pub(super) points: Vec<SupportPoint>,
    pub(super) blocked: Region,
    pub(super) transform: Transform,
    pub(super) table: Vec<SupportProfile>,
    pub(super) revision: u64,
    pub(super) clearances: Arc<Clearances>,
    /// The frozen trees, in the model's own space, meshed beside the grown ones.
    pub(super) frozen: Vec<SupportTree>,
}

impl Growth {
    /// Grows the trees against `surface`, whose hierarchy is `bvh`, keeping out of the
    /// patch blocked on `model`, and meshes them with the frozen ones off the drawing thread.
    pub fn grow(self, model: &Mesh, surface: &Mesh, bvh: &Bvh) -> Grown {
        let keep_out = Blocked::new(model, &self.blocked, self.transform);
        let placed = Placed::new(surface, bvh, self.transform)
            .blocking(keep_out.as_ref())
            .remembering(&self.clearances);
        let (trees, lost, (meshes, crowded)) =
            Profiles::new(&self.table).map_or_else(Default::default, |profiles| {
                let standing = with_frozen(&[], &self.frozen, self.transform);
                let columns = columns(&self.points, &placed, profiles);
                let trees = grow_beside(&columns, &standing, &placed, profiles);
                let lost = lost(&self.points, &trees, &placed, profiles);
                let all = with_frozen(&trees, &self.frozen, self.transform);
                let meshes = ShadedSupports::of(&all, &placed, profiles);
                (trees, lost, (meshes, crowded(&all, &placed, profiles)))
            });
        Grown {
            forest: Forest {
                trees,
                lost,
                transform: self.transform,
                table: self.table,
                blocked: self.blocked,
            },
            revision: self.revision,
            frozen: self.frozen,
            meshes,
            crowded,
        }
    }
}

/// `grown` followed by `frozen` stood on the plate at `transform`: every tree a model meshes.
pub(super) fn with_frozen(
    grown: &[SupportTree],
    frozen: &[SupportTree],
    transform: Transform,
) -> Vec<SupportTree> {
    let matrix = transform.to_matrix();
    let mut trees = grown.to_vec();
    trees.extend(frozen.iter().map(|tree| tree.moved(matrix)));
    trees
}

/// The trees a [`Growth`] grew, to be handed back to the model it was taken from.
#[derive(Debug, Clone)]
pub struct Grown {
    pub(super) forest: Forest,
    pub(super) revision: u64,
    /// The frozen trees `meshes` were built with, which still hold if the model's still match.
    pub(super) frozen: Vec<SupportTree>,
    pub(super) meshes: ShadedSupports,
    /// What [`ModelSupports::crowded`] answers once they are taken.
    pub(super) crowded: Vec<Vec3>,
}

/// The trees grown from the points, in plate coordinates, and what they were grown against.
#[derive(Debug, Clone)]
pub(super) struct Forest {
    pub(super) trees: Vec<SupportTree>,
    /// The points none of `trees` carries.
    pub(super) lost: Vec<Lost>,
    pub(super) transform: Transform,
    pub(super) table: Vec<SupportProfile>,
    pub(super) blocked: Region,
}

impl Forest {
    pub(super) fn grown_for(
        &self,
        transform: Transform,
        table: &[SupportProfile],
        blocked: &Region,
    ) -> bool {
        self.transform == transform && self.table == table && self.blocked == *blocked
    }
}

impl ModelSupports {
    /// What the trees have to be grown from before [`Self::refresh_on`] can build against
    /// `transform` and `table`, or `None` while the trees grown last still hold.
    pub fn growth(&self, transform: Transform, table: &[SupportProfile]) -> Option<Growth> {
        self.needs_growing(transform, table).then(|| Growth {
            points: self.points.clone(),
            blocked: self.blocked.clone(),
            transform,
            table: table.to_vec(),
            revision: self.revision,
            clearances: Arc::clone(&self.clearances),
            frozen: self.frozen.clone(),
        })
    }

    /// Whether [`Self::refresh_on`] against `transform` and `table` would grow the trees
    /// again, which is the part of it too slow for a frame.
    pub fn needs_growing(&self, transform: Transform, table: &[SupportProfile]) -> bool {
        Profiles::new(table).is_some()
            && !self
                .forest
                .as_ref()
                .is_some_and(|forest| forest.grown_for(transform, table, &self.blocked))
    }

    /// Lets go of what was built when the trees must grow again for `transform` and `table`,
    /// so nothing slices it meanwhile; [`Self::drawn`] still shows it. Answers whether they must.
    pub fn outgrown(&mut self, transform: Transform, table: &[SupportProfile]) -> bool {
        if let Some(profiles) = Profiles::new(table) {
            self.follow(transform, profiles);
        }
        let outgrown = self.needs_growing(transform, table);
        if outgrown {
            self.built = None;
        }
        outgrown
    }

    /// The points the trees last grown leave without a support, and why.
    pub fn lost(&self) -> &[Lost] {
        self.forest.as_ref().map_or(&[], |forest| &forest.lost)
    }

    /// The contacts, plate mm, of the supports standing nearer the model beside them than their
    /// profile's clearance, once built.
    pub fn crowded(&self) -> &[Vec3] {
        self.built.as_ref().map_or(&[], |built| &built.crowded)
    }

    /// What the trees grow from as it last changed; a run grown from another is stale.
    pub fn revision(&self) -> u64 {
        self.revision
    }

    /// Takes on trees grown from a [`Growth`] if nothing they grow from changed since; answers
    /// whether it took them. Their meshes hold unless the frozen trees were edited meanwhile.
    pub fn take_grown(&mut self, grown: Grown) -> bool {
        if grown.revision != self.revision {
            return false;
        }
        let Grown {
            forest,
            frozen,
            meshes,
            crowded,
            ..
        } = grown;
        self.built = (frozen == self.frozen).then(|| {
            let (meshes, raft) = self.draw(meshes, forest.transform);
            Built {
                trees: with_frozen(&forest.trees, &frozen, forest.transform),
                grown: forest.trees.len(),
                crowded,
                meshes,
                raft,
                transform: forest.transform,
                table: forest.table.clone(),
                painted: self.painted.clone(),
                blocked: forest.blocked.clone(),
            }
        });
        self.forest = Some(forest);
        true
    }
}
