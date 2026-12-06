//! What a run writes down as JSON: one report per model and one over a whole batch.
//! Every number a farm would gate on is a field here, not prose.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::Result;
use core_analysis::{Measured, RiskKind, equivalent_disc_mm};
use core_geometry::{Scalar, Transform};
use serde::Serialize;

use crate::estimate::Estimate;
use crate::pipeline::Outcome;
use crate::recipe::{Prepared, RecipeRun};
use crate::report::ImportReport;
use crate::slice_report::SliceReport;
use crate::stage::{JointReport, Part, PartsCutReport};

mod drains;
mod import;
mod located;
mod oriented;

use drains::AutoDrains;
pub use import::{Fit, Model, Repair};
use import::{fit_of, model_of, repair_of};
use located::{Frame, RiskAt, TrappedAt};
pub use oriented::Oriented;

/// One model's run, from its file to what came out.
#[derive(Debug, Serialize)]
pub struct ModelReport {
    #[serde(flatten)]
    pub part: PartReport,
    /// Where the file went, or would have gone; absent for a model only inspected.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub output: Option<String>,
    pub status: Status,
    /// The whole error chain, for a model that did not make it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    pub seconds: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slicing: Option<Slicing>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cured: Option<Cured>,
}

/// A plate of several models, or one out of a plate file or a project: one entry per
/// model for what was done to it, and the stack they make together.
#[derive(Debug, Serialize)]
pub struct PlateReport {
    pub input: Vec<String>,
    pub output: String,
    pub status: Status,
    pub seconds: f64,
    pub models: Vec<PartReport>,
    pub slicing: Slicing,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cured: Option<Cured>,
}

/// What `estimate` found: the models, the stack, and with a printer the print.
#[derive(Debug, Serialize)]
pub struct EstimateReport {
    pub input: Vec<String>,
    pub status: Status,
    pub seconds: f64,
    /// The seconds each stage of the run took, summed by stage: `import:read`, `edit:hollow`,
    /// `check`, ...; the stages left out took no time worth a millisecond.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub stages_s: BTreeMap<String, f64>,
    pub models: Vec<PartReport>,
    pub slicing: Slicing,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub print: Option<PrintReport>,
}

/// What printing the stack takes. Absent without a printer to draw the masks for.
#[derive(Debug, Serialize)]
pub struct PrintReport {
    pub layers: u32,
    pub height_mm: f32,
    pub print_time_s: u32,
    /// What the masks cure, which is what the weight and the price are taken from.
    pub resin_mm3: f32,
    pub weight_g: f32,
    /// In `currency`; absent for a resin with no price.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cost: Option<f32>,
    pub currency: String,
    pub cured: Cured,
}

impl EstimateReport {
    pub fn of(inputs: &[PathBuf], parts: &[Part], estimate: &Estimate, took: Duration) -> Self {
        Self {
            input: inputs
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
            status: status_of(parts.iter().all(Part::is_clean) && estimate.is_clean()),
            seconds: took.as_secs_f64(),
            stages_s: BTreeMap::new(),
            models: parts.iter().map(PartReport::of).collect(),
            slicing: Slicing::of(&estimate.slice),
            print: estimate.print.as_ref().map(|print| PrintReport {
                layers: print.job.layer_count(),
                height_mm: print.job.height_mm(),
                print_time_s: print.print_time_s(),
                resin_mm3: print.job.volume_mm3,
                weight_g: print.weight_g(),
                cost: print.cost(),
                currency: print.job.material.details.currency.clone(),
                cured: Cured::of(
                    &print.measured,
                    Frame {
                        panel: &print.panel,
                        plan: estimate.slice.plan(),
                    },
                ),
            }),
        }
    }
}

/// What was done to one model on its way onto the plate.
#[derive(Debug, Serialize)]
pub struct PartReport {
    /// The object it is on the plate, as `--only` names it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    pub input: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<Model>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repair: Option<Repair>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fit: Option<Fit>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub oriented: Option<Oriented>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hollow: Option<Hollow>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_drains: Option<AutoDrains>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub supports: Option<Supports>,
    /// The inputs of the other models it or its supports meet on the plate.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub meets: Vec<String>,
    /// What `--prepare` decided for it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prepared: Option<Prepared>,
    /// What each step of `--recipe` decided for it, and read to decide.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipe: Option<RecipeRun>,
    /// What became of the joint of the cut it came from.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub joint: Option<JointReport>,
    /// What became of the cut into parts it came from: seams left plain, loops that cut nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parts_cut: Option<PartsCutReport>,
    /// What carries a point between the model's own frame and the plate's, for a client that
    /// keeps points on the model (`--points-in-object`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frame: Option<Placed>,
}

/// Where a model stands, as two 4x4 matrices in column order, plate mm.
#[derive(Debug, Serialize)]
pub struct Placed {
    pub to_plate: [Scalar; 16],
    pub from_plate: [Scalar; 16],
}

impl Placed {
    fn of(placed: Transform) -> Option<Self> {
        Some(Self {
            to_plate: placed.to_matrix().to_cols_array(),
            from_plate: placed.inverse_matrix()?.to_cols_array(),
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Status {
    /// Written, and nothing found that would spoil the print.
    Ok,
    /// Written, but something is wrong with it: an open contour, resin with no way out,
    /// a model that does not fit the plate.
    Unclean,
    Failed,
}

#[derive(Debug, Serialize)]
pub struct Hollow {
    pub wall_mm: Scalar,
    pub cavity_mm3: Scalar,
}

#[derive(Debug, Serialize)]
pub struct Supports {
    /// How far the model was stood off the plate to make room for them, millimetres.
    pub lifted_mm: Scalar,
    pub contacts: usize,
    /// Where each contact touches the model, plate millimetres: what `--merge-supports` names.
    pub contacts_at_mm: Vec<[Scalar; 3]>,
    pub standing: usize,
    pub trunks: usize,
    pub no_room_for: usize,
    /// Where each of those touches the model, plate millimetres.
    pub no_room_at_mm: Vec<[Scalar; 3]>,
    /// Why each of those has no support, in the same order.
    pub no_room_why: Vec<&'static str>,
}

#[derive(Debug, Serialize)]
pub struct Slicing {
    pub layers: usize,
    pub layer_height_mm: Scalar,
    /// Pockets the drainage scan found with no way out, and what they hold.
    pub trapped_pockets: usize,
    pub trapped_mm3: Scalar,
    /// Each of those pockets, located.
    pub trapped: Vec<TrappedAt>,
    pub open_contours: usize,
    /// How much wider a hole-and-part fit prints with the run's resin, mm a side.
    pub fit_drift_mm: Scalar,
    /// How much wider a hole about something not printed comes out, mm a side.
    pub hole_drift_mm: Scalar,
}

/// What the written masks cure, and the layers that pull hardest on the film. Layers
/// count from one, as a printer's screen does.
#[derive(Debug, Serialize)]
pub struct Cured {
    pub resin_mm3: f32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardest_pull_layer: Option<usize>,
    /// The diameter of a disc that pulls as hard as that layer.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub hardest_pull_disc_mm: Option<f32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widest_step_layer: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub widest_step_mm2: Option<f32>,
    /// Pieces cured over nothing or left floating, necks and layers past their limits, sealed holes
    /// pieces too thin to hold, and parts taken out of the file as islands.
    pub islands: usize,
    pub levers: usize,
    pub peels: usize,
    pub suction_cups: usize,
    pub thin: usize,
    pub islands_removed: usize,
    pub islands_removed_layers: usize,
    /// The layer the print most likely fails on: the first island, or the worst lever.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub likely_fails_layer: Option<usize>,
    /// Every risk counted above, located, in print order.
    pub risks: Vec<RiskAt>,
    /// Layers that reached past the panel and were cut off the mask; absent when none did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clipped_layers: Option<usize>,
}

impl Cured {
    pub fn of(measured: &Measured, frame: Frame<'_>) -> Self {
        let pull = measured.hardest_pull();
        let step = measured.largest_growth();
        let risks = measured.risks();
        let count =
            |kind: fn(&RiskKind) -> bool| risks.iter().filter(|risk| kind(&risk.kind)).count();
        Self {
            resin_mm3: measured.volume_mm3(),
            hardest_pull_layer: pull.map(|peak| peak.layer + 1),
            hardest_pull_disc_mm: pull.map(|peak| equivalent_disc_mm(f64::from(peak.value)) as f32),
            widest_step_layer: step.map(|peak| peak.layer + 1),
            widest_step_mm2: step.map(|peak| peak.value),
            islands: count(|kind| {
                matches!(kind, RiskKind::Island { .. } | RiskKind::Floating { .. })
            }),
            levers: count(|kind| matches!(kind, RiskKind::Lever { .. })),
            peels: count(|kind| matches!(kind, RiskKind::Peel { .. })),
            suction_cups: count(|kind| matches!(kind, RiskKind::SuctionCup { .. })),
            thin: count(|kind| matches!(kind, RiskKind::Thin { .. })),
            islands_removed: measured.removed_islands(),
            islands_removed_layers: measured.removed_layers(),
            likely_fails_layer: measured.worst().map(|risk| risk.layer + 1),
            risks: frame.risks(measured),
            clipped_layers: None,
        }
    }
}

impl PartReport {
    pub fn of(part: &Part) -> Self {
        let import = part.import.as_ref();
        Self {
            id: part.id.map(|id| id.0),
            input: part.input.display().to_string(),
            model: import.map(model_of),
            repair: import.map(repair_of),
            fit: part.fit().map(fit_of),
            oriented: part.oriented.as_ref().map(Oriented::of),
            hollow: part.hollow.as_ref().map(|report| Hollow {
                wall_mm: report.wall().0,
                cavity_mm3: report.cavity_mm3(),
            }),
            auto_drains: part.drains.as_ref().map(|searched| {
                let lifted_mm = part.supports.as_ref().map_or(0.0, |found| found.lifted_mm);
                AutoDrains::of(searched, part.placed, lifted_mm)
            }),
            supports: part.supports.as_ref().map(|report| Supports {
                lifted_mm: report.lifted_mm,
                contacts: report.contacts.len(),
                contacts_at_mm: report.contacts.iter().map(|at| at.to_array()).collect(),
                standing: report.standing,
                trunks: report.trees,
                no_room_for: report.unsupported(),
                no_room_at_mm: report.unheld.iter().map(|(at, _)| at.to_array()).collect(),
                no_room_why: report
                    .unheld
                    .iter()
                    .map(|(_, why)| crate::supports::why_named(*why))
                    .collect(),
            }),
            meets: part
                .meets
                .iter()
                .map(|input| input.display().to_string())
                .collect(),
            prepared: part.prepared.clone(),
            recipe: part.recipe.clone(),
            joint: part.joint.clone(),
            parts_cut: part.parts_cut.clone(),
            frame: part.placed.and_then(Placed::of),
        }
    }

    fn named(input: &Path) -> Self {
        Self {
            id: None,
            input: input.display().to_string(),
            model: None,
            repair: None,
            fit: None,
            oriented: None,
            hollow: None,
            auto_drains: None,
            supports: None,
            meets: Vec::new(),
            prepared: None,
            recipe: None,
            joint: None,
            parts_cut: None,
            frame: None,
        }
    }
}

impl Slicing {
    fn of(slice: &SliceReport) -> Self {
        Self {
            layers: slice.layer_count(),
            layer_height_mm: slice.settings.layer_height,
            trapped_pockets: slice.trapped().len(),
            trapped_mm3: slice
                .trapped()
                .iter()
                .map(|pocket| pocket.volume_mm3)
                .sum::<Scalar>()
                .max(0.0),
            trapped: slice.trapped().iter().map(TrappedAt::from).collect(),
            open_contours: slice.open_contours(),
            fit_drift_mm: slice.fit_drift_mm,
            hole_drift_mm: slice.hole_drift_mm,
        }
    }
}

/// What the masks of a written stack cure, absent without a panel to draw them on.
fn cured_of(outcome: &Outcome) -> Option<Cured> {
    outcome.raster.as_ref().map(|raster| {
        let frame = Frame {
            panel: &raster.settings,
            plan: outcome.slice.plan(),
        };
        Cured {
            clipped_layers: (raster.clipped_layers > 0).then_some(raster.clipped_layers),
            ..Cured::of(&raster.measured, frame)
        }
    })
}

pub(crate) fn status_of(clean: bool) -> Status {
    if clean { Status::Ok } else { Status::Unclean }
}

impl PlateReport {
    pub fn sliced(inputs: &[PathBuf], outcome: &Outcome, took: Duration) -> Self {
        Self {
            input: inputs
                .iter()
                .map(|path| path.display().to_string())
                .collect(),
            output: outcome.output.display().to_string(),
            status: status_of(outcome.is_clean()),
            seconds: took.as_secs_f64(),
            models: outcome.parts.iter().map(PartReport::of).collect(),
            slicing: Slicing::of(&outcome.slice),
            cured: cured_of(outcome),
        }
    }
}

impl ModelReport {
    /// A run of one model, whose outcome has exactly the one part.
    pub fn sliced(outcome: &Outcome, took: Duration) -> Self {
        Self {
            part: outcome
                .parts
                .first()
                .map_or_else(|| PartReport::named(&outcome.output), PartReport::of),
            output: Some(outcome.output.display().to_string()),
            status: status_of(outcome.is_clean()),
            error: None,
            seconds: took.as_secs_f64(),
            slicing: Some(Slicing::of(&outcome.slice)),
            cured: cured_of(outcome),
        }
    }

    /// A model that was only looked at, for `inspect`.
    pub fn inspected(import: &ImportReport, took: Duration) -> Self {
        Self {
            part: PartReport {
                model: Some(model_of(import)),
                repair: Some(repair_of(import)),
                fit: import.fit.as_ref().map(fit_of),
                ..PartReport::named(&import.path)
            },
            output: None,
            status: status_of(import.is_clean()),
            error: None,
            seconds: took.as_secs_f64(),
            slicing: None,
            cured: None,
        }
    }

    pub fn failed(input: &Path, output: &Path, error: &anyhow::Error, took: Duration) -> Self {
        let causes: Vec<String> = error.chain().map(ToString::to_string).collect();
        Self {
            part: PartReport::named(input),
            output: Some(output.display().to_string()),
            status: Status::Failed,
            error: Some(causes.join(": ")),
            seconds: took.as_secs_f64(),
            slicing: None,
            cured: None,
        }
    }

    /// The one line this model gets in the terminal.
    pub fn line(&self) -> String {
        let input = &self.part.input;
        let name = Path::new(input)
            .file_name()
            .map_or_else(|| input.clone(), |name| name.to_string_lossy().into());
        match self.status {
            Status::Failed => format!(
                "  failed   {name}  {}",
                self.error.as_deref().unwrap_or("no reason given")
            ),
            status => {
                let mark = if status == Status::Ok {
                    "ok"
                } else {
                    "unclean"
                };
                let what = match (&self.slicing, &self.part.model) {
                    (Some(slicing), _) => match &self.cured {
                        Some(cured) => format!(
                            "{} layers, {:.1} ml",
                            slicing.layers,
                            cured.resin_mm3 / 1000.0
                        ),
                        None => format!("{} layers, no panel to cure them on", slicing.layers),
                    },
                    (None, Some(model)) => format!("{} triangles, not sliced", model.faces),
                    (None, None) => "nothing to report".to_owned(),
                };
                format!("  {mark:<8} {name}  {what}, {}", took(self.seconds))
            }
        }
    }
}

/// How long one model took, in the unit that says something: a small model is sliced in
/// milliseconds, and a column of `0.0 s` says nothing at all.
fn took(seconds: f64) -> String {
    if seconds < 1.0 {
        return format!("{:.0} ms", seconds * 1000.0);
    }
    format!("{seconds:.1} s")
}

/// Every model of one run, and what the run came to.
#[derive(Debug, Serialize)]
pub struct Summary {
    pub input: String,
    pub output: String,
    pub models: usize,
    pub ok: usize,
    pub unclean: usize,
    pub failed: usize,
    pub seconds: f64,
    /// What the models that would print take, cubic millimetres.
    pub resin_mm3: Scalar,
    pub reports: Vec<ModelReport>,
}

impl Summary {
    pub fn of(input: &Path, output: &Path, reports: Vec<ModelReport>) -> Self {
        let count = |wanted: Status| reports.iter().filter(|r| r.status == wanted).count();
        Self {
            input: input.display().to_string(),
            output: output.display().to_string(),
            models: reports.len(),
            ok: count(Status::Ok),
            unclean: count(Status::Unclean),
            failed: count(Status::Failed),
            // Wall time is not the sum when models run at once, so this is the work done
            // rather than how long the run took.
            seconds: reports.iter().map(|report| report.seconds).sum(),
            // Only what would print: a model that does not fit is clipped, so its resin is unused.
            // Floats sum from -0.0 in Rust, so an empty run would report a negative volume.
            resin_mm3: reports
                .iter()
                .filter(|report| report.status == Status::Ok)
                .filter_map(|report| report.cured.as_ref())
                .map(|cured| Scalar::from(cured.resin_mm3))
                .sum::<Scalar>()
                .max(0.0),
            reports,
        }
    }

    pub fn line(&self, path: &Path) -> String {
        let over = match self.ok == self.models {
            true => String::new(),
            false => format!(" over the {} that would print", self.ok),
        };
        format!(
            "{} ok, {} unclean, {} failed; {:.1} ml of resin{over}. Report: {}",
            self.ok,
            self.unclean,
            self.failed,
            self.resin_mm3 / 1000.0,
            path.display()
        )
    }
}

pub fn write<T: Serialize>(path: &Path, report: &T) -> Result<()> {
    let text = serde_json::to_vec_pretty(report)?;
    std::fs::write(path, text)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A model whose file was written, whose masks cure `resin_mm3`.
    fn reported(name: &str, status: Status, resin_mm3: f32) -> ModelReport {
        ModelReport {
            part: PartReport::named(Path::new(name)),
            output: Some(name.to_owned()),
            status,
            error: None,
            seconds: 0.5,
            slicing: Some(Slicing {
                layers: 10,
                layer_height_mm: 0.05,
                trapped_pockets: 0,
                trapped_mm3: 0.0,
                trapped: Vec::new(),
                open_contours: 0,
                fit_drift_mm: 0.0,
                hole_drift_mm: 0.0,
            }),
            cured: Some(Cured {
                resin_mm3,
                hardest_pull_layer: None,
                hardest_pull_disc_mm: None,
                widest_step_layer: None,
                widest_step_mm2: None,
                islands: 0,
                levers: 0,
                peels: 0,
                suction_cups: 0,
                thin: 0,
                islands_removed: 0,
                islands_removed_layers: 0,
                likely_fails_layer: None,
                risks: Vec::new(),
                clipped_layers: None,
            }),
        }
    }

    #[test]
    fn the_batch_total_leaves_out_a_model_that_would_not_print() {
        let summary = Summary::of(
            Path::new("in"),
            Path::new("out"),
            vec![
                reported("small.stl", Status::Ok, 1_000.0),
                reported("too-big.stl", Status::Unclean, 600_000.0),
            ],
        );

        assert!(
            (summary.resin_mm3 - 1_000.0).abs() < 1.0e-3,
            "a model clipped by the panel does not spend its resin: {}",
            summary.resin_mm3
        );
        assert!(
            summary
                .line(Path::new("out/batch.json"))
                .contains("1.0 ml of resin over the 1 that would print"),
            "{}",
            summary.line(Path::new("out/batch.json"))
        );
    }

    #[test]
    fn a_part_left_floating_over_a_removed_island_is_counted_as_one() {
        use core_analysis::cure;
        use core_raster::{Grey, LayerRuns, PixelPitch, RasterSettings, Shading};
        use core_slicer::LayerPlan;

        let pitch = PixelPitch { x: 1.0, y: 1.0 };
        let speck = || {
            let mut builder = LayerRuns::builder(100, 100);
            builder.pad_to(50 * 100 + 50);
            builder.push(4, 255);
            cure(&builder.finish(), pitch)
        };
        let mut base = LayerRuns::builder(100, 100);
        base.push(3, 255);
        let mut measured = Measured::new(0).removing_islands();
        let _ = measured.push(cure(&base.finish(), pitch), 0.05);
        let _ = measured.push(speck(), 0.05);
        let _ = measured.push(speck(), 0.05);

        let panel = RasterSettings {
            width_px: 100,
            height_px: 100,
            pitch,
            mirror_x: false,
            mirror_y: false,
            shading: Shading::default(),
            grey: Grey::default(),
            blur_px: 0,
        };
        let plan = LayerPlan::of_count(0.05, 3);
        let cured = Cured::of(
            &measured,
            Frame {
                panel: &panel,
                plan: &plan,
            },
        );
        assert_eq!(cured.islands_removed, 1, "the speck over nothing goes");
        assert_eq!(
            cured.islands, 1,
            "what stood on it floats and fails the print as the island would"
        );
    }

    #[test]
    fn a_model_sliced_in_milliseconds_is_timed_in_them() {
        assert_eq!(took(0.017), "17 ms", "a column of 0.0 s says nothing");
        assert_eq!(took(1.0), "1.0 s");
        assert_eq!(took(123.45), "123.5 s");
    }
}
