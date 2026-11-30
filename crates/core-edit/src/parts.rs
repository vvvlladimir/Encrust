//! Where `Edit::Parts` cuts: along the loops a painting into parts finds, or along those given.

use core_geometry::{CutLine, Scalar};
use serde::{Deserialize, Serialize};

/// The loops an object is cut into parts along.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartCuts {
    /// Found by painting the object into parts, `precision` from 0, the fewest, to 1, the most.
    Found { precision: Scalar },
    /// Given, in the order to cut them, plate mm: each a loop, then the loops to try in its
    /// place where it cuts nothing off.
    Drawn { loops: Vec<Vec<CutLine>> },
}

/// The words a precision is named by in a flag and a recipe, with the number each stands for.
pub const PRECISION_WORDS: [(&str, Scalar); 3] = [("low", 0.0), ("middle", 0.5), ("high", 1.0)];

/// The precision `text` names: one of `PRECISION_WORDS`, or a number from 0 to 1.
pub fn precision_named(text: &str) -> Option<Scalar> {
    let text = text.trim();
    if let Some((_, precision)) = PRECISION_WORDS.iter().find(|(word, _)| *word == text) {
        return Some(*precision);
    }
    let number: Scalar = text.parse().ok()?;
    (0.0..=1.0).contains(&number).then_some(number)
}
