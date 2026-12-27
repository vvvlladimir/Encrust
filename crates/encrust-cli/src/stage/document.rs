//! Models staged as the window holds them, one `Document` object per piece, edited by the
//! flags folded to edits (ADR 0458, `docs/design/cli-on-document.md`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{Result, anyhow};
use core_document::{Applied, ApplyError, Document, StoodOnSupports, apply, standing_meshes};
use core_edit::{AUTO, CutLine, Edit, ObjectId, PartsPrecision};
use core_engine::project::{
    AutoSizing, Group, Manifest, ObjectState, Project, SlicingState, SupportState, english_title,
};
use core_engine::{Model, SupportPlan, support_count};
use core_geometry::{
    Aabb, BoundingVolume, Mesh, Quat, Scalar, Transform, Vec3, signed_volume, transform_mesh,
};
use core_supports::Resurfaced;
use core_volume::Cancel;
use printer_profiles::{PrinterProfile, SupportProfile};

use super::finished::Finished;
use super::joint::CutReports;
use super::{Found, Laid, Part, Shaping, bounds, standing_of};
use crate::exit::{Cancelled, Stop};
use crate::pipeline::{OrientSummary, Watch};
use crate::plate_edits::{hold_project, imported_model};
use crate::steps::{Edited, Fingerprint, Key, Steps, edit_bytes, plate_key};

/// The printer and resin a project names by catalogue id.
pub(super) type Named = (Option<String>, Option<String>);

/// The plate a run edits, and the entry of the command line each object came from.
pub(crate) struct Staging {
    document: Document,
    owners: Vec<(ObjectId, usize)>,
    /// The objects `--only` names, empty for every one.
    only: Vec<ObjectId>,
    /// The plate the flags work on, for a project's; a run of models has one.
    plate: u32,
    /// What the search chose for each piece it stood, where an entry was cut into several.
    oriented: HashMap<ObjectId, OrientSummary>,
    /// The rotation each object was given to fit the plate as it landed, and the turn, degrees.
    turned: HashMap<ObjectId, (Quat, Scalar)>,
    /// What each cut came to, with the objects it made, and what repairs did to the supports.
    pub(crate) cuts: CutReports,
    /// What a server keeps and the key of the plate as it stands, where each edit is reused.
    kept: Option<(Arc<Steps>, Key)>,
}

/// What a server keeps, and the key of the plate a run starts from.
pub(crate) type Seed = Option<(Arc<Steps>, Key)>;

impl Staging {
    /// An object for each piece of each entry, ids from 1 in the order given, as the window
    /// gives them.
    pub(super) fn of(
        pieces: Vec<Vec<Mesh>>,
        found: &[Found],
        (entries, named, slicing): (&[(PathBuf, Shaping)], Named, SlicingState),
        kept: Seed,
    ) -> Self {
        // The first entry's profile ends in hand, every other's a group of the plate.
        let held: Vec<&SupportPlan> = (entries.iter().rev())
            .filter_map(|(_, shaping)| shaping.supports.as_ref())
            .collect();
        let mut objects = Vec::new();
        let mut owners = Vec::new();
        for (entry, (meshes, (import, _))) in pieces.into_iter().zip(found).enumerate() {
            for mesh in meshes {
                objects.push(imported_model(&entries[entry].0, mesh, import));
                owners.push((ObjectId(owners.len() as u64 + 1), entry));
            }
        }
        let mut manifest = Manifest::new(named.0, named.1);
        manifest.slicing = slicing;
        for plan in held {
            hold(&mut manifest.supports, plan);
        }
        let mut document = Document::of_models(manifest, objects);
        document.keep_poses_in(crate::kept_poses::folder());
        let only = (entries.first()).map_or_else(Vec::new, |(_, shaping)| shaping.only.clone());
        Self {
            document,
            owners,
            only,
            plate: 0,
            oriented: HashMap::new(),
            turned: HashMap::new(),
            cuts: CutReports::default(),
            kept,
        }
    }

    /// A project's plate to be edited by the flags, every object of it the one entry's; the
    /// flags work on `plate` and on the objects `only` names, every one when it is empty.
    pub(crate) fn of_project(
        project: Project,
        plate: u32,
        only: Vec<ObjectId>,
        kept: Seed,
    ) -> Self {
        let mut document = Document::from_project(project);
        document.keep_poses_in(crate::kept_poses::folder());
        let owners = document.ids().into_iter().map(|id| (id, 0)).collect();
        let asked = format!("{plate} {only:?}");
        Self {
            document,
            owners,
            only,
            plate,
            oriented: HashMap::new(),
            turned: HashMap::new(),
            cuts: CutReports::default(),
            kept: kept.map(|(steps, key)| (steps, key.then(asked.as_bytes()))),
        }
    }

    /// Notes what the search chose for `object`, one piece of several an entry was cut into.
    pub(super) fn note_oriented(&mut self, object: ObjectId, summary: OrientSummary) {
        self.oriented.insert(object, summary);
    }

    /// What the search chose for each object it stood, taken to report.
    pub(super) fn take_oriented(&mut self) -> HashMap<ObjectId, OrientSummary> {
        std::mem::take(&mut self.oriented)
    }

    /// The plate as a project, as the edits left it, with the key a server keeps it under.
    pub(crate) fn into_project(self) -> (Project, Seed) {
        (self.document.into_project(), self.kept)
    }

    /// The objects of entry `entry` the flags shape: those of [`Self::models_of`] named by
    /// `--only` where it names any.
    pub(crate) fn targets(&self, entry: usize) -> Vec<ObjectId> {
        (self.models_of(entry).into_iter())
            .filter(|id| self.only.is_empty() || self.only.contains(id))
            .collect()
    }

    /// The objects of entry `entry` on the plate worked on but a plug, whatever `--only` names.
    pub(super) fn models_of(&self, entry: usize) -> Vec<ObjectId> {
        (self.ids_of(entry).into_iter())
            .filter(|&id| self.shapeable(id))
            .collect()
    }

    /// Notes that `object` was turned from `before` to stand on the plate, if it was.
    pub(super) fn note_turned(&mut self, object: ObjectId, before: Transform) {
        let now = self.transform(object).rotation;
        if now != before.rotation {
            let by = now * before.rotation.inverse();
            let degrees = (2.0 * by.z.atan2(by.w)).to_degrees();
            self.turned.insert(object, (now, degrees));
        }
    }

    /// Every object of the plate worked on but a plug, whatever `--only` names.
    pub(crate) fn on_plate(&self) -> Vec<ObjectId> {
        (self.document.ids().into_iter())
            .filter(|&id| self.shapeable(id))
            .collect()
    }

    fn shapeable(&self, id: ObjectId) -> bool {
        (self.document.object(id))
            .is_some_and(|(state, _)| state.plate == self.plate && state.plug_of.is_none())
    }

    /// The objects every entry's flags shape, in plate order.
    pub(crate) fn every_target(&self) -> Vec<ObjectId> {
        let entries = self
            .owners
            .iter()
            .map(|(_, entry)| *entry)
            .max()
            .map_or(0, |last| last + 1);
        (0..entries).flat_map(|entry| self.targets(entry)).collect()
    }

    /// The ids `--only` names that are no object of the plate worked on.
    pub(crate) fn unknown_only(&self) -> Vec<ObjectId> {
        let on_plate = self.every_target();
        (self.only.iter())
            .filter(|id| !on_plate.contains(id))
            .copied()
            .collect()
    }

    /// The objects of entry `entry`, in plate order.
    pub(crate) fn ids_of(&self, entry: usize) -> Vec<ObjectId> {
        (self.owners.iter())
            .filter(|(_, owner)| *owner == entry)
            .map(|(id, _)| *id)
            .collect()
    }

    /// `points` in object `id`'s own frame, carried onto the plate where it stands now.
    pub(crate) fn carried(&self, id: ObjectId, points: &[Vec3]) -> Vec<Vec3> {
        let matrix = self.transform(id).to_matrix();
        points
            .iter()
            .map(|point| matrix.transform_point3(*point))
            .collect()
    }

    /// Where object `id` stands; the identity off the plate.
    pub(crate) fn transform(&self, id: ObjectId) -> Transform {
        self.document
            .object(id)
            .map(|(state, _)| state.transform)
            .unwrap_or_default()
    }

    /// Puts what `plan` builds to on the plate for `id` and answers the profile its edit names,
    /// `None` for the group in hand; a group linked to the id it was `named` by stays as saved.
    pub(crate) fn take_up(
        &mut self,
        id: ObjectId,
        plan: &SupportPlan,
        named: Option<&str>,
    ) -> Option<String> {
        if let Some(auto) = plan.sizing() {
            if let Some((_, key)) = &mut self.kept {
                *key = key.then(format!("size {auto:?}").as_bytes());
            }
            self.document.hold_sizing(auto);
            return Some(AUTO.to_owned());
        }
        let linked = named.filter(|named| {
            let groups = &self.document.support_state().groups;
            (groups.iter().filter_map(|group| group.link.as_ref())).any(|link| link.id == **named)
        });
        if linked.is_none() {
            let profile = plan.placing();
            if let Some((_, key)) = &mut self.kept {
                *key = key.then(format!("raft {}", id.0).as_bytes());
            }
            self.document.stand_on_raft_of(id, &profile);
            self.hold_profile(id, profile);
        }
        linked.map(str::to_owned)
    }

    /// Takes `profile` up as the plate's group in hand for object `id`, as a front end puts a
    /// profile of its own on the plate before an edit builds to it.
    pub(crate) fn hold_profile(&mut self, id: ObjectId, profile: SupportProfile) {
        if let Some((_, key)) = &mut self.kept {
            *key = key.then(format!("hold {} {profile:?}", id.0).as_bytes());
        }
        let group = Group {
            name: profile.name.clone(),
            profile,
            link: None,
        };
        self.document.hold_group_for(id, group);
    }

    /// Whether object `id` carries a cavity.
    pub(crate) fn hollowed(&self, id: ObjectId) -> bool {
        self.document
            .object(id)
            .is_some_and(|(_, meshes)| meshes.shell.is_some())
    }

    /// The models of the plate as a run cuts them, in the order of [`Self::ids`].
    pub(crate) fn models(&self) -> Vec<Model> {
        match &self.kept {
            Some(_) => (self.document.printable().into_iter())
                .filter_map(|id| self.model(id))
                .collect(),
            None => self.document.plate_models(),
        }
    }

    /// The key of the plate's models as they stand, where a server keeps steps.
    pub(crate) fn fingerprint(&self) -> Option<Fingerprint> {
        self.kept.as_ref()?;
        let objects = self.document.printable().into_iter();
        let objects = objects.filter_map(|id| self.document.object(id));
        plate_key(objects, self.document.support_state())
    }

    /// Object `id` as a run cuts it, its supports under it.
    pub(crate) fn model(&self, id: ObjectId) -> Option<Model> {
        match &self.kept {
            Some((steps, _)) => {
                let (object, meshes) = self.document.object(id)?;
                let plate = self.document.support_state();
                steps.model((object, meshes, plate), || self.document.model(id))
            }
            None => self.document.model(id),
        }
    }

    /// The box object `id` and its supports stand in, plate mm.
    pub(crate) fn standing_bounds(&self, id: ObjectId) -> Option<Aabb> {
        let supports = standing_meshes(&self.document, id);
        let boxes = supports.iter().filter_map(|mesh| mesh.aabb());
        let placed = self.mesh(id).and_then(|mesh| mesh.aabb());
        placed
            .into_iter()
            .chain(boxes)
            .reduce(|one, other| one.merged(&other))
    }

    /// The resin in the supports under object `id`, millilitres.
    pub(crate) fn support_ml(&self, id: ObjectId) -> Scalar {
        let meshes = standing_meshes(&self.document, id);
        let mm3: Scalar = meshes.iter().map(|mesh| signed_volume(mesh).abs()).sum();
        mm3 / 1000.0
    }

    /// The triangles of the supports and raft under object `id`.
    pub(crate) fn support_faces(&self, id: ObjectId) -> usize {
        let meshes = standing_meshes(&self.document, id);
        meshes.iter().map(|mesh| mesh.faces.len()).sum()
    }

    /// The entry object `id` came from.
    pub(super) fn entry_of(&self, id: ObjectId) -> Option<usize> {
        (self.owners.iter())
            .find(|(object, _)| *object == id)
            .map(|(_, entry)| *entry)
    }

    /// Which objects stand on supports now, to say later whose an edit took off.
    pub(super) fn stood(&self) -> StoodOnSupports {
        StoodOnSupports::of(self.document.objects())
    }

    /// The objects `stood` had on supports that stand on none now.
    pub(super) fn dropped_since(&self, stood: &StoodOnSupports) -> Vec<ObjectId> {
        stood.dropped_in(self.document.objects())
    }

    /// Every object, in plate order.
    pub(crate) fn ids(&self) -> Vec<ObjectId> {
        self.owners.iter().map(|(id, _)| *id).collect()
    }

    /// Carries `edit` out on the plate, stopped by `stop`; what it adds takes the entry of what
    /// it removed, else of `object`, and stands where the document put it.
    pub(crate) fn apply(
        &mut self,
        edit: &Edit,
        object: ObjectId,
        stop: &Stop,
    ) -> Result<Applied, ApplyError> {
        let asked = || stop.requested();
        self.apply_with(edit, object, Cancel::when(&asked))
    }

    /// `apply`, stopped and told how far it has got by `cancel`.
    pub(crate) fn apply_with(
        &mut self,
        edit: &Edit,
        object: ObjectId,
        cancel: Cancel<'_>,
    ) -> Result<Applied, ApplyError> {
        let next = (self.kept.as_ref()).map(|(steps, key)| {
            let mut asked = edit_bytes(edit);
            asked.extend_from_slice(&object.0.to_le_bytes());
            (Arc::clone(steps), key.then(&asked))
        });
        if let Some((steps, key)) = &next
            && let Some(edited) = crate::spent::timed("edit:kept", || steps.plate(*key))
        {
            self.document = edited.document;
            self.owners = edited.owners;
            self.kept = next;
            return Ok(edited.applied);
        }
        let stage = crate::spent::edit_stage(edit);
        let applied = crate::spent::timed(&stage, || apply(&mut self.document, edit, cancel))?;
        let first = applied.removed.first().copied().unwrap_or(object);
        let owner = self.entry_of(first).unwrap_or(0);
        self.owners = (self.document.ids().into_iter())
            .map(|id| (id, self.entry_of(id).unwrap_or(owner)))
            .collect();
        if let Some((steps, key)) = &next {
            let edited = Edited {
                document: self.document.clone(),
                owners: self.owners.clone(),
                applied: applied.clone(),
            };
            steps.keep_plate(*key, edited);
        }
        self.kept = next;
        Ok(applied)
    }

    /// The loops `--parts` cuts object `id` along at `precision`, stopped by `stop`.
    pub(crate) fn loops_of(
        &self,
        id: ObjectId,
        precision: PartsPrecision,
        stop: &Stop,
    ) -> Result<Vec<Vec<CutLine>>, ApplyError> {
        let asked = || stop.requested();
        core_document::loops_of(&self.document, id, precision, Cancel::when(&asked))
    }

    /// Object `id`'s mesh as it prints, standing on the plate.
    pub(crate) fn mesh(&self, id: ObjectId) -> Option<Mesh> {
        let (object, meshes) = self.document.object(id)?;
        Some(transform_mesh(meshes.printed(), object.transform))
    }

    /// The plate as it stands, with a part for each object but a plug, which counts with its
    /// model, and what was found on it; import's findings go with an entry's first part.
    pub(crate) fn laid(
        mut self,
        (found, finished): (Vec<Found>, Vec<(ObjectId, Finished)>),
        (entries, out): (&[(PathBuf, Shaping)], Option<&Path>),
        printer: Option<&PrinterProfile>,
        watch: &Watch,
    ) -> Result<Laid> {
        let entry_of: HashMap<ObjectId, usize> = self.owners.iter().copied().collect();
        let models = self.models();
        let fingerprint = self.fingerprint();
        let kept = (out.and(self.kept.as_ref()))
            .map(|(steps, key)| (Arc::clone(steps), *key, self.document.clone()));
        let project = self.document.into_project();
        if let Some(path) = out {
            hold_project(path, &project, kept, watch)?;
        }
        let plate = project.manifest.active_plate;
        let on: Vec<&ObjectState> = (project.manifest.objects.iter())
            .filter(|object| object.printable_on(plate))
            .collect();
        let holders = holders_of(&project.manifest.objects, &on);
        let (mut parts, part_entries, part_at) = parts_of(
            &on,
            (&holders, &entry_of),
            entries,
            (found, finished),
            &mut self.oriented,
        );
        self.cuts.give(&mut parts);
        recount_supports(&mut parts, (&project, plate, &part_at), &models, &self.cuts);
        say_turned(&mut parts, &self.turned);
        let owners = stood(
            &mut parts,
            &models,
            (&holders, &part_at),
            (printer, watch.talk),
        );
        Ok(Laid {
            parts,
            models,
            owners,
            part_entries,
            fingerprint,
        })
    }
}

/// A part for each of `on` that is its own holder, what was found on it taken from the rest, and
/// the entry each came from; where each holder's part is, by its place in `on`.
fn parts_of(
    on: &[&ObjectState],
    (holders, entry_of): (&[usize], &HashMap<ObjectId, usize>),
    entries: &[(PathBuf, Shaping)],
    (found, finished): (Vec<Found>, Vec<(ObjectId, Finished)>),
    oriented: &mut HashMap<ObjectId, OrientSummary>,
) -> (Vec<Part>, Vec<usize>, HashMap<usize, usize>) {
    let mut found: Vec<Option<Found>> = found.into_iter().map(Some).collect();
    let mut finished: HashMap<ObjectId, Finished> = finished.into_iter().collect();
    let held = |index: &usize| holders[*index] == *index;
    let mut pieces: HashMap<usize, usize> = HashMap::new();
    for (_, object) in on.iter().enumerate().filter(|(index, _)| held(index)) {
        if let Some(entry) = entry_of.get(&object.id) {
            *pieces.entry(*entry).or_default() += 1;
        }
    }
    let (mut parts, mut part_entries, mut part_at) = (Vec::new(), Vec::new(), HashMap::new());
    for (index, object) in on.iter().enumerate().filter(|(index, _)| held(index)) {
        let entry = entry_of.get(&object.id).copied().unwrap_or(0);
        let path = &entries[entry.min(entries.len() - 1)].0;
        let input = match pieces.get(&entry) {
            Some(1) => path.clone(),
            _ => PathBuf::from(format!("{} #{}", path.display(), object.id.0)),
        };
        let (import, kept) = found[entry]
            .take()
            .map_or((None, None), |(i, o)| (Some(i), o));
        let done = finished.remove(&object.id).unwrap_or_default();
        part_at.insert(index, parts.len());
        parts.push(Part {
            id: Some(object.id),
            input,
            name: english_title(&object.name, &object.roles),
            import,
            oriented: oriented.remove(&object.id).or(kept),
            standing: None,
            hollow: done.hollow,
            drains: done.drains,
            supports: done.supports,
            meets: Vec::new(),
            prepared: None,
            recipe: None,
            joint: None,
            parts_cut: None,
            placed: Some(object.transform),
            turned_to_fit_deg: None,
            resurfaced: Resurfaced::default(),
            supports_dropped: false,
        });
        part_entries.push(entry);
    }
    (parts, part_entries, part_at)
}

/// Counts again the supports of each of `parts` a repair or a mend took some from since they
/// were grown; its report is of the ones standing then.
fn recount_supports(
    parts: &mut [Part],
    (project, plate, part_at): (&Project, u32, &HashMap<usize, usize>),
    models: &[Model],
    cuts: &CutReports,
) {
    let manifest = &project.manifest;
    let on: Vec<_> = (manifest.objects.iter().zip(&project.models))
        .filter(|(object, _)| object.printable_on(plate))
        .collect();
    for (&index, &at) in part_at {
        let ((object, meshes), model) = (on[index], &models[index]);
        let part = &mut parts[at];
        if !cuts.is_resurfaced(object.id) {
            continue;
        }
        let contacts = crate::project::saved_contacts(object);
        if contacts.is_empty() {
            part.supports = None;
        } else if let Some(report) = &mut part.supports {
            let count = support_count(manifest, object, meshes);
            (report.contacts, report.standing, report.trees) =
                (contacts, count.standing, count.trees);
            report.faces = model.supports.iter().map(|mesh| mesh.faces.len()).sum();
        }
    }
}

/// Tells each of `parts` the turn it was given to fit the plate, where nothing stood it
/// another way since: nobody asked for it.
fn say_turned(parts: &mut [Part], turned: &HashMap<ObjectId, (Quat, Scalar)>) {
    for part in parts {
        let given = part.id.and_then(|id| turned.get(&id));
        let stands = part.placed.map(|placed| placed.rotation);
        part.turned_to_fit_deg = given
            .filter(|(rotation, _)| Some(*rotation) == stands)
            .map(|(_, degrees)| *degrees);
        if let Some(degrees) = part.turned_to_fit_deg {
            tracing::warn!(
                "{} is longer than the plate is across and was turned {degrees:.0} degrees about \
                 Z to fit it; --rotate stands it another way",
                part.input.display()
            );
        }
    }
}

/// Checks where each of `parts` stands, its models and their supports as one box, and which
/// supports stand nearer than their clearance; answers the part each of `models` belongs to.
fn stood(
    parts: &mut [Part],
    models: &[Model],
    (holders, part_at): (&[usize], &HashMap<usize, usize>),
    (printer, talk): (Option<&PrinterProfile>, bool),
) -> Vec<usize> {
    let mut stands_in: Vec<Option<Aabb>> = vec![None; parts.len()];
    let mut owners = Vec::with_capacity(models.len());
    // As the supports stand at last: a merge after they were grown stands them another way.
    for supports in parts.iter_mut().filter_map(|part| part.supports.as_mut()) {
        supports.crowded.clear();
    }
    for (index, model) in models.iter().enumerate() {
        let part = part_at[&holders[index]];
        owners.push(part);
        if let Some(supports) = &mut parts[part].supports {
            supports.crowded.extend(&model.crowded_mm);
        }
        let merged = [stands_in[part], bounds(model)].into_iter().flatten();
        stands_in[part] = merged.reduce(|one, other| one.merged(&other));
    }
    for (part, stands_in) in parts.iter_mut().zip(stands_in) {
        part.standing = standing_of(stands_in, printer, part.supports.is_some(), talk);
    }
    owners
}

/// For each of `on`, the place in `on` of the object whose part it counts with: its own, a
/// plug's the model it was laid for.
fn holders_of(all: &[ObjectState], on: &[&ObjectState]) -> Vec<usize> {
    let place_of = |object: &ObjectState| on.iter().position(|other| other.id == object.id);
    (on.iter().enumerate())
        .map(|(index, object)| {
            let holder = object.plug_of.and_then(|of| all.get(of as usize));
            holder.and_then(place_of).unwrap_or(index)
        })
        .collect()
}

/// An edit's error as the command line says it: a stop is the run's own.
pub(crate) fn said(error: ApplyError) -> anyhow::Error {
    match error {
        ApplyError::Cancelled => Cancelled.into(),
        ApplyError::OffModel { at_mm, off_mm, .. } => {
            anyhow!("the point {at_mm} is {off_mm:.0} mm away from the model")
        }
        ApplyError::ChannelMissed(_) => anyhow!("the channel does not reach the model"),
        other => other.into(),
    }
}

/// The plate's supports with `plan` in hand, as the panel holds the profile chosen: the
/// automatic profile sizing, or its profile as the active group of its name, on its raft.
fn hold(supports: &mut SupportState, plan: &SupportPlan) {
    let placing = plan.placing();
    supports.raft = Some(placing.raft);
    if let Some(auto) = plan.sizing() {
        supports.sizing = Some(AutoSizing {
            on: true,
            profile: auto.clone(),
        });
        return;
    }
    let named = (supports.groups.iter()).position(|group| group.profile.name == placing.name);
    let group = Group {
        name: placing.name.clone(),
        profile: placing,
        link: None,
    };
    let at = match named {
        Some(at) => {
            supports.groups[at] = group;
            at
        }
        None => {
            supports.groups.push(group);
            supports.groups.len() - 1
        }
    };
    supports.active = at as u16;
}
