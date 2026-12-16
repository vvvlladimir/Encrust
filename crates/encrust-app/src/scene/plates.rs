use std::sync::atomic::{AtomicU64, Ordering};

use core_engine::project::PlateEntry;

use super::object::SceneObject;
use super::{Imported, ObjectId, Scene};
use crate::i18n::tr;

/// What a plate nobody has renamed is called.
pub(super) fn plate_name(index: usize) -> String {
    tr!("scene-plate-name", index = index + 1)
}

/// What tells one plate from another while plates are added, removed and undone, which its
/// place in the bar does not; never handed out twice in a run.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PlateKey(u64);

impl PlateKey {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self(NEXT.fetch_add(1, Ordering::Relaxed))
    }
}

/// The catalogue ids of a printer and a resin.
pub type MachineIds = (Option<String>, Option<String>);

/// One plate: its entry in the project, the catalogue ids `None` for the ones in hand
/// (ADR 0498), and the key that follows it through the session.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ScenePlate {
    pub entry: PlateEntry,
    pub key: PlateKey,
}

impl ScenePlate {
    pub fn named(name: String) -> Self {
        Self::on(name, (None, None))
    }

    /// A plate called `name` on the printer and resin of these ids.
    pub fn on(name: String, (printer, resin): MachineIds) -> Self {
        Self {
            entry: PlateEntry::on(name, printer, resin),
            key: PlateKey::new(),
        }
    }

    /// The printer and resin ids it prints on.
    pub fn machine(&self) -> MachineIds {
        (self.entry.printer.clone(), self.entry.resin.clone())
    }

    /// Whether the plate is named `name`.
    fn is_named(&self, name: &str) -> bool {
        self.entry.name == name
    }
}

impl Scene {
    /// Makes `plate` the one being edited. A selection left on another plate is dropped,
    /// because every tool works on what is in front of the user.
    pub fn show_plate(&mut self, plate: u32) {
        if plate as usize >= self.plates.len() || plate == self.active {
            return;
        }
        self.active = plate;
        // A pick left on another plate would have the tools working out of sight.
        let here: Vec<ObjectId> = self.here().map(|object| object.id).collect();
        self.selected.retain(|id| here.contains(id));
    }

    /// Adds an empty plate at the end on the machine of the plate in front, and brings it to
    /// the front, named the lowest default free: the count would repeat a name once one goes.
    pub fn add_plate(&mut self) -> u32 {
        let name = (0..)
            .map(plate_name)
            .find(|name| !self.has_plate_named(name))
            .unwrap_or_else(|| plate_name(self.plates.len()));
        let machine = self.plates[self.active as usize].machine();
        self.plates.push(ScenePlate::on(name, machine));
        let plate = (self.plates.len() - 1) as u32;
        self.active = plate;
        self.selected.clear();
        plate
    }

    pub fn rename_plate(&mut self, plate: u32, name: String) {
        if let Some(slot) = self.plates.get_mut(plate as usize) {
            slot.entry.name = name;
        }
    }

    /// Puts `plate` on the printer and resin of these ids; moved to another printer, it
    /// forgets where it was sent, an address that printer does not list.
    pub fn set_plate_machine(&mut self, plate: u32, machine: MachineIds) {
        if let Some(slot) = self.plates.get_mut(plate as usize) {
            slot.entry.put_on(machine.0, machine.1);
        }
    }

    /// Sends `plate` to the listed printer at `address`, `None` for the one last chosen.
    pub fn set_plate_send_to(&mut self, plate: u32, address: Option<String>) {
        if let Some(slot) = self.plates.get_mut(plate as usize) {
            slot.entry.send_to = address;
        }
    }

    /// Puts every plate on the printer and resin of `plate`; answers the plates as they
    /// stood, which undo puts back (ADR 0498).
    pub fn share_plate_machine(&mut self, plate: u32) -> Vec<ScenePlate> {
        let before = self.plates.clone();
        let Some(machine) = self.plates.get(plate as usize).map(ScenePlate::machine) else {
            return before;
        };
        for slot in &mut self.plates {
            slot.entry.put_on(machine.0.clone(), machine.1.clone());
        }
        before
    }

    /// Puts each plate `kept` also holds on the printer and resin it has there, sent where
    /// it is sent there.
    pub fn keep_machines_of(&mut self, kept: &[ScenePlate]) {
        for slot in &mut self.plates {
            if let Some(kept) = kept.iter().find(|kept| kept.key == slot.key) {
                (slot.entry.printer, slot.entry.resin) = kept.machine();
                slot.entry.send_to.clone_from(&kept.entry.send_to);
            }
        }
    }

    /// Each plate holding a model, by its index: what a run over every plate cuts.
    pub fn printable_plates(&self) -> impl Iterator<Item = (u32, &ScenePlate)> {
        (0u32..)
            .zip(&self.plates)
            .filter(|(plate, _)| self.has_printable(*plate))
    }

    /// Whether some plate prints on another printer or resin than the rest.
    pub fn plates_differ(&self) -> bool {
        let first = self.plates[0].machine();
        self.plates.iter().any(|plate| plate.machine() != first)
    }

    /// What each plate is called, in the order the bar shows them.
    pub fn plate_names(&self) -> Vec<String> {
        self.plates
            .iter()
            .map(|plate| plate.entry.name.clone())
            .collect()
    }

    pub(crate) fn has_plate_named(&self, name: &str) -> bool {
        self.plates.iter().any(|plate| plate.is_named(name))
    }

    /// Takes a plate away with everything on it, and shifts the plates above it down. The
    /// last plate cannot go: a project always has somewhere to put a model.
    pub fn remove_plate(&mut self, plate: u32) {
        if self.plates.len() < 2 || plate as usize >= self.plates.len() {
            return;
        }
        self.plates.remove(plate as usize);
        self.objects.retain(|object| object.plate != plate);
        for object in &mut self.objects {
            if object.plate > plate {
                object.plate -= 1;
            }
        }
        self.active = self.active.min(self.plates.len() as u32 - 1);
        let left: Vec<ObjectId> = self.objects.iter().map(|object| object.id).collect();
        self.selected.retain(|id| left.contains(id));
    }

    /// Adds a copy of `plate` and of everything standing on it at the end, and makes it the
    /// one being edited.
    pub fn duplicate_plate(&mut self, plate: u32) -> Option<u32> {
        let original = self.plates.get(plate as usize)?;
        let name = (1..)
            .map(|count| match count {
                1 => tr!("settings-copy-name", name = original.entry.name.clone()),
                count => tr!(
                    "scene-copy-numbered",
                    name = original.entry.name.clone(),
                    count = count
                ),
            })
            .find(|name| !self.has_plate_named(name))?;
        let machine = original.machine();
        self.plates.push(ScenePlate::on(name, machine));
        let copy = (self.plates.len() - 1) as u32;
        let models: Vec<SceneObject> = self.on_plate(plate).cloned().collect();
        let first = self.next_id;
        let copied = |id: ObjectId| {
            let index = models.iter().position(|model| model.id == id)?;
            Some(ObjectId(first + index as u64))
        };
        let plugs: Vec<Option<ObjectId>> = models
            .iter()
            .map(|model| model.plug_of.and_then(copied))
            .collect();
        for (mut model, plug_of) in models.into_iter().zip(plugs) {
            model.id = ObjectId(self.next_id);
            self.next_id += 1;
            model.plate = copy;
            model.plug_of = plug_of;
            self.objects.push(model);
        }
        self.active = copy;
        self.selected.clear();
        Some(copy)
    }

    /// The place in the bar of the plate `key` names, `None` once it is gone.
    pub fn plate_keyed(&self, key: PlateKey) -> Option<u32> {
        let index = self.plates.iter().position(|plate| plate.key == key)?;
        u32::try_from(index).ok()
    }

    /// Adds a model to `plate`; selected as [`Scene::insert`] selects only where that plate
    /// is in front, the selection there left alone otherwise.
    pub fn insert_on(&mut self, plate: u32, imported: Imported) -> ObjectId {
        if plate == self.active {
            return self.insert(imported);
        }
        let kept = self.selected.clone();
        let id = self.insert(imported);
        self.move_to_plate(id, plate);
        self.selected = kept;
        id
    }

    /// Moves a model to another plate. It keeps where it stands, so a plate it does not
    /// fit is the arranger's problem rather than this one's.
    pub fn move_to_plate(&mut self, id: ObjectId, plate: u32) {
        if plate as usize >= self.plates.len() {
            return;
        }
        if let Some(object) = self.get_mut(id) {
            object.plate = plate;
        }
        if plate != self.active {
            self.selected.retain(|picked| *picked != id);
        }
    }
}
