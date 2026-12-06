//! How finely the Parts mode paints a model: one of the three counts of parts the model's own
//! spectrum offers (`docs/design/segmentation.md`).

use serde::{Deserialize, Serialize};

/// The fewest parts, the middle count, or the most.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PartsPrecision {
    Low,
    #[default]
    Middle,
    High,
}

impl PartsPrecision {
    /// The three, the fewest parts first.
    pub const ALL: [Self; 3] = [Self::Low, Self::Middle, Self::High];

    /// The word a flag and a recipe name it by.
    pub fn word(self) -> &'static str {
        match self {
            Self::Low => "low",
            Self::Middle => "middle",
            Self::High => "high",
        }
    }

    /// The precision `text` names, by its word.
    pub fn named(text: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|precision| precision.word() == text.trim())
    }

    /// Its place among the three, 0 the fewest parts.
    pub fn step(self) -> usize {
        self as usize
    }
}

#[cfg(test)]
mod tests {
    use super::PartsPrecision;

    #[test]
    fn each_precision_is_named_by_its_word_and_nothing_else_is() {
        for precision in PartsPrecision::ALL {
            assert_eq!(PartsPrecision::named(precision.word()), Some(precision));
        }
        assert_eq!(PartsPrecision::named(" high "), Some(PartsPrecision::High));
        assert_eq!(
            PartsPrecision::named("0.5"),
            None,
            "a number is no longer a precision"
        );
    }

    #[test]
    fn a_saved_precision_reads_back_by_its_word() {
        let saved = serde_json::to_string(&PartsPrecision::Low).expect("an enum serialises");
        assert_eq!(saved, "\"low\"");
        assert_eq!(
            serde_json::from_str::<PartsPrecision>(&saved).ok(),
            Some(PartsPrecision::Low)
        );
    }
}
