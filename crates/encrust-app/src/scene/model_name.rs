use core_engine::project::PieceRole;

use crate::files::MESHES;
use crate::i18n::tr;

/// What a model is called: the file it was read from, and the steps that made it of that
/// file, kept apart so a row can show the steps however long the name (ADR 0483).
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct ModelName {
    pub source: String,
    pub roles: Vec<PieceRole>,
}

impl From<String> for ModelName {
    fn from(source: String) -> Self {
        Self {
            source,
            roles: Vec::new(),
        }
    }
}

impl From<&str> for ModelName {
    fn from(source: &str) -> Self {
        Self::from(source.to_owned())
    }
}

impl ModelName {
    /// The name of a piece an edit made of this model: the same file, one step further.
    #[must_use]
    pub fn then(&self, step: Option<PieceRole>) -> Self {
        let mut roles = self.roles.clone();
        roles.extend(step);
        Self {
            source: self.source.clone(),
            roles,
        }
    }

    /// The whole name in the window's language, as a notice or a tooltip says it:
    /// `crustling.stl (upper) (dowel 1)`.
    pub fn title(&self) -> String {
        self.roles
            .iter()
            .fold(self.source.clone(), |name, role| match *role {
                PieceRole::Lower => tr!("cut-lower-name", name = name),
                PieceRole::Upper => tr!("cut-upper-name", name = name),
                PieceRole::Dowel(index) => tr!("cut-dowel-name", name = name, index = index),
                PieceRole::Part(index) => tr!("cut-part-name", name = name, index = index),
                PieceRole::Plug(index) => tr!("drain-plug-name", name = name, index = index),
            })
    }

    /// The file's name without the extension of a model file, which says nothing in a list
    /// of models.
    pub fn stem(&self) -> &str {
        match self.source.rsplit_once('.') {
            Some((stem, extension))
                if !stem.is_empty()
                    && MESHES.contains(&extension.to_ascii_lowercase().as_str()) =>
            {
                stem
            }
            _ => &self.source,
        }
    }

    /// The steps in the window's language, first to last, each with its role, as a row shows
    /// them after the stem: `upper`, `dowel 1`. Empty for a model no edit made.
    pub fn steps(&self) -> Vec<(PieceRole, String)> {
        self.roles.iter().map(|role| (*role, step(*role))).collect()
    }
}

fn step(role: PieceRole) -> String {
    match role {
        PieceRole::Lower => tr!("models-step-lower"),
        PieceRole::Upper => tr!("models-step-upper"),
        PieceRole::Dowel(index) => tr!("models-step-dowel", index = index),
        PieceRole::Part(index) => tr!("models-step-part", index = index),
        PieceRole::Plug(index) => tr!("models-step-plug", index = index),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn named(source: &str, roles: &[PieceRole]) -> ModelName {
        ModelName {
            source: source.to_owned(),
            roles: roles.to_vec(),
        }
    }

    #[test]
    fn a_piece_of_a_piece_keeps_both_steps_in_order() {
        let upper = ModelName::from("crustling.stl").then(Some(PieceRole::Upper));
        let dowel = upper.then(Some(PieceRole::Dowel(1)));
        assert_eq!(dowel.roles, [PieceRole::Upper, PieceRole::Dowel(1)]);
        assert_eq!(dowel.source, "crustling.stl");
    }

    #[test]
    fn what_keeps_the_model_adds_no_step() {
        let upper = named("crustling.stl", &[PieceRole::Upper]);
        assert_eq!(upper.then(None), upper);
    }

    #[test]
    fn the_title_names_every_step_after_the_file() {
        let title = named("crustling.stl", &[PieceRole::Upper, PieceRole::Plug(2)]).title();
        assert!(
            title.starts_with("crustling.stl") && title.contains('2'),
            "{title} should name the file, then the plug's number"
        );
        assert_eq!(named("crustling.stl", &[]).title(), "crustling.stl");
    }

    #[test]
    fn a_row_shows_every_step_and_a_model_no_edit_made_none() {
        assert!(named("crustling.stl", &[]).steps().is_empty());
        let roles = [PieceRole::Upper, PieceRole::Plug(2)];
        let steps = named("crustling.stl", &roles).steps();
        let shown: Vec<PieceRole> = steps.iter().map(|(role, _)| *role).collect();
        assert_eq!(shown, roles, "the steps keep their order");
        assert!(
            steps[1].1.contains('2'),
            "{} should carry the plug's number",
            steps[1].1
        );
    }

    #[test]
    fn a_rows_stem_leaves_off_only_a_model_files_extension() {
        assert_eq!(named("crustling.STL", &[]).stem(), "crustling");
        assert_eq!(named("v1.2 bracket.3mf", &[]).stem(), "v1.2 bracket");
        assert_eq!(named("bracket.v2", &[]).stem(), "bracket.v2");
        assert_eq!(named(".stl", &[]).stem(), ".stl");
    }
}
