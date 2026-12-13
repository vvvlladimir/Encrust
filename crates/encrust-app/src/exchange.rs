//! Profiles carried out of the catalogue as files and taken back in, through the
//! catalogue's own calls. See `docs/decisions/0233` and `0235`.

use std::path::Path;

use core_engine::project::{DrainState, HollowState};
use printer_profiles::{Catalogue, ForeignResin, Kind, ProfileError};

use crate::files::Handed;
use crate::i18n::tr;
use crate::state::Machine;

/// What a profile's file is called when it is written out.
pub fn file_name(id: &str) -> String {
    format!("{id}.toml")
}

/// Reads `file` and takes it in as [`import`] does, saying in the status bar how it went.
/// Answers the new id.
pub fn import_file(
    machine: &mut Machine,
    kind: Kind,
    file: &Handed,
    printer: Option<&str>,
) -> Option<String> {
    use anyhow::Context as _;

    let path = file.path();
    let catalogue = &mut machine.slicing.catalogue;
    let imported = if kind == Kind::Resin && ForeignResin::reads(path) {
        foreign_resin(catalogue, file, printer)
    } else if kind == Kind::Resin && core_pipeline::reads_sliced_file(path) {
        resin_of_sliced(catalogue, file, printer)
    } else {
        printer_profiles::check_import_file(kind, path)
            .map_err(anyhow::Error::new)
            .and_then(|()| Ok(file.text()?))
            .and_then(|text| match kind {
                Kind::Recipe => import_recipe(catalogue, &text),
                _ => Ok(import(catalogue, kind, &text, path, printer)?),
            })
    }
    .with_context(|| tr!("exchange-cannot-import", path = path.display().to_string()));
    let done = tr!("exchange-imported", path = path.display().to_string());
    machine.status.report(&done, imported)
}

/// Takes in the resin a sliced file states, set up on `printer` or else on the machine the
/// file was cut for (ADR 0293). Answers the new id.
fn resin_of_sliced(
    catalogue: &mut Catalogue,
    file: &Handed,
    printer: Option<&str>,
) -> anyhow::Result<String> {
    use anyhow::Context as _;
    use core_format::OpenFile as _;

    let path = file.path();
    let opened = core_pipeline::open(path, file.reader()?)?;
    let facts = opened.facts();
    let printer = printer
        .or_else(|| {
            catalogue.printer_for_panel(facts.width_px, facts.height_px, facts.machine.as_deref())
        })
        .map(str::to_owned)
        .context(tr!("exchange-choose-printer-file"))?;
    let stem = path.file_stem().map_or_else(
        || tr!("resin-resin"),
        |stem| stem.to_string_lossy().into_owned(),
    );
    Ok(catalogue.import_resin(facts.resin(&stem), Some(&printer))?)
}

/// Takes in a recipe that reads and passes its check, under an id of its own that no
/// built-in recipe holds. Answers the new id.
pub fn import_recipe(catalogue: &mut Catalogue, text: &str) -> anyhow::Result<String> {
    let plan = core_recipe::validate(core_recipe::Recipe::from_toml(text)?)?;
    let id = catalogue.fresh_recipe_id(&plan.recipe().name, core_recipe::is_built_in);
    catalogue.save_recipe(&id, text)?;
    Ok(id)
}

/// Takes in a resin another program exported, set up on `printer` or else on the machine
/// it names. Answers the new id.
fn foreign_resin(
    catalogue: &mut Catalogue,
    file: &Handed,
    printer: Option<&str>,
) -> anyhow::Result<String> {
    use anyhow::Context as _;

    let foreign = ForeignResin::from_str(&file.text()?, file.path())?;
    let printer = printer
        .or_else(|| catalogue.printer_for_foreign(&foreign))
        .map(str::to_owned)
        .context(tr!("exchange-choose-printer-resin"))?;
    Ok(catalogue.import_resin(foreign.resin, Some(&printer))?)
}

/// Takes `text` in as a profile of `kind` under an id of its own, a preset held to
/// reading as its tool's settings. Answers the new id.
pub fn import(
    catalogue: &mut Catalogue,
    kind: Kind,
    text: &str,
    path: &Path,
    printer: Option<&str>,
) -> Result<String, ProfileError> {
    match kind {
        Kind::Hollow => catalogue.import_preset::<HollowState>(kind, text, path),
        Kind::Drain => catalogue.import_preset::<DrainState>(kind, text, path),
        Kind::Printer | Kind::Resin | Kind::Support | Kind::Auto | Kind::Recipe => {
            catalogue.import(kind, text, path, printer)
        }
    }
}

#[cfg(test)]
mod tests {
    use printer_profiles::Preset;

    use super::*;

    /// The shipped catalogue over a directory of its own, which every write lands in.
    fn writable(name: &str) -> Catalogue {
        let dir =
            std::env::temp_dir().join(format!("encrust-exchange-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Catalogue::with_root(&dir).expect("a missing directory reads as empty")
    }

    #[test]
    fn a_drain_preset_travels_and_a_hollow_one_is_refused_in_its_place() {
        let mut catalogue = writable("presets");
        let state = DrainState::round(3.5, 6.0, 0.0);
        let preset = Preset::of("Wide", &state, Path::new("wide")).expect("the state is a table");
        catalogue
            .save_preset(Kind::Drain, "wide", &preset)
            .expect("writable");
        let text = catalogue.export(Kind::Drain, "wide").expect("just kept");

        let again = import(
            &mut catalogue,
            Kind::Drain,
            &text,
            Path::new("wide.toml"),
            None,
        )
        .expect("the file is a drain preset");
        let entry = catalogue
            .presets(Kind::Drain)
            .find(|entry| entry.id == again)
            .expect("imported");
        assert_eq!(entry.profile.name, "Wide (imported)");

        let refused = import(
            &mut catalogue,
            Kind::Hollow,
            &text,
            Path::new("wide.toml"),
            None,
        );
        assert!(
            matches!(refused, Err(ProfileError::Parse { .. })),
            "drain numbers are not a hollow preset: {refused:?}"
        );
    }

    #[test]
    fn a_recipe_travels_under_a_stem_no_built_in_holds_and_one_that_fails_its_check_stays_out() {
        let mut catalogue = writable("recipes");
        let text = core_recipe::BUILT_IN[0].1;
        let id = import_recipe(&mut catalogue, text).expect("a shipped recipe is valid");
        assert_eq!(id, "prepare-for-print");
        assert_eq!(catalogue.export(Kind::Recipe, &id).expect("kept"), text);

        let early = "name = \"Early\"\n[[step]]\ndo = \"orient\"\nwhen = \"trapped > 0\"\n";
        let refused = import_recipe(&mut catalogue, early);
        let error = refused.expect_err("trapped is not known before a drain");
        assert!(matches!(
            error.downcast_ref::<core_recipe::RecipeError>(),
            Some(core_recipe::RecipeError::NotYetKnown { .. })
        ));
        assert_eq!(catalogue.recipes().count(), 1);
    }
}
