//! The cuts made and what their seams take, kept across frames, selections and steps: a cut
//! moved makes its cut again, a joint changed asks the seams again, and nothing else does.

use std::sync::Arc;

use core_document::CutSeams;
use core_geometry::FastMap;
use core_joint::{Joinable, Joints};

use super::Asked;
use crate::job::{
    FitRead, PartsCutJob, PartsCutRequest, SeamAsked, SeamsReadJob, spawn_parts_cut,
    spawn_seams_read,
};

/// How many reads of one seam, each for other joints, are kept to go back to at once.
const KEPT_A_SEAM: usize = 4;

/// Each cut's joints, and what its seam takes of them, in the cuts' order.
pub(super) type Reads = Vec<(Joints, FitRead)>;

/// The cuts made and being made, the reads of their seams made and being made, and the asks
/// given up, not made again until asked otherwise.
#[derive(Debug, Default)]
pub(in crate::cut::parts) struct Fits {
    made: Option<(Asked, Arc<CutSeams>)>,
    cutting: Option<(Asked, PartsCutJob)>,
    pub(super) read: Option<(Asked, Reads)>,
    reading: Option<(Asked, Reads, SeamsReadJob)>,
    /// What each seam took of the joints it was last asked, by the seam.
    known: FastMap<usize, (Arc<Joinable>, Reads)>,
    given_up: Option<Asked>,
}

impl Fits {
    /// Keeps the cuts and their reads up with `wanted`: a job only for what changed, a stale
    /// one given up. Answers whether any is going.
    pub(super) fn poll(&mut self, wanted: &Asked) -> bool {
        self.collect(Some(wanted));
        if self
            .given_up
            .as_ref()
            .is_some_and(|given| given.is_same(wanted))
        {
            return self.is_busy();
        }
        self.given_up = None;
        let made = (self.made.as_ref()).filter(|(asked, _)| asked.same_cuts(wanted));
        let Some(seams) = made.map(|(_, seams)| Arc::clone(seams)) else {
            if self.cutting.is_none() {
                self.start_cutting(wanted);
            }
            return true;
        };
        let read = self
            .read
            .as_ref()
            .is_some_and(|(asked, _)| asked.is_same(wanted));
        if !read && self.reading.is_none() {
            self.start_reading(wanted, &seams);
        }
        self.is_busy()
    }

    /// Takes what the jobs under way came to; one no longer `wanted` is given up.
    pub(super) fn collect(&mut self, wanted: Option<&Asked>) {
        let stale = |asked: &Asked, same: fn(&Asked, &Asked) -> bool| {
            wanted.is_some_and(|wanted| !same(asked, wanted))
        };
        if self
            .cutting
            .as_ref()
            .is_some_and(|(asked, _)| stale(asked, Asked::same_cuts))
        {
            self.cutting = None;
        }
        if let Some((asked, job)) = &mut self.cutting
            && let Some(made) = job.poll()
        {
            let seams = Arc::new(made.unwrap_or_default());
            self.known.retain(|_, (seam, _)| {
                (seams.seams.iter()).any(|kept| kept_is(kept.as_ref(), seam))
            });
            self.made = Some((asked.clone(), seams));
            self.cutting = None;
        }
        if self
            .reading
            .as_ref()
            .is_some_and(|(asked, ..)| stale(asked, Asked::is_same))
        {
            self.reading = None;
        }
        if let Some((_, reads, job)) = &mut self.reading
            && let Some(done) = job.poll()
        {
            let seams = self.made.as_ref().map(|(_, seams)| Arc::clone(seams));
            for (at, read) in done {
                let seam =
                    (seams.as_ref()).and_then(|seams| seams.seams.get(at)?.as_ref()?.as_ref().ok());
                if let (Some((joints, slot)), Some(seam)) = (reads.get_mut(at), seam) {
                    remember(&mut self.known, seam, (joints, &read));
                    *slot = read;
                }
            }
            self.read = self.reading.take().map(|(asked, reads, _)| (asked, reads));
        }
    }

    pub(super) fn is_busy(&self) -> bool {
        self.cutting.is_some() || self.reading.is_some()
    }

    /// The reads of `wanted` as they stand, once made.
    pub(super) fn current(&self, wanted: &Asked) -> Option<&[(Joints, FitRead)]> {
        let (asked, reads) = self.read.as_ref()?;
        asked.is_same(wanted).then_some(&reads[..])
    }

    /// Stops the jobs under way; what they were asked is not asked again.
    pub(super) fn give_up(&mut self) {
        let asked = (self.reading.take().map(|(asked, ..)| asked))
            .or_else(|| self.cutting.take().map(|(asked, _)| asked));
        self.given_up = asked.or_else(|| self.given_up.take());
        self.cutting = None;
    }

    /// Asks again what was given up.
    pub(in crate::cut::parts) fn forget_given_up(&mut self) {
        self.given_up = None;
    }

    fn start_cutting(&mut self, wanted: &Asked) {
        let before = (self.made.as_ref())
            .filter(|(asked, _)| asked.id == wanted.id)
            .map(|(_, seams)| Arc::clone(seams));
        let job = spawn_parts_cut(PartsCutRequest {
            id: wanted.id,
            model: wanted.model.clone(),
            loops: wanted.loops.clone(),
            before,
        });
        self.cutting = Some((wanted.clone(), job));
    }

    /// Each cut's read of `wanted`: those known at once, the rest asked of a job.
    fn start_reading(&mut self, wanted: &Asked, seams: &CutSeams) {
        let mut asks = Vec::new();
        let reads: Reads = (wanted.joints.iter().enumerate())
            .map(|(at, joints)| {
                let seam = seams.seams.get(at).and_then(Option::as_ref);
                let read = match seam {
                    _ if joints.kind.is_none() => FitRead::Nothing,
                    None => FitRead::Nothing,
                    Some(Err(error)) => FitRead::Unjoined(error.clone()),
                    Some(Ok(seam)) => self.known_read(seam, joints).unwrap_or_else(|face| {
                        asks.push(SeamAsked {
                            at,
                            seam: Arc::clone(seam),
                            joints: joints.clone(),
                            face,
                        });
                        FitRead::Nothing
                    }),
                };
                (joints.clone(), read)
            })
            .collect();
        match asks.is_empty() {
            true => self.read = Some((wanted.clone(), reads)),
            false => self.reading = Some((wanted.clone(), reads, spawn_seams_read(asks))),
        }
    }

    /// What `seam` took of `joints` when last asked; else its face as drawn then, if ever.
    fn known_read(
        &self,
        seam: &Arc<Joinable>,
        joints: &Joints,
    ) -> Result<FitRead, Option<Arc<core_geometry::Mesh>>> {
        let Some((_, reads)) = self.known.get(&Arc::as_ptr(seam).addr()) else {
            return Err(None);
        };
        if let Some((_, read)) = reads.iter().find(|(asked, _)| asked == joints) {
            return Ok(read.clone());
        }
        let face = reads.iter().find_map(|(_, read)| match read {
            FitRead::Fits(shown) => Some(Arc::clone(&shown.face)),
            _ => None,
        });
        Err(face)
    }
}

/// Keeps what `seam` took of `joints` among what it took, the oldest let go past
/// [`KEPT_A_SEAM`].
fn remember(
    known: &mut FastMap<usize, (Arc<Joinable>, Reads)>,
    seam: &Arc<Joinable>,
    (joints, read): (&Joints, &FitRead),
) {
    let (_, reads) =
        (known.entry(Arc::as_ptr(seam).addr())).or_insert_with(|| (Arc::clone(seam), Vec::new()));
    reads.retain(|(asked, _)| asked != joints);
    reads.push((joints.clone(), read.clone()));
    if reads.len() > KEPT_A_SEAM {
        reads.remove(0);
    }
}

/// Whether `kept`, a cut's seam, is `seam` itself.
fn kept_is(kept: Option<&core_document::Seam>, seam: &Arc<Joinable>) -> bool {
    kept.and_then(|kept| kept.as_ref().ok())
        .is_some_and(|kept| Arc::ptr_eq(kept, seam))
}
