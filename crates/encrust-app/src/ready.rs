//! What waits for the user's press to be shared, and the places in private storage it is kept
//! in meanwhile. See `docs/design/web-build.md`, Files.

use std::sync::atomic::{AtomicU32, Ordering};

/// One bit a place taken, shared by the workers that write and the page that hands on.
static TAKEN: AtomicU32 = AtomicU32::new(0);

/// A place in private storage held for one sliced file, free again once dropped.
#[derive(Debug)]
pub struct Slot(u32);

impl Slot {
    /// The first free place, or none while every one is waiting.
    pub fn take() -> Option<Self> {
        (0..u32::BITS)
            .find(|place| TAKEN.fetch_or(1 << place, Ordering::AcqRel) & (1 << place) == 0)
            .map(Self)
    }

    /// The entry the file is written to.
    pub fn entry(&self) -> String {
        match self.0 {
            0 => "sliced-file".to_owned(),
            place => format!("sliced-file-{place}"),
        }
    }

    /// The place as a number, to hand to another thread, which takes it over by
    /// [`Slot::from_index`].
    pub fn into_index(self) -> u32 {
        let place = self.0;
        std::mem::forget(self);
        place
    }

    pub fn from_index(place: u32) -> Self {
        Self(place)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        TAKEN.fetch_and(!(1 << self.0), Ordering::AcqRel);
    }
}

/// Files by their names, the oldest first.
#[derive(Debug)]
pub struct Waiting<F>(Vec<(String, F)>);

impl<F> Waiting<F> {
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Adds a file, in place of one made earlier under the same name.
    pub fn add(&mut self, name: &str, file: F) {
        self.0.retain(|(waiting, _)| waiting != name);
        self.0.push((name.to_owned(), file));
    }

    pub fn names(&self) -> Vec<String> {
        self.0.iter().map(|(name, _)| name.clone()).collect()
    }

    pub fn take(&mut self) -> Vec<(String, F)> {
        std::mem::take(&mut self.0)
    }

    /// Returns files taken earlier, but for those made anew since.
    pub fn put_back(&mut self, files: Vec<(String, F)>) {
        let newer = std::mem::replace(&mut self.0, files);
        for (name, file) in newer {
            self.add(&name, file);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_not_given_twice_until_its_file_is_let_go() {
        let first = Slot::take().expect("nothing else takes places here");
        let second = Slot::take().expect("nothing else takes places here");
        assert_eq!(first.entry(), "sliced-file");
        assert_eq!(second.entry(), "sliced-file-1");
        let handed_on = Slot::from_index(first.into_index());
        let third = Slot::take().expect("nothing else takes places here");
        assert_eq!(third.entry(), "sliced-file-2", "the first is still held");
        drop(handed_on);
        let again = Slot::take().expect("nothing else takes places here");
        assert_eq!(again.entry(), "sliced-file");
        let held: Vec<Slot> = std::iter::from_fn(Slot::take).collect();
        assert_eq!(held.len(), 29, "32 places, three held");
    }

    #[test]
    fn a_file_made_again_takes_the_place_of_the_one_waiting() {
        let mut waiting = Waiting::new();
        waiting.add("a.goo", 1);
        waiting.add("b.goo", 2);
        waiting.add("a.goo", 3);
        assert_eq!(waiting.names(), ["b.goo", "a.goo"]);
        assert_eq!(waiting.take(), [("b.goo".into(), 2), ("a.goo".into(), 3)]);
    }

    #[test]
    fn a_closed_sheet_returns_the_files_but_not_over_newer_ones() {
        let mut waiting = Waiting::new();
        waiting.add("a.goo", 1);
        waiting.add("b.goo", 2);
        let shown = waiting.take();
        waiting.add("a.goo", 3);
        waiting.put_back(shown);
        assert_eq!(waiting.take(), [("b.goo".into(), 2), ("a.goo".into(), 3)]);
    }
}
