use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use core_format::{ExposurePlan, PrintJob};
use core_geometry::{Scalar, signed_volume};
use core_slicer::LayerPlan;
use printer_profiles::MaterialProfile;

use egui::{Align, Layout, vec2};

use crate::i18n::tr;
use crate::panels::{Window, destination, slice};
use crate::preview::stack_fingerprint;
use crate::scene::Scene;
use crate::slicing::Slicing;
use crate::state::Machine;
use crate::ui::theme::layout::plate_summary::{BODY_MARGIN, FIGURES_GAP};
use crate::ui::{
    Figure, card_foot, card_title, details_fold, duration, figure_grid, icon, notice, popup_menu,
    readings, split_readings, theme, two_line_button,
};
use crate::workspace::Mode;

/// What stands on the plate, as the summary states it.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Tally {
    pub vertices: usize,
    pub triangles: usize,
    /// Resin the models and their supports take, cubic millimetres.
    pub model_mm3: f32,
    pub supports_mm3: f32,
}

/// The plate's card on the stage's foot: what the plate, or in Preview the layer, comes to,
/// the printer and the press that makes the file (ADR 0348, 0382).
pub fn ui(ui: &mut egui::Ui, window: &mut Window) {
    egui::Frame::new().inner_margin(BODY_MARGIN).show(ui, |ui| {
        ui.set_width(ui.available_width());
        body(ui, window);
    });
    card_foot().show(ui, |ui| {
        ui.set_width(ui.available_width());
        destination::ui(ui, window);
        slice::ui(ui, window);
    });
}

/// Whether the card tells of the layer shown rather than of the plate.
fn tells_the_layer(window: &Window) -> bool {
    *window.mode == Mode::Preview && window.machine.preview.layer_count() > 0
}

fn body(ui: &mut egui::Ui, window: &Window) {
    match tells_the_layer(window) {
        true => layer(ui, window),
        false => plate(ui, window),
    }
}

/// The card in two lines, for a narrow window's foot: its heading over the figures known. A
/// press opens the rest over them.
pub fn brief(ui: &mut egui::Ui, window: &Window) {
    let scene = &window.doc.scene;
    let (title, cells) = match tells_the_layer(window) {
        true => (tr!("summary-layer"), layer_figures(window.machine)),
        false => {
            let split = split(&tally(ui.ctx(), scene), window);
            let time = split.as_ref().and_then(|_| plate_time(window));
            let currency = &window.machine.slicing.material.details.currency;
            (
                plate_name(scene).to_owned(),
                plate_figures(time, split.as_ref(), currency),
            )
        }
    };
    let known: Vec<String> = (cells.iter())
        .filter(|(_, value, _)| value != NO_FIGURE)
        .map(|(_, value, unit)| format!("{value} {unit}").trim_end().to_owned())
        .collect();
    let response = two_line_button(ui, &title, &known.join(" · "));
    popup_menu(&response)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            ui.set_width(theme::SCENE_W);
            body(ui, window);
        });
}

fn plate_name(scene: &Scene) -> &str {
    let plate = scene.plates().get(scene.active_plate() as usize);
    plate.map_or("", |plate| plate.entry.name.as_str())
}

/// What the plate's resin comes to, `None` with nothing to print.
fn split(tally: &Tally, window: &Window) -> Option<Split> {
    (tally.triangles > 0).then(|| Split::of(tally, &window.machine.slicing.material))
}

/// The card's heading, `aside` at its right.
fn title_row(ui: &mut egui::Ui, title: &str, aside: Option<&str>) {
    let size = vec2(ui.available_width(), theme::SECTION_H);
    let layout = Layout::left_to_right(Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| card_title(ui, title, aside));
}

/// A word on any model left broken, then the plate's time, resin, weight and price, and
/// the rest of them under Details.
fn plate(ui: &mut egui::Ui, window: &Window) {
    let scene = &window.doc.scene;
    let material = &window.machine.slicing.material;
    title_row(ui, plate_name(scene), Some(&material.name));
    broken_verdict(ui, scene);
    let tally = tally(ui.ctx(), scene);
    let split = split(&tally, window);
    let time = split.as_ref().and_then(|_| plate_time(window));
    let cells = plate_figures(time, split.as_ref(), &material.details.currency);
    figure_grid(ui, &figures(&cells));
    if let Some(split) = &split {
        ui.add_space(FIGURES_GAP);
        details_fold(ui, &tr!("summary-details"), None, |ui| {
            details(ui, &tally, split, &material.details.currency);
        });
    }
}

/// The four cells of the plate's grid, `—` in each it cannot state yet.
fn plate_figures(
    time: Option<String>,
    split: Option<&Split>,
    currency: &str,
) -> [(String, String, String); 4] {
    let none = || NO_FIGURE.to_owned();
    let (resin, weight) = split.map_or_else(
        || (none(), none()),
        |split| (two_places(total(split.ml)), two_places(total(split.g))),
    );
    let price = split.and_then(|split| split.price.map(total));
    let unit = |unit: String, known: bool| if known { unit } else { String::new() };
    [
        (
            tr!("summary-time"),
            time.unwrap_or_else(none),
            String::new(),
        ),
        (
            tr!("summary-resin"),
            resin,
            unit(tr!("unit-ml"), split.is_some()),
        ),
        (
            tr!("summary-weight"),
            weight,
            unit(tr!("unit-g"), split.is_some()),
        ),
        (
            tr!("summary-price"),
            price.map_or_else(none, two_places),
            unit(currency.to_owned(), price.is_some()),
        ),
    ]
}

/// What a cell states before there is anything to state.
const NO_FIGURE: &str = "—";

fn two_places(value: f32) -> String {
    format!("{value:.2}")
}

/// The grid's cells, borrowed from what `plate_figures` or `layer_figures` built.
fn figures(cells: &[(String, String, String); 4]) -> [Figure<'_>; 4] {
    cells
        .each_ref()
        .map(|(name, value, unit)| Figure { name, value, unit })
}

/// What Details opens: the models' and the supports' share of the resin, the weight and
/// the price, then the mesh's size.
fn details(ui: &mut egui::Ui, tally: &Tally, split: &Split, currency: &str) {
    let with = |value: f32, unit: &str| format!("{value:.2} {unit}");
    let mut rows = vec![
        (
            tr!("summary-resin"),
            with(split.ml[0], &tr!("unit-ml")),
            with(split.ml[1], &tr!("unit-ml")),
        ),
        (
            tr!("summary-weight"),
            with(split.g[0], &tr!("unit-g")),
            with(split.g[1], &tr!("unit-g")),
        ),
    ];
    if let Some([model, supports]) = split.price {
        rows.push((
            tr!("summary-price"),
            with(model, currency),
            with(supports, currency),
        ));
    }
    split_readings(ui, [&tr!("summary-model"), &tr!("summary-supports")], &rows);
    ui.add_space(theme::NOTE_GAP);
    readings(
        ui,
        &[
            (tr!("summary-vertices"), tally.vertices.to_string()),
            (tr!("summary-triangles"), tally.triangles.to_string()),
        ],
    );
    ui.add_space(theme::NOTE_GAP);
}

/// A model left broken is a verdict here rather than a blocker: what is sliced from it may
/// be nothing like the model, and this is the last place to turn back.
fn broken_verdict(ui: &mut egui::Ui, scene: &Scene) {
    let broken = crate::repair::broken_on_the_plate(scene);
    if broken == 0 {
        return;
    }
    notice(
        ui,
        icon::WARNING,
        theme::colors().warn,
        &tr!("summary-broken", count = broken),
        &tr!("summary-broken-why", count = broken),
    );
    ui.add_space(FIGURES_GAP);
}

/// What the machine takes over the plate: as planned once a stack cut from the plate as it
/// stands is held, estimated from the plate's height until then, written alike.
fn plate_time(window: &Window) -> Option<String> {
    let fingerprint = stack_fingerprint(&window.doc.scene, window.machine.slicing.cutting());
    if !window.machine.preview.is_stale(fingerprint)
        && let Some(seconds) = print_time_s(window.machine)
    {
        return Some(duration(seconds));
    }
    let value = match estimated_time_s(&window.doc.scene, &window.machine.slicing)? {
        (longest, Some(shortest)) => tr!(
            "summary-layer-range",
            fewest = duration(shortest),
            most = duration(longest)
        ),
        (seconds, None) => duration(seconds),
    };
    Some(value)
}

/// The time the stack `stack` counts would take, before anything is cut: one figure, or
/// the longest and the shortest an adaptive stack could take.
fn estimated_time_s(scene: &Scene, slicing: &Slicing) -> Option<(u32, Option<u32>)> {
    let (_, (most, fewest)) = stack(scene, slicing);
    if most == 0 {
        return None;
    }
    let time_s = |count: usize, thickness_mm: Scalar| {
        Some(job_over(slicing, LayerPlan::of_count(thickness_mm, count))?.print_time_s())
    };
    let shortest = match fewest {
        Some(fewest) => Some(time_s(fewest, slicing.layer_height_mm())?),
        None => None,
    };
    Some((time_s(most, thinnest_mm(slicing))?, shortest))
}

/// What the plate's resin comes to, the models' first and the supports' second.
struct Split {
    ml: [f32; 2],
    g: [f32; 2],
    /// `None` while the resin has no price.
    price: Option<[f32; 2]>,
}

impl Split {
    fn of(tally: &Tally, material: &MaterialProfile) -> Self {
        let volumes_mm3 = [tally.model_mm3, tally.supports_mm3];
        let g = volumes_mm3.map(|volume_mm3| material.weight_g(volume_mm3));
        let [model, supports] = [0, 1].map(|at| material.cost(g[at], volumes_mm3[at]));
        Self {
            ml: volumes_mm3.map(|volume_mm3| volume_mm3 / 1000.0),
            g,
            price: model
                .zip(supports)
                .map(|(model, supports)| [model, supports]),
        }
    }
}

/// The models' and the supports' together.
fn total([model, supports]: [f32; 2]) -> f32 {
    model + supports
}

/// The height of everything visible on the plate and how many layers it comes to: one
/// count, or the most and the fewest an adaptive stack could take.
fn stack(scene: &Scene, slicing: &Slicing) -> (Scalar, (usize, Option<usize>)) {
    let Some(bounds) = scene.world_bounds() else {
        return (0.0, (0, None));
    };
    // From the plate itself to the top: the lift under a model is printed too, as supports.
    let height_mm = bounds.maxs.z.max(0.0);
    let count = |height: Scalar| (height_mm / height).ceil().max(0.0) as usize;
    let fewest = slicing
        .adaptive
        .map(|_| count(slicing.layer_height_mm()))
        .filter(|_| slicing.layer_height_mm() > 0.0);
    (height_mm, (count(thinnest_mm(slicing)), fewest))
}

/// The thinnest layer the settings allow, millimetres.
fn thinnest_mm(slicing: &Slicing) -> Scalar {
    slicing
        .adaptive
        .map_or(slicing.layer_height_mm(), |adaptive| adaptive.min_height_mm)
}

/// The tally of the active plate, counted again only when what stands on it changes: a
/// volume walks every triangle, which no frame should.
pub fn tally(ctx: &egui::Context, scene: &Scene) -> Tally {
    let plate = scene.active_plate();
    let mut hasher = DefaultHasher::new();
    for object in scene.printable(plate) {
        Arc::as_ptr(object.printed()).hash(&mut hasher);
        object
            .transform
            .linear()
            .to_cols_array()
            .map(f32::to_bits)
            .hash(&mut hasher);
        for supports in object.supports.every_mesh() {
            Arc::as_ptr(supports).hash(&mut hasher);
        }
    }
    let fingerprint = hasher.finish();
    let id = egui::Id::new("plate-tally");
    if let Some((cached, tally)) = ctx.data(|data| data.get_temp::<(u64, Tally)>(id))
        && cached == fingerprint
    {
        return tally;
    }

    let mut tally = Tally::default();
    for object in scene.printable(plate) {
        let mesh = object.printed();
        let grows = object.transform.linear().determinant().abs();
        tally.vertices += mesh.vertices.len();
        tally.triangles += mesh.faces.len();
        tally.model_mm3 += signed_volume(mesh).abs() * grows;
        tally.supports_mm3 += object.supports_mm3();
    }
    ctx.data_mut(|data| data.insert_temp(id, (fingerprint, tally)));
    tally
}

/// The mesh an object prints as: its shell once hollowed, its holes taken out.
/// The layer shown in Preview: its exposure, the print time until it is done, the area it
/// cures and the resin that comes to.
fn layer(ui: &mut egui::Ui, window: &Window) {
    title_row(ui, &tr!("summary-layer"), None);
    let cells = layer_figures(window.machine);
    figure_grid(ui, &figures(&cells));
}

fn layer_figures(machine: &Machine) -> [(String, String, String); 4] {
    let preview = &machine.preview;
    let layer = preview.layer();
    let area_mm2 = preview.layer_area_mm2();
    let thickness_mm = preview
        .layer_z()
        .map(|top| top - preview.bottom_of(layer).unwrap_or(0.0));
    let volume_mm3 = area_mm2.zip(thickness_mm).map(|(area, thick)| area * thick);
    let one_place = |value: Option<Scalar>| {
        value.map_or_else(|| NO_FIGURE.to_owned(), |value| format!("{value:.1}"))
    };
    [
        (
            tr!("summary-exposure"),
            two_places(layer_exposure_s(machine, layer)),
            tr!("unit-s"),
        ),
        (
            tr!("summary-time-to-layer"),
            job(machine).map_or_else(
                || NO_FIGURE.to_owned(),
                |job| duration(job.time_through_s(layer as u32 + 1)),
            ),
            String::new(),
        ),
        (
            tr!("summary-cured-area"),
            one_place(area_mm2),
            tr!("unit-mm2"),
        ),
        (
            tr!("summary-volume"),
            one_place(volume_mm3),
            tr!("unit-mm3"),
        ),
    ]
}

/// The stack as the writer would see it, which is what every per-layer reading here is
/// taken from. `None` until a printer is chosen and the stack is planned.
fn job(machine: &Machine) -> Option<PrintJob> {
    job_over(&machine.slicing, machine.preview.plan()?.clone())
}

/// The job `slicing` would write over `plan`, or `None` until a printer is chosen.
fn job_over(slicing: &Slicing, plan: LayerPlan) -> Option<PrintJob> {
    let printer = slicing.printer.clone()?;
    Some(PrintJob {
        material: slicing.material.on(&printer),
        printer,
        raster: slicing.raster_settings()?,
        plan,
        volume_mm3: 0.0,
        exposure: ExposurePlan::new(slicing.exposure.clone()),
        thumbnail: None,
        created_unix_s: 0,
    })
}

/// What the machine takes over the stack: every layer's exposure, waits and travel.
fn print_time_s(machine: &Machine) -> Option<u32> {
    Some(job(machine)?.print_time_s())
}

/// Exposure of `layer`, seconds: the value the writer would give it, and the resin's own
/// ramp before a printer is chosen.
fn layer_exposure_s(machine: &Machine, layer: usize) -> f32 {
    match job(machine) {
        Some(job) => job.exposure_of_layer_s(layer as u32),
        None => machine.slicing.material.exposure_of_layer_s(layer as u32),
    }
}

#[cfg(test)]
mod tests;
