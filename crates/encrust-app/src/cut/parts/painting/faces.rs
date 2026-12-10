//! The part of every face as the history keeps it: in runs, those of two states that are the
//! same held once.

use std::sync::Arc;

use core_edit::PartsPrecision;

/// Faces to a run: a stroke of the brush touches a few of a figure's hundreds.
const RUN: usize = 4096;

/// The part of every face.
#[derive(Debug, Clone, Default)]
pub struct Faces {
    runs: Vec<Arc<[u32]>>,
}

impl Faces {
    /// `faces`, the runs that are as here shared with this one.
    pub(super) fn with(&self, faces: &[u32]) -> Self {
        let runs = faces.chunks(RUN).enumerate();
        let runs = runs.map(|(at, run)| match self.runs.get(at) {
            Some(held) if **held == *run => Arc::clone(held),
            _ => Arc::from(run),
        });
        Self {
            runs: runs.collect(),
        }
    }

    pub(super) fn to_vec(&self) -> Vec<u32> {
        self.runs
            .iter()
            .flat_map(|run| run.iter().copied())
            .collect()
    }
}

/// A painting's faces and precision as they stood.
#[derive(Debug, Clone)]
pub struct PaintingKept {
    pub(super) faces: Faces,
    pub(super) painted: u64,
    pub(super) precision: PartsPrecision,
}

impl PaintingKept {
    /// The state of the faces, by [`super::Painting::painted`].
    pub fn painted(&self) -> u64 {
        self.painted
    }

    pub fn precision(&self) -> PartsPrecision {
        self.precision
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_state_shares_the_runs_it_did_not_change_and_gives_back_its_faces() {
        let before = vec![0; 3 * RUN + 1];
        let kept = Faces::default().with(&before);
        let mut after = before.clone();
        after[RUN + 5] = 1;
        let later = kept.with(&after);

        let shared = (kept.runs.iter().zip(&later.runs)).map(|(a, b)| Arc::ptr_eq(a, b));
        assert_eq!(shared.collect::<Vec<_>>(), [true, false, true, true]);
        assert_eq!((kept.to_vec(), later.to_vec()), (before, after));
    }
}
