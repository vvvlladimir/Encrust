//! Slice all and Send all: each plate holding a model cut on its own machine, one job at a
//! time (ADR 0498, 0499).

use std::path::{Path, PathBuf};

use anyhow::{Context as _, Result, anyhow};

use super::super::Slicing;
use crate::i18n::tr;
use crate::network::Destination;
use crate::scene::Scene;
use crate::status::Status;

/// A plate still to cut in a run over the whole project, into `output`, then sent on to `to`
/// where it is to be sent.
pub struct Queued {
    pub plate: u32,
    pub output: PathBuf,
    pub to: Option<Destination>,
}

impl Slicing {
    /// Cuts each plate holding a model on its own machine into a file beside `output`, named
    /// by its `stems` entry if given (`docs/cli/plates.md`). Answers how many were queued.
    pub fn start_all(
        &mut self,
        scene: &Scene,
        output: &Path,
        stems: Option<&[String]>,
        status: &mut Status,
    ) -> usize {
        let files = self.plate_files(scene, output, stems);
        let queued = (files.into_iter())
            .map(|(plate, output)| Queued {
                plate,
                output,
                to: None,
            })
            .collect();
        self.queue(scene, queued, status)
    }

    /// As [`Slicing::start_all`], each plate's file then sent to its entry in `to`, fixed now;
    /// a plate with none is not cut (ADR 0499).
    pub fn send_all(
        &mut self,
        scene: &Scene,
        (output, stems): (&Path, Option<&[String]>),
        to: &[(u32, Destination)],
        status: &mut Status,
    ) -> usize {
        let files = self.plate_files(scene, output, stems);
        let queued = (files.into_iter())
            .filter_map(|(plate, output)| {
                let (_, to) = to.iter().find(|(sent, _)| *sent == plate)?;
                Some(Queued {
                    plate,
                    output,
                    to: Some(to.clone()),
                })
            })
            .collect();
        self.queue(scene, queued, status)
    }

    /// Where each plate holding a model is written in a run over the project.
    fn plate_files(
        &self,
        scene: &Scene,
        output: &Path,
        stems: Option<&[String]>,
    ) -> Vec<(u32, PathBuf)> {
        let printable: Vec<core_engine::PlateFile<'_>> = (scene.printable_plates())
            .map(|(plate, on_scene)| core_engine::PlateFile {
                plate,
                name: on_scene.entry.name.as_str(),
                stem: stems.and_then(|stems| stems.get(plate as usize).cloned()),
                extension: self.extension_of(on_scene),
            })
            .collect();
        core_engine::plate_outputs(output, &printable)
    }

    fn queue(&mut self, scene: &Scene, mut queued: Vec<Queued>, status: &mut Status) -> usize {
        let plates: Vec<u32> = queued.iter().map(|queued| queued.plate).collect();
        if let Some(why) = self.refusal(scene, &plates) {
            *status = Status::Error(why);
            return 0;
        }
        // Popped from the end, so the first plate has to be the last in.
        queued.reverse();
        self.queued = queued;
        let queued = self.queued.len();
        self.start_queued(scene, status);
        queued
    }

    /// Why the first of `plates` its own printer, resin and panel cannot cut cannot, looked
    /// at before any is cut.
    fn refusal(&mut self, scene: &Scene, plates: &[u32]) -> Option<String> {
        plates.iter().find_map(|&plate| {
            let reason =
                self.on_machine_of(scene, plate, |slicing, _| slicing.machine_blocker())?;
            Some(tr!(
                "slicing-plate-cannot",
                number = plate + 1,
                reason = reason
            ))
        })
    }

    /// The extension every plate's file takes in a run over every plate, where they share one.
    pub fn every_plate_extension(&self, scene: &Scene) -> Option<&'static str> {
        let typed = self.format.extension();
        (scene.printable_plates())
            .all(|(_, entry)| self.extension_of(entry).is_none_or(|own| own == typed))
            .then_some(typed)
    }

    /// Why a run over every plate cannot start: a slice under way, the front plate's blocker,
    /// or the first plate whose printer or resin is not here or whose supports still grow.
    pub fn every_plate_blocker(&self, scene: &Scene) -> Option<String> {
        let plates: Vec<u32> = scene.printable_plates().map(|(plate, _)| plate).collect();
        self.blocker_of_plates(scene, &plates)
    }

    /// Why a run over `plates` cannot start, as [`Slicing::every_plate_blocker`] says it.
    pub fn blocker_of_plates(&self, scene: &Scene, plates: &[u32]) -> Option<String> {
        if self.job.is_some() {
            return Some(tr!("menu-slicing-already"));
        }
        if plates.contains(&scene.active_plate())
            && let Some(blocker) = self.blocker(scene)
        {
            return Some(blocker);
        }
        let in_hand = self.plates.bound.as_ref().map(|bound| bound.key);
        (scene.printable_plates())
            .filter(|(plate, _)| plates.contains(plate))
            .find_map(|(plate, entry)| {
                let reason = match scene.supports_pending(plate) {
                    true => Some(tr!("slicing-supports-growing")),
                    false if in_hand == Some(entry.key) => None,
                    false => self.not_here(&entry.machine()).note(),
                }?;
                Some(tr!(
                    "slicing-plate-cannot",
                    number = plate + 1,
                    reason = reason
                ))
            })
    }

    /// Takes the next plate off the queue and starts it. Answers whether one is running.
    pub(in crate::slicing) fn start_queued(&mut self, scene: &Scene, status: &mut Status) -> bool {
        let Some(queued) = self.queued.pop() else {
            return false;
        };
        let output = queued.output.clone();
        let started = self.start_on_its_machine(scene, queued);
        if let Err(error) = started.with_context(|| {
            tr!(
                "slice-cannot-slice-into",
                path = output.display().to_string()
            )
        }) {
            self.queued.clear();
            *status = Status::failed(&error);
            return false;
        }
        true
    }

    /// Starts a job cutting the queued plate on its printer and resin, with the panel it was
    /// left with, and puts back the ones in hand.
    fn start_on_its_machine(&mut self, scene: &Scene, queued: Queued) -> Result<()> {
        let Queued { plate, output, to } = queued;
        self.on_machine_of(scene, plate, |slicing, not_here| {
            if let Some(note) = not_here.note() {
                return Err(anyhow!(note));
            }
            if let Some(to) = to {
                slicing.send_when_written(scene, plate, to);
            }
            slicing.start(scene, plate, output)
        })
    }
}
