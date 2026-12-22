//! A slice held back because the memory left would not hold it, until it is asked for all the
//! same or put away (ADR 0516).

use std::path::PathBuf;

use core_engine::Shortage;

use super::{Queued, Slicing};
use crate::i18n::tr;
use crate::network::Destination;
use crate::scene::{PlateKey, Scene};
use crate::status::Status;

/// The slice held back, and the plates a run over the project had still to cut after it.
pub struct HeldBack {
    asked: Asked,
    to: Option<Destination>,
    shortage: Shortage,
    rest: Vec<Queued>,
}

/// What the running job was asked for.
pub(super) struct Asked {
    pub plate: PlateKey,
    pub output: PathBuf,
}

const MB: u64 = 1 << 20;

impl HeldBack {
    /// What the slice needs and what is free, as the notice's small line says it.
    pub fn figures(&self) -> String {
        tr!(
            "notice-slice-short-by",
            needs = self.shortage.needs_bytes.div_ceil(MB),
            free = self.shortage.free_bytes / MB
        )
    }

    /// The whole of it in one line, for a run that stops at it.
    pub fn told(&self) -> String {
        format!("{}. {}", tr!("notice-slice-short"), self.figures())
    }
}

impl Slicing {
    /// The slice waiting for an answer.
    pub fn held_back(&self) -> Option<&HeldBack> {
        self.held_back.as_ref()
    }

    pub(super) fn hold_back(&mut self, shortage: Shortage) {
        let to = self.to_send.take().map(|sent| sent.to);
        self.held_back = self.asked.take().map(|asked| HeldBack {
            asked,
            to,
            shortage,
            rest: std::mem::take(&mut self.queued),
        });
    }

    /// Slices the plate held back all the same, a layer at a time, then the rest of its run.
    pub fn slice_anyway(&mut self, scene: &Scene, status: &mut Status) {
        let Some(held) = self.held_back.take() else {
            return;
        };
        let plate = (scene.plates().iter()).position(|plate| plate.key == held.asked.plate);
        let Some(plate) = plate else {
            return;
        };
        self.queued = held.rest;
        self.queued.push(Queued {
            plate: plate as u32,
            output: held.asked.output,
            to: held.to,
        });
        self.despite_memory = true;
        self.start_queued(scene, status);
        self.despite_memory = false;
    }

    /// Lets the plate held back go unsliced, with the rest of its run.
    pub fn put_held_back_away(&mut self) {
        self.held_back = None;
    }
}
