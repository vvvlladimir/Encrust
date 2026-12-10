use serde::{Deserialize, Serialize};

/// One step from a model to an object an edit made of it, shown after the model's name so a
/// long name cannot hide it (ADR 0483).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PieceRole {
    Lower,
    Upper,
    /// A loose dowel, counted from one.
    Dowel(usize),
    /// One body a split or a part-off made, counted from one.
    Part(usize),
    /// A plug for a hole of the model, counted from one by the hole.
    Plug(usize),
}

impl PieceRole {
    fn english(self) -> String {
        match self {
            Self::Lower => "lower".to_owned(),
            Self::Upper => "upper".to_owned(),
            Self::Dowel(index) => format!("dowel {index}"),
            Self::Part(index) => format!("part {index}"),
            Self::Plug(index) => format!("plug {index}"),
        }
    }
}

/// `name` followed by the steps that made the object from it, in English: `cube (upper, dowel 1)`.
pub fn english_title(name: &str, roles: &[PieceRole]) -> String {
    if roles.is_empty() {
        return name.to_owned();
    }
    let steps: Vec<String> = roles.iter().map(|role| role.english()).collect();
    format!("{name} ({})", steps.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_model_no_edit_made_keeps_its_name() {
        assert_eq!(english_title("cube.stl", &[]), "cube.stl");
    }

    #[test]
    fn every_step_follows_the_name_in_order() {
        let roles = [PieceRole::Upper, PieceRole::Dowel(2)];
        assert_eq!(
            english_title("cube.stl", &roles),
            "cube.stl (upper, dowel 2)"
        );
    }
}
