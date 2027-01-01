//! The plate a run lays from its entries: each imported, mended, placed, modelled and
//! finished by the edits its flags fold to, then arranged (ADR 0458).

use std::path::PathBuf;
use std::sync::Arc;

use anyhow::{Context, Result};
use core_document::Report;
use core_edit::{Edit, ObjectId};
use core_engine::project::SlicingState;
use core_geometry::{Scalar, list_shells};
use printer_profiles::PrinterProfile;

use super::document::{Named, Seed, Staging, said};
use super::finished;
use super::{Found, Laid, Shaping, asked_of, imported, landing, modelled, placed, repaired};
use crate::args::{JobArgs, ProfileArgs, RasterArgs};
use crate::pipeline::{Watch, read_again};
use crate::plate_edits::{EditArgs, each_edit};
use crate::profiles::Chosen;
use crate::steps::Key;

/// Each entry imported, then mended, repaired, placed, pressed and modelled by the edits its
/// flags fold to; `by_recipe` leaves the orientation search and the repair to the recipe.
pub(super) fn shaped(
    entries: &[(PathBuf, Shaping)],
    (job, chosen): (&JobArgs, &Chosen),
    watch: &Watch,
    by_recipe: bool,
) -> Result<(Staging, Vec<Found>)> {
    // A recipe's orient and repair steps run what --orient and --repair ask; models combined
    // are joined where their files put them and the one they make is centred.
    let combining = job.model.combine.is_some();
    let edited: Vec<(PathBuf, Shaping)> = (entries.iter())
        .map(|(path, shaping)| {
            let mut shaping = shaping.clone();
            let transform = &mut shaping.import.transform;
            if by_recipe {
                transform.orient = false;
                shaping.import.repair = None;
            }
            if combining {
                transform.center = false;
            }
            (path.clone(), shaping)
        })
        .collect();
    let centred = entries
        .iter()
        .any(|(_, shaping)| shaping.import.transform.center);
    let printer = chosen.printer.as_ref();
    let pieces = job.model.splits();
    let (edited, late) = if pieces {
        placed::split_at_pieces(&edited)
    } else {
        (edited, Vec::new())
    };
    // Models combined are joined where their files put them, so they do not land apart first.
    let land = (false, !combining);
    let on = (&job.profile, chosen, slicing_of(&job.raster, printer));
    let (mut staging, mut found) = placed_by_edits(&edited, on, land, watch)?;
    if watch.talk {
        for (import, _) in &found {
            print!("{import}");
        }
    }
    let centred = (combining && centred).then_some(printer);
    modelled::modelled(
        &mut staging,
        (&job.model, core_engine::drift_of(&chosen.material)),
        centred,
        watch,
    )?;
    if pieces {
        let trial = catalogue_ids(&job.profile).0;
        placed::placed(
            &mut staging,
            &mut found,
            &late,
            (trial.as_deref(), printer),
            watch,
        )?;
    }
    Ok((staging, found))
}

/// Each entry imported, landed as the window opens it where `land`, then mended, repaired, placed
/// and pressed by its flags' edits; `with_shells` lists its shells as import leaves it.
pub(crate) fn placed_by_edits(
    entries: &[(PathBuf, Shaping)],
    (profile, chosen, slicing): (&ProfileArgs, &Chosen, SlicingState),
    (with_shells, land): (bool, bool),
    watch: &Watch,
) -> Result<(Staging, Vec<Found>)> {
    let (meshes, mut found) = imported(entries, chosen, watch)?;
    for (mesh, (import, _)) in meshes.iter().zip(&mut found) {
        import.shells = with_shells.then(|| list_shells(mesh));
    }
    let pieces = meshes.into_iter().map(|mesh| vec![mesh]).collect();
    let named = catalogue_ids(profile);
    let trial = named.0.clone();
    let seed = seed_of(entries, (&named, chosen, &slicing), watch);
    let mut staging = Staging::of(pieces, &found, (entries, named, slicing), seed);
    let printer = chosen.printer.as_ref();
    repaired::repaired(&mut staging, &mut found, entries, watch)?;
    let placing = (trial.as_deref(), printer);
    if land {
        landing::landed(&mut staging, entries, printer, watch)?;
    }
    placed::placed(&mut staging, &mut found, entries, placing, watch)?;
    repaired::pressed(&mut staging, entries, watch)?;
    read_again_where_moved(&staging, &mut found, (entries, land), printer)?;
    Ok((staging, found))
}

/// What the plate's slices do as `raster`'s flags ask, in the format `printer` reads.
fn slicing_of(raster: &RasterArgs, printer: Option<&PrinterProfile>) -> SlicingState {
    SlicingState {
        remove_islands: raster.remove_islands,
        hanging_passes: raster.hanging_passes,
        ..printer.map(SlicingState::on).unwrap_or_default()
    }
}

/// The key of the plate `entries` stage, from each file's bytes, what its import asks and the
/// shapes its supports hold; `None` without a server's steps or a file that cannot be read.
fn seed_of(
    entries: &[(PathBuf, Shaping)],
    (named, chosen, slicing): (&Named, &Chosen, &SlicingState),
    watch: &Watch,
) -> Seed {
    let steps = watch.steps.as_ref()?;
    let machine = format!("{named:?} {:?} {slicing:?}", chosen.printer);
    let mut key = Key::of(&[b"models", machine.as_bytes()]);
    for (path, shaping) in entries {
        let asked = format!(
            "{} {:?} {:?}",
            path.display(),
            asked_of(&shaping.import),
            shaping.supports.as_ref().map(|plan| &plan.shapes)
        );
        key = key.with(steps.file_key(path).ok()?).then(asked.as_bytes());
    }
    Some((Arc::clone(steps), key))
}

/// The printer and resin the run names by catalogue id, which a project written keeps; none
/// for one of a file.
fn catalogue_ids(selection: &ProfileArgs) -> Named {
    let printer = selection
        .printer
        .clone()
        .filter(|_| selection.profile.is_none());
    let resin = selection
        .resin
        .clone()
        .filter(|_| selection.material.is_none());
    (printer, resin)
}

/// What import read off each entry's object, read again where it landed or an edit before
/// modelling changed it.
fn read_again_where_moved(
    staging: &Staging,
    found: &mut [Found],
    (entries, landed): (&[(PathBuf, Shaping)], bool),
    printer: Option<&PrinterProfile>,
) -> Result<()> {
    for (entry, ((import, _), (_, shaping))) in found.iter_mut().zip(entries).enumerate() {
        let first = staging.models_of(entry).first().copied();
        let mesh = first.and_then(|id| staging.mesh(id));
        if let Some(mesh) = mesh.filter(|_| landed || repaired::reshaped(&shaping.import)) {
            read_again(import, &mesh, printer)?;
        }
    }
    Ok(())
}

/// Every entry's object hollowed, drilled, plugged and supported by the edits its flags fold
/// to, then the plate arranged where asked, last, with the supports; `held`: printer, drift mm.
pub(super) fn laid(
    mut staging: Staging,
    found: Vec<Found>,
    (entries, edits): (&[(PathBuf, Shaping)], &EditArgs),
    (held, arrange): ((Option<&PrinterProfile>, Scalar), bool),
    watch: &Watch,
) -> Result<Laid> {
    for (_, shaping) in entries {
        shaping.hollow.check_flags()?;
    }
    let finished = finished::finished(&mut staging, entries, held, watch)?;
    placed::copied(&mut staging, entries, held.0, watch)?;
    if arrange {
        arranged(&mut staging, entries, held.0, watch)?;
    }
    let stood = staging.stood();
    each_edit(&edits.listed()?, |edit| {
        let first = staging.ids().first().copied().unwrap_or(ObjectId::UNSET);
        let object = edit.object().unwrap_or(first);
        let applied = staging.apply(edit, object, watch.stop).map_err(said)?;
        staging.cuts.note_edit((edit, Some(object)), &applied);
        Ok(())
    })?;
    let dropped = staging.dropped_since(&stood);
    let out = edits.project_out.as_deref();
    let mut laid = crate::spent::timed("stage:laid", || {
        staging.laid((found, finished), (entries, out), held.0, watch)
    })?;
    super::say_dropped(&mut laid.parts, &dropped);
    Ok(laid)
}

/// `--arrange`: every object spread over the usable plate with its supports, as the window's
/// Arrange packs it; one that finds no room is said and set aside past the plate.
pub(super) fn arranged(
    staging: &mut Staging,
    entries: &[(PathBuf, Shaping)],
    printer: Option<&PrinterProfile>,
    watch: &Watch,
) -> Result<()> {
    let edit = Edit::Arrange {
        room: landing::room_of(printer)?,
    };
    let first = staging.ids().first().copied().unwrap_or(ObjectId::UNSET);
    let applied = staging
        .apply(&edit, first, watch.stop)
        .map_err(said)
        .context("arranging the plate")?;
    if let Report::Arranged { left_out, .. } = applied.report
        && let Some(&one) = left_out.first()
    {
        let named = staging
            .entry_of(one)
            .map(|entry| entries[entry].0.display().to_string());
        tracing::warn!(
            "{} of the plate's models found no room and stand past the plate, {} among them",
            left_out.len(),
            named.unwrap_or_default()
        );
    }
    Ok(())
}
