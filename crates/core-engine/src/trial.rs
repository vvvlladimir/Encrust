//! A pose judged by what it prints: stood on its supports, cut and cured, and read the
//! way a finished plate is. See `docs/design/orientation.md`.

mod islands;
mod keep_clear;
mod shows;

pub use shows::Shows;

use std::sync::Arc;

use core_analysis::{Measured, RiskKind};
use core_format::ExposurePlan;
use core_geometry::{
    Mesh, Quat, Scalar, Transform, Vec2, Vec3, center_over_area, drop_to_plate, fitting_turn,
    signed_volume, transform_mesh,
};
use core_pipeline::{PanelOverrides, SlicedFormat};
use core_plate::{
    Asked, LOOKS_UP, Noise, OrientGoal, OrientPreset, OrientSettings, Oriented, Phase, Pieces,
    Printed, Readings, Ruling, Watch, finalists, rank, rulings,
};
use core_volume::drilled;
use printer_profiles::{BuildVolume, MaterialProfile, PrinterProfile};
use rayon::prelude::*;

use crate::cut::Cutting;
use crate::error::EngineError;
use crate::plate::{Model, Plate, SupportCount};
use crate::run::Run;
use crate::stand::{Stood, SupportPlan, ToStand, stand_seated, stand_under};
use crate::trial::islands::islands_born;
pub use crate::trial::keep_clear::{KEEP_CLEAR_RADIUS_MM, KeepClear};

/// Poses printed to choose between, on top of the way the model stands: four for a model
/// of a million faces, more for a lighter one, which prints as many in the same time, but
/// never more for one past `LIGHT_REACH_MM` across, whose layers and plate cost more than
/// its faces.
const FINALISTS: usize = 4;
const MOST_FINALISTS: usize = 16;
const FINALIST_FACES: usize = 2_000_000;
const LIGHT_REACH_MM: Scalar = 200.0;

/// What a pose's print is told in: its supports stood, its stack measured, its islands counted.
const PRINT_STEPS: usize = 3;

fn finalists_for(faces: usize, reach_mm: Scalar) -> usize {
    if reach_mm > LIGHT_REACH_MM {
        return FINALISTS;
    }
    (FINALIST_FACES / faces.max(1)).clamp(FINALISTS, MOST_FINALISTS)
}

/// How coarse a trial is cut: the tallest pose into about `TRIAL_LAYERS`, no layer
/// thicker than `TRIAL_LAYER_MM`, cured at a pixel of `TRIAL_PIXEL_MM`. A trial ranks
/// poses against each other, which the shape of a stack settles long before its last
/// layer and its last pixel do.
const TRIAL_LAYERS: Scalar = 160.0;
const TRIAL_LAYER_MM: Scalar = 0.15;
const TRIAL_PIXEL_MM: Scalar = 0.2;

/// The machine and the resin of `trial` made as coarse as a trial needs for a model
/// `reach_mm` across, and never finer than they are.
fn coarse(trial: &Trial, reach_mm: Scalar) -> (PrinterProfile, MaterialProfile) {
    let mut printer = trial.printer.clone();
    let display = &mut printer.display;
    let fewer = |pixels: u32, across_mm: Scalar| {
        ((across_mm / TRIAL_PIXEL_MM).ceil() as u32).clamp(1, pixels.max(1))
    };
    display.width_px = fewer(display.width_px, display.width_mm);
    display.height_px = fewer(display.height_px, display.height_mm);
    let mut material = trial.material.clone();
    material.layer_height_mm = material
        .layer_height_mm
        .max((reach_mm / TRIAL_LAYERS).min(TRIAL_LAYER_MM));
    (printer, material)
}

/// What every pose is printed with to be judged.
#[derive(Debug, Clone, Copy)]
pub struct Trial<'a> {
    pub printer: &'a PrinterProfile,
    pub material: &'a MaterialProfile,
    /// What the pose is supported with, as the window would stand it: one profile, or an
    /// automatic one sizing each support.
    pub support: &'a SupportPlan,
    /// Layers rasterised at once, as `Plate::raster_window`.
    pub raster_window: usize,
    /// Places no support should touch, which outrank every goal but a lost print.
    pub keep_clear: Option<&'a KeepClear>,
}

/// What a pose costs once it is supported, cut and cured.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Printout {
    pub contacts: usize,
    /// The resin in the supports, millilitres, as the plate's summary counts it.
    pub supports_ml: f32,
    /// Places that need holding up and are not: contacts with no room for a column, on
    /// supports or set on the plate.
    pub hanging: usize,
    /// Contacts on faces that look up in the model's own file.
    pub top_contacts: usize,
    /// Contacts each weighed by how much the model shows under it, one on open detail
    /// counting one; zero where neither a clean surface nor [`print_out`] asks what shows.
    pub seen_contacts: f64,
    /// Contacts touching a place the trial was asked to keep clear.
    pub kept_clear_touched: usize,
    pub layers: usize,
    /// How tall the stack stands, model and supports, millimetres: what the time follows.
    pub stack_mm: f32,
    /// The hardest pull of any layer on the film, newtons.
    pub pull_n: f64,
    /// The largest step in cured area from one layer to the next, square millimetres.
    pub growth_mm2: f32,
    /// Islands the print cures at its own pixel and layer, however coarse the trial.
    pub islands: usize,
    pub cups: usize,
    pub peels: usize,
    pub resin_ml: f32,
    /// Whether the pose and its supports overflow the build volume however they are turned
    /// about the vertical.
    pub overflows: bool,
}

impl Printout {
    /// What loses the whole print rather than a detail of it: suction cups and tearing
    /// pulls.
    pub fn fatal(&self) -> usize {
        self.cups + self.peels
    }

    /// The reading `goal` is meant to win, lower being better.
    pub fn reading(&self, goal: OrientGoal) -> f64 {
        match goal {
            OrientGoal::FewestSupports => f64::from(self.supports_ml),
            OrientGoal::LeastPeel => self.pull_n,
            OrientGoal::ShortestPrint => f64::from(self.stack_mm),
        }
    }

    /// What of `goal`'s [`Printout::reading`] is noise: a strut's resin, millilitres, half
    /// a newton, and two of a trial's thickest layers.
    pub fn noise(goal: OrientGoal) -> f64 {
        match goal {
            OrientGoal::FewestSupports => 0.05,
            OrientGoal::LeastPeel => 0.5,
            OrientGoal::ShortestPrint => 2.0 * f64::from(TRIAL_LAYER_MM),
        }
    }

    /// What of [`Printout::seen_contacts`] is noise: half a contact on show.
    pub const SEEN_NOISE: f64 = 0.5;
}

/// An orientation chosen by printing the search's best few, and what it prints.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Proven {
    pub oriented: Oriented,
    pub printout: Printout,
}

/// One finalist printed, and what decided its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Tried {
    pub proven: Proven,
    pub ruling: Ruling,
}

/// One way to stand a model, and what it printed where it was printed to be judged.
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Choice {
    pub oriented: Oriented,
    pub printout: Option<Printout>,
    /// What decided its place: whether it is worth offering beside the first.
    pub ruling: Ruling,
}

/// The ways to stand a model for print, best first: the search's [`finalists`] printed
/// with `trial` and ranked by [`prove`] where there is a machine, and the search's own
/// answer where there is none. Every front end orients through it (ADR 0290).
pub fn orient_for_print(
    printed: &Printed,
    settings: &OrientSettings,
    trial: Option<&Trial>,
    watch: Watch<'_>,
) -> Result<Vec<Choice>, EngineError> {
    // Read once here, what shows serves the search and the proof alike.
    let read = (settings.clean_surface && printed.shows.is_none())
        .then(|| printed.prominence().into_owned());
    let printed = &Printed {
        shows: printed.shows.or(read.as_ref()),
        ..*printed
    };
    let found = finalists(printed, settings, usize::MAX, watch)?;
    let Some(trial) = trial else {
        return Ok(found
            .into_iter()
            .map(|oriented| Choice {
                oriented,
                printout: None,
                ruling: oriented.ruling,
            })
            .collect());
    };
    let tried = prove(printed, settings, &found, trial, watch)?;
    Ok(tried
        .into_iter()
        .map(|tried| Choice {
            oriented: tried.proven.oriented,
            printout: Some(tried.proven.printout),
            ruling: tried.ruling,
        })
        .collect())
}

/// Prints the search's best few of `found` and the way the model stands, and answers them
/// ranked by [`core_plate::rank`] on what they printed. `watch` is told each step of each
/// print, and may stop them. See `docs/design/orientation.md`.
pub fn prove(
    printed: &Printed,
    settings: &OrientSettings,
    found: &[Oriented],
    trial: &Trial,
    watch: Watch<'_>,
) -> Result<Vec<Tried>, EngineError> {
    let reach_mm = printed
        .outer
        .aabb()
        .map_or(0.0, |bounds| (bounds.maxs - bounds.mins).length());
    let print = trial;
    let (printer, material) = coarse(trial, reach_mm);
    let trial = &Trial {
        printer: &printer,
        material: &material,
        ..*trial
    };
    let standing = settings.down_now.try_normalize().unwrap_or(Vec3::NEG_Z);
    let is_standing =
        |pose: &Oriented| (pose.rotation.inverse() * Vec3::NEG_Z).abs_diff_eq(standing, 1e-5);
    let poses = to_print(
        found,
        finalists_for(printed.outer.faces.len(), reach_mm),
        is_standing,
    );
    let steps = Pieces::start(watch, Phase::Proving, poses.len() * PRINT_STEPS)?;
    let shows = settings.clean_surface.then(|| Shows::of(printed));
    let drilled = drilled_once(printed);
    let tried = poses
        .into_par_iter()
        .map(|pose| {
            let steps = Some(&steps);
            print_held(
                (printed, drilled.as_ref()),
                pose.rotation,
                pose.on_plate,
                trial,
                (Some(print), steps, shows.as_ref()),
            )
            .map(|printout| Proven {
                oriented: *pose,
                printout,
            })
        })
        .collect::<Result<Vec<_>, EngineError>>()?;
    let asked = Asked {
        preset: settings.preset,
        clean_surface: settings.clean_surface,
    };
    let mut ranked = judged(&tried, asked, is_standing);
    if trial.keep_clear.is_some_and(|kept| !kept.at_mm.is_empty()) {
        keep_clear::clear_first(&mut ranked);
    }
    Ok(ranked)
}

/// The first `finalists` of `found`, the way the model stands and the best pose set on the
/// plate, each once: the search cannot weigh a seat's supports as surely as a lift's. The
/// best that fits the build volume is among them whenever one does.
fn to_print(
    found: &[Oriented],
    finalists: usize,
    is_standing: impl Fn(&Oriented) -> bool,
) -> Vec<&Oriented> {
    let best_seat = found.iter().position(|pose| pose.on_plate);
    let mut poses: Vec<&Oriented> = Vec::new();
    for (at, pose) in found.iter().enumerate() {
        let wanted = at < finalists || is_standing(pose) || Some(at) == best_seat;
        let again = |kept: &&Oriented| {
            kept.on_plate == pose.on_plate && kept.rotation.abs_diff_eq(pose.rotation, 1e-5)
        };
        if wanted && !poses.iter().any(again) {
            poses.push(pose);
        }
    }
    if poses.iter().all(|pose| pose.overflows)
        && let Some(fitting) = found.iter().find(|pose| !pose.overflows)
    {
        poses.push(fitting);
    }
    poses
}

/// `tried` ranked as `asked` on what each printed, best first, with what decided its place.
fn judged(
    tried: &[Proven],
    asked: impl Into<Asked>,
    is_standing: impl Fn(&Oriented) -> bool,
) -> Vec<Tried> {
    let asked = asked.into();
    let noise = Noise {
        goals: OrientGoal::ALL.map(Printout::noise),
        seen: Printout::SEEN_NOISE,
    };
    let to_noise = |pose: &Proven| match asked.preset {
        OrientPreset::Goal(goal) => {
            (pose.printout.reading(goal) / noise.goals[goal.index()]).round()
        }
        OrientPreset::Auto => 0.0,
    };
    let readings: Vec<Readings> = tried
        .iter()
        .enumerate()
        .map(|(at, pose)| Readings {
            fatal: f64::from(u8::from(pose.printout.overflows)),
            // A model set on the plate holds itself up, so what hangs off it fails it as a cup.
            suction: (pose.printout.cups
                + usize::from(pose.oriented.on_plate && pose.printout.hanging > 0))
                as f64,
            tearing: pose.printout.peels as f64,
            unheld: Some(pose.printout.islands as f64),
            roomless: pose.printout.hanging as f64,
            goals: OrientGoal::ALL.map(|each| pose.printout.reading(each)),
            seen: pose.printout.seen_contacts,
            // The goal's reading to the noise of its unit, then the search's own order.
            tiebreak: [to_noise(pose), at as f64],
            standing: is_standing(&pose.oriented),
        })
        .collect();
    let rulings = rulings(&readings, asked, &noise);
    rank(&readings, asked, &noise)
        .into_iter()
        .map(|at| Tried {
            proven: tried[at],
            ruling: rulings[at],
        })
        .collect()
}

/// Stands the model as `rotation` turns it mid-plate, lifted or `on_plate` with supports only
/// under what hangs, and reads its stack and, given `shows`, how much shows under its contacts.
pub fn print_out(
    printed: &Printed,
    rotation: Quat,
    on_plate: bool,
    trial: &Trial,
    shows: Option<&Shows>,
) -> Result<Printout, EngineError> {
    print_held(
        (printed, None),
        rotation,
        on_plate,
        trial,
        (None, None, shows),
    )
}

/// What `printed` prints as with its cuts taken out exactly, once for every pose: a turn and a
/// move do not change what a hole takes out, and the engine costs seconds on a large model.
fn drilled_once(printed: &Printed) -> Option<Mesh> {
    drilled(printed.shell.unwrap_or(printed.outer), printed.cuts?).ok()
}

/// `mesh` turned by `rotation`, and how far it then moves to stand centred on a plate `plate_mm`
/// across, on z = 0; `None` for a mesh with no faces.
fn turned_mid_plate(mesh: &Mesh, rotation: Quat, middle_mm: Vec2) -> Option<(Mesh, Vec3)> {
    let turn = Transform {
        rotation,
        ..Transform::default()
    };
    let turned = transform_mesh(mesh, turn);
    let bounds = turned.aabb()?;
    let offset = drop_to_plate(&bounds) + center_over_area(&bounds, middle_mm, middle_mm);
    Some((turned, offset))
}

/// The same cured as coarse as `trial`, supports placed and islands counted as `print` prints;
/// `steps` is told as each of the [`PRINT_STEPS`] ends, `shows` reads where contacts land, and
/// `drilled` is the model already drilled, unturned, where it is.
fn print_held(
    (printed, drilled): (&Printed, Option<&Mesh>),
    rotation: Quat,
    on_plate: bool,
    trial: &Trial,
    (print, steps, shows): (Option<&Trial>, Option<&Pieces<'_>>, Option<&Shows>),
) -> Result<Printout, EngineError> {
    let told = || steps.map_or(Ok(()), Pieces::finish);
    let volume = &trial.printer.build_volume;
    let printed_mesh = printed.shell.unwrap_or(printed.outer);
    let (turned, offset) =
        turned_mid_plate(printed_mesh, rotation, Vec2::new(volume.x, volume.y) / 2.0)
            .ok_or(EngineError::EmptyPlate)?;
    let moved = Transform {
        translation: offset,
        rotation,
        ..Transform::default()
    };
    let mut placed = transform_mesh(&turned, Transform::from_translation(offset));
    let mut cuts = printed.cuts.map(|cuts| transform_mesh(cuts, moved));

    let layer_mm = print.unwrap_or(trial).material.layer_height_mm;
    let stand = if on_plate { stand_seated } else { stand_under };
    let model = ToStand {
        mesh: &mut placed,
        cavity: None,
        on_its_model: false,
        cuts: &mut cuts,
        drill_exactly: false,
    };
    let stood = stand(model, trial.support, layer_mm)?;
    told()?;
    let moved = placed.vertices.first().zip(turned.vertices.first());
    let seen_contacts = shows.zip(moved).map_or(0.0, |(shows, (now, then))| {
        shows.under(&stood.contacts, rotation, *now - *then)
    });
    let held = Held {
        contacts: stood.contacts.len(),
        supports_mm3: std::iter::once(&stood.supports)
            .chain(&stood.raft)
            .map(|mesh| signed_volume(mesh).abs())
            .sum(),
        hanging: stood.contacts.len().saturating_sub(stood.standing),
        top_contacts: looking_up(&stood.facing, rotation),
        seen_contacts,
        kept_clear_touched: trial
            .keep_clear
            .zip(moved)
            .map_or(0, |(kept, (now, then))| {
                kept.touched(&stood.contacts, rotation, *now - *then)
            }),
    };
    let drilled = drilled.zip(moved).map(|(body, (now, then))| {
        let stood_at = Transform {
            translation: *now - *then,
            rotation,
            ..Transform::default()
        };
        Arc::new(transform_mesh(body, stood_at))
    });
    let model = on_its_supports(placed, (cuts, drilled), stood);

    let overflows = overflows(&model, &trial.printer.build_volume);
    let measured = Run::measuring(&plate_of(model.clone(), trial))?
        .measure(&mut ())?
        .ok_or(EngineError::EmptyPlate)?;
    told()?;
    let mut printout = printout(&held, &measured, trial.material.layer_height_mm);
    if let Some(print) = print {
        printout.islands = islands_printed(model, print)?;
        told()?;
    }
    Ok(Printout {
        overflows,
        ..printout
    })
}

/// `placed` with its `cuts`, and itself `drilled` where it is, on what `stood` put under it,
/// the raft apart so the cuts reach it and never a tree (ADR 0441).
fn on_its_supports(
    placed: Mesh,
    (cuts, drilled): (Option<Mesh>, Option<Arc<Mesh>>),
    stood: Stood,
) -> Model {
    let solid = |mesh: Mesh| (!mesh.faces.is_empty()).then(|| Arc::new(mesh));
    Model {
        mesh: Arc::new(placed),
        transform: Transform::default(),
        cuts: cuts.map(Arc::new),
        drilled,
        supports: solid(stood.supports).into_iter().collect(),
        raft: stood.raft.and_then(solid),
        crowded_mm: Vec::new(),
        support_count: SupportCount::default(),
    }
}

/// The islands `model` cures on its supports at the pixel and layer `print` prints at.
fn islands_printed(model: Model, print: &Trial) -> Result<usize, EngineError> {
    let placed = Arc::clone(&model.mesh);
    let full = Run::measuring(&plate_of(model, print))?;
    islands_born(&full, &placed)
}

/// Whether `model` and its supports reach past `volume` however they are turned about
/// the vertical, which the plate is free to do.
fn overflows(model: &Model, volume: &BuildVolume) -> bool {
    let meshes = || std::iter::once(&model.mesh).chain(model.support_meshes());
    let top_mm = meshes()
        .filter_map(|mesh| mesh.aabb())
        .map(|bounds| bounds.maxs.z)
        .fold(Scalar::NEG_INFINITY, Scalar::max);
    let plan: Vec<Vec2> = meshes()
        .flat_map(|mesh| mesh.vertices.iter().map(|vertex| vertex.truncate()))
        .collect();
    top_mm > volume.z || fitting_turn(&plan, Vec2::new(volume.x, volume.y)).is_none()
}

/// What stands under a pose, and what was found needing it.
struct Held {
    contacts: usize,
    supports_mm3: Scalar,
    hanging: usize,
    top_contacts: usize,
    seen_contacts: f64,
    kept_clear_touched: usize,
}

/// Contacts on a face that looks up in the model's own file, once `rotation` is taken
/// back out of the way each one faces.
fn looking_up(facing: &[Vec3], rotation: Quat) -> usize {
    let back = rotation.inverse();
    facing
        .iter()
        .filter(|facing| (back * **facing).z > LOOKS_UP)
        .count()
}

/// `model` alone on the plate, cut and cured the way `trial` prints.
fn plate_of(model: Model, trial: &Trial) -> Plate {
    Plate {
        models: vec![model],
        printer: trial.printer.clone(),
        material: trial.material.clone(),
        panel: PanelOverrides::default(),
        cutting: Cutting::uniform(trial.material.layer_height_mm),
        exposure: ExposurePlan::default(),
        remove_islands: false,
        hanging_passes: 0,
        format: SlicedFormat::Goo,
        raster_window: trial.raster_window,
        created_unix_s: 0,
    }
}

/// What `measured` cured, cut uniformly at `layer_mm`, and what `held` stood under it.
fn printout(held: &Held, measured: &Measured, layer_mm: Scalar) -> Printout {
    let risks = measured.risks();
    let count = |wanted: fn(&RiskKind) -> bool| risks.iter().filter(|r| wanted(&r.kind)).count();
    Printout {
        contacts: held.contacts,
        supports_ml: held.supports_mm3 / 1000.0,
        hanging: held.hanging,
        top_contacts: held.top_contacts,
        seen_contacts: held.seen_contacts,
        kept_clear_touched: held.kept_clear_touched,
        layers: measured.layer_count(),
        stack_mm: measured.layer_count() as Scalar * layer_mm,
        pull_n: measured
            .hardest_pull()
            .map_or(0.0, |peak| f64::from(peak.value)),
        growth_mm2: measured.largest_growth().map_or(0.0, |peak| peak.value),
        islands: count(|kind| matches!(kind, RiskKind::Island { .. })),
        cups: count(|kind| matches!(kind, RiskKind::SuctionCup { .. })),
        peels: count(|kind| matches!(kind, RiskKind::Peel { .. })),
        resin_ml: measured.volume_mm3() / 1000.0,
        overflows: false,
    }
}

#[cfg(test)]
mod tests;
