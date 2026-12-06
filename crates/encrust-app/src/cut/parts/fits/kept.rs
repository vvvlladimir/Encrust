//! The cuts made and what their seams take, kept across frames, selections and steps: a cut
//! moved makes its cut again, a joint changed asks the seams again, and nothing else does; a
//! seam asked the same beside the same claims of other cuts is not read again.

use std::sync::Arc;

use core_document::CutSeams;
use core_joint::Joints;

use super::Asked;
use crate::job::{
    FitRead, Known, KnownRead, PartsCutJob, PartsCutRequest, SeamsAsked, SeamsReadJob,
    spawn_parts_cut, spawn_seams_read,
};

/// How many reads of one seam, and of all of them, each for other joints, are kept to go back
/// to at once.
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
    /// What each seam of the cuts made took when last asked, by its loop's place.
    known: Arc<Known>,
    /// Whole reads of the cuts made, the latest last, to go back to without a job.
    sets: Vec<(Asked, Reads)>,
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
            // A seam's walls are the other cuts' seams, so no read of other cuts stands.
            self.known = Arc::default();
            self.sets.clear();
            self.made = Some((asked.clone(), Arc::new(made.unwrap_or_default())));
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
            let known = Arc::make_mut(&mut self.known);
            for (at, read) in done {
                if let Some((_, slot)) = reads.get_mut(at) {
                    slot.clone_from(&read.read);
                    remember(known.entry(at).or_default(), read);
                }
            }
            self.read = self.reading.take().map(|(asked, reads, _)| (asked, reads));
            if let Some(read) = &self.read {
                self.sets.retain(|(asked, _)| !asked.is_same(&read.0));
                self.sets.push(read.clone());
                if self.sets.len() > KEPT_A_SEAM {
                    self.sets.remove(0);
                }
            }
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

    /// Each cut's read of `wanted`: those that take no joint at once, the rest asked of a job
    /// in turn, beside one another.
    fn start_reading(&mut self, wanted: &Asked, seams: &Arc<CutSeams>) {
        if let Some(set) = self.sets.iter().find(|(asked, _)| asked.is_same(wanted)) {
            self.read = Some(set.clone());
            return;
        }
        let reads: Reads = (wanted.joints.iter().enumerate())
            .map(|(at, joints)| {
                let read = match seams.seams.get(at).and_then(Option::as_ref) {
                    Some(Err(error)) if joints.kind.is_some() => FitRead::Unjoined(error.clone()),
                    _ => FitRead::Nothing,
                };
                (joints.clone(), read)
            })
            .collect();
        let asked = |(at, joints): (usize, &Joints)| {
            joints.kind.is_some()
                && seams
                    .seams
                    .get(at)
                    .is_some_and(|seam| matches!(seam, Some(Ok(_))))
        };
        if !wanted.joints.iter().enumerate().any(asked) {
            self.read = Some((wanted.clone(), reads));
            return;
        }
        let job = spawn_seams_read(SeamsAsked {
            seams: Arc::clone(seams),
            joints: wanted.joints.clone(),
            known: Arc::clone(&self.known),
        });
        self.reading = Some((wanted.clone(), reads, job));
    }
}

/// Keeps `read` among what its seam took, the oldest let go past [`KEPT_A_SEAM`].
fn remember(known: &mut Vec<KnownRead>, read: KnownRead) {
    known.retain(|was| was.joints != read.joints || was.claims != read.claims);
    known.push(read);
    if known.len() > KEPT_A_SEAM {
        known.remove(0);
    }
}
