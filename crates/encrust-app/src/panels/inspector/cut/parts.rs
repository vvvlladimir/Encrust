//! The Cut tool's Parts mode: the steps from the parts painted, over the cuts between them, to
//! their joints, and the plain ways of splitting a model below.

use core_edit::PartsPrecision;
use core_geometry::Vec3;

use super::super::paint::{COARSE_STEP, MAX_BRUSH_MM, MIN_BRUSH_MM};
use super::joint::joints_of;
use crate::cut::CutTool;
use crate::cut::parts::{JointsFor, PartFacts, PartsStep, PartsTool};
use crate::i18n::tr;
use crate::job::FitRead;
use crate::plate::BuildPlate;
use crate::scene::{Scene, SceneObject};
use crate::status::Status;
use crate::ui::{
    ListRow, Segment, Segmented, describe, field_label, hint, icon, list, list_row, notice,
    notice_go, number_row, readings, secondary_button, section, theme, toggle_button,
};

/// The step the mode is at, then what it shows of the selected model, standing in `scene`.
pub(super) fn ui(
    ui: &mut egui::Ui,
    cut: &mut CutTool,
    (scene, plate): (&Scene, &BuildPlate),
    object: &SceneObject,
    status: &mut Status,
) {
    // Cuts and joints stand on a painting: until one does, the steps are not drawn.
    let is_painted = cut.parts.painting(object).is_some();
    section(ui, &tr!("cut-parts"), None, |ui| {
        if is_painted {
            steps(ui, &mut cut.parts.step);
        }
        painted(ui, cut, object, plate);
    });
    let step = match is_painted {
        true => cut.parts.step,
        false => PartsStep::Parts,
    };
    match step {
        PartsStep::Parts => {
            section(ui, &tr!("cut-parts-plain"), None, |ui| {
                super::smallest(ui, &mut cut.state.parts);
                super::mark_and_split(ui, cut, (scene, object), status);
            });
        }
        PartsStep::Cuts => {}
        PartsStep::Joints => {
            section(ui, &tr!("cut-parts-joints"), None, |ui| joints(ui, cut));
        }
    }
}

/// The three steps as one segmented choice.
fn steps(ui: &mut egui::Ui, step: &mut PartsStep) {
    let steps = [
        Segment::new(PartsStep::Parts, tr!("cut-parts-step-parts")),
        Segment::new(PartsStep::Cuts, tr!("cut-parts-step-cuts")),
        Segment::new(PartsStep::Joints, tr!("cut-parts-step-joints")),
    ];
    let width = ui.available_width();
    Segmented::new(&steps).width(width).show(ui, step);
}

/// What the step shows of the painting of `object`, or why there is none yet.
fn painted(ui: &mut egui::Ui, cut: &mut CutTool, object: &SceneObject, plate: &BuildPlate) {
    if let Some(why) = cut.parts.refused(object) {
        hint(ui, why);
        return;
    }
    let is_painted = cut.parts.painting(object).is_some();
    if !is_painted || cut.parts.step == PartsStep::Parts {
        let mut chosen = cut.precision(object);
        precision(ui, &mut chosen);
        if chosen != cut.precision(object) {
            cut.set_precision(object, chosen);
        }
    }
    if !is_painted {
        return;
    }
    match cut.parts.step {
        PartsStep::Parts => parts(ui, cut, object, plate),
        PartsStep::Cuts => cuts(ui, &mut cut.parts),
        PartsStep::Joints => {}
    }
}

/// Low, middle or high: which of the three counts of parts the model offers it is painted at.
fn precision(ui: &mut egui::Ui, precision: &mut PartsPrecision) {
    field_label(
        ui,
        &tr!("cut-parts-precision"),
        theme::colors().text_mid,
        "",
    );
    let choices = [
        Segment::new(PartsPrecision::Low, tr!("cut-parts-precision-low")),
        Segment::new(PartsPrecision::Middle, tr!("cut-parts-precision-middle")),
        Segment::new(PartsPrecision::High, tr!("cut-parts-precision-high")),
    ];
    let width = ui.available_width();
    Segmented::new(&choices).width(width).show(ui, precision);
    describe(ui, &tr!("cut-parts-precision-note"));
}

/// The parts the model is painted into in their colours, and merging and brushing them.
fn parts(ui: &mut egui::Ui, cut: &mut CutTool, object: &SceneObject, plate: &BuildPlate) {
    let tool = &mut cut.parts;
    let Some(painting) = tool.painting(object) else {
        return;
    };
    let found: Vec<(u32, PartFacts)> = painting.parts().map(|(at, facts)| (at, *facts)).collect();
    readings(ui, &[(tr!("cut-parts-count"), found.len().to_string())]);
    let mut hovered = None;
    list(ui, |ui| {
        for (label, facts) in &found {
            let size = size_label(facts.size_mm());
            let row = ListRow {
                label: &tr!("cut-parts-part", index = label + 1),
                tint: Some(theme::segment_tint(*label as usize)),
                selected: tool.checked.contains(label),
                aside: Some(&size),
                ..ListRow::default()
            };
            let action = list_row(ui, &row);
            if action.row.as_ref().is_some_and(egui::Response::hovered) {
                hovered = Some(*label);
            }
            if action.picked {
                tool.pick(*label);
            }
        }
    });
    tool.hovered = hovered;
    too_big(ui, &found, plate);
    let mergeable = tool.checked.len() >= 2;
    let merge = ui.add_enabled_ui(mergeable, |ui| {
        secondary_button(ui, icon::COMBINE, &tr!("cut-parts-merge"))
    });
    if merge.inner.clicked() {
        tool.merge_checked();
    }
    let brushing = tool.brushing;
    if toggle_button(ui, icon::PAINT, &tr!("cut-parts-brush"), brushing).clicked() {
        tool.brushing = !brushing;
    }
    if tool.brushing {
        let (radius_mm, unit) = (&mut cut.state.brush_radius_mm, tr!("unit-mm"));
        let reach = MIN_BRUSH_MM..=MAX_BRUSH_MM;
        number_row(
            ui,
            &tr!("paint-brush"),
            radius_mm,
            &unit,
            COARSE_STEP,
            reach,
            2,
        );
    }
    describe(
        ui,
        &match crate::ui::by_fingers() {
            true => tr!("cut-parts-brush-note-touch"),
            false => tr!("cut-parts-brush-note"),
        },
    );
}

/// A verdict on the parts no way round fits the printer, which want cutting further.
fn too_big(ui: &mut egui::Ui, found: &[(u32, PartFacts)], plate: &BuildPlate) {
    let room = sorted([plate.x_mm, plate.y_mm, plate.z_mm]);
    let big: Vec<String> = (found.iter())
        .filter(|(_, facts)| {
            let size = sorted(facts.size_mm().to_array());
            size.iter().zip(room).any(|(side, most)| *side > most)
        })
        .map(|(label, _)| (label + 1).to_string())
        .collect();
    if big.is_empty() {
        return;
    }
    let colour = theme::colors().warn;
    let count = big.len();
    let title = tr!("cut-parts-too-big", count = count);
    let which = tr!(
        "cut-parts-too-big-which",
        count = count,
        parts = big.join(", ")
    );
    notice(ui, icon::WARNING, colour, &title, &which);
}

fn sorted(mut sides: [f32; 3]) -> [f32; 3] {
    sides.sort_by(f32::total_cmp);
    sides
}

/// A part's box as its three sides, mm.
fn size_label(size: Vec3) -> String {
    let side = |mm: f32| format!("{mm:.2}");
    tr!(
        "cut-parts-size",
        x = side(size.x),
        y = side(size.y),
        z = side(size.z)
    )
}

/// The cuts between the parts, one picked to go to and carry, each taken away by its bin; and
/// drawing one of its own.
fn cuts(ui: &mut egui::Ui, tool: &mut PartsTool) {
    if tool.cuts.is_finding() {
        hint(ui, &tr!("cut-parts-finding"));
    }
    readings(ui, &[(tr!("cut-parts-cuts"), tool.cuts.len().to_string())]);
    let rows: Vec<(String, String)> = (tool.cuts.iter().enumerate())
        .map(|(index, cut)| {
            let between = match cut.parts {
                Some([a, b]) => tr!("cut-parts-between", part = a + 1, other = b + 1),
                None => tr!("cut-parts-drawn"),
            };
            (tr!("cut-parts-cut", index = index + 1), between)
        })
        .collect();
    let (mut chosen, mut removed) = (None, None);
    let remove = tr!("cut-parts-remove-cut");
    list(ui, |ui| {
        for (index, (label, between)) in rows.iter().enumerate() {
            let row = ListRow {
                label,
                selected: tool.cuts.chosen == Some(index),
                aside: Some(between),
                remove: Some((icon::REMOVE, &remove)),
                ..ListRow::default()
            };
            let action = list_row(ui, &row);
            if action.removed {
                removed = Some(index);
            } else if action.picked {
                chosen = Some(index);
            }
        }
    });
    if let Some(index) = removed {
        tool.remove_cut(index);
    } else if let Some(index) = chosen {
        tool.choose_cut(index);
    }
    let drawing = tool.cuts.drawing;
    if toggle_button(ui, icon::ADD, &tr!("cut-parts-draw"), drawing).clicked() {
        tool.cuts.drawing = !drawing;
    }
    describe(ui, &tr!("cut-parts-cuts-note"));
}

/// The joints of every cut, or the chosen cut's own.
fn joints(ui: &mut egui::Ui, cut: &mut CutTool) {
    let chosen = cut.parts.cuts.chosen;
    let mut for_which = match chosen {
        Some(_) => cut.parts.joints_for,
        None => JointsFor::All,
    };
    let choices = [
        Segment::new(JointsFor::All, tr!("cut-parts-joints-all")),
        Segment::new(JointsFor::Chosen, tr!("cut-parts-joints-chosen")),
    ];
    let width = ui.available_width();
    ui.add_enabled_ui(chosen.is_some(), |ui| {
        Segmented::new(&choices)
            .width(width)
            .show(ui, &mut for_which);
    });
    cut.parts.joints_for = for_which;
    let own = chosen.filter(|_| for_which == JointsFor::Chosen);
    match own {
        Some(index) => own_joints(ui, cut, index),
        None => {
            _ = joints_of(ui, &mut cut.state.joints, true, (None, None));
            every_read(ui, &mut cut.parts);
        }
    }
    describe(ui, &tr!("cut-parts-joints-note"));
}

/// How many of the cuts take their joint; nothing while it is read, which the stage's
/// notices tell.
fn every_read(ui: &mut egui::Ui, tool: &mut PartsTool) {
    if tool.reads_fits() {
        return;
    }
    let asked = tool.fits().filter(|read| !matches!(read, FitRead::Nothing));
    let (cuts, plain) = asked.fold((0, 0), |(cuts, plain), read| {
        (cuts + 1, plain + usize::from(read.is_plain()))
    });
    if cuts == 0 {
        return;
    }
    let joined = tr!(
        "cut-parts-joints-joined-of",
        joined = cuts - plain,
        cuts = cuts
    );
    readings(ui, &[(tr!("cut-parts-joints-joined"), joined)]);
    if plain > 0 {
        let title = tr!("cut-parts-joints-plain", count = plain);
        let go = tr!("cut-parts-joints-plain-go");
        if notice_go(ui, icon::WARNING, theme::colors().warn, &title, &go).clicked() {
            tool.go_to_plain();
        }
    }
}

/// Cut `index`'s own joints, those of every cut until they are set otherwise.
fn own_joints(ui: &mut egui::Ui, cut: &mut CutTool, index: usize) {
    let all = &cut.state.joints;
    let held = cut
        .parts
        .cuts
        .get(index)
        .and_then(|cut| cut.joints.as_ref());
    let mut set = held.unwrap_or(all).clone();
    let before = set.clone();
    let read = cut.parts.fit_of(index, &set).cloned();
    let parts = &mut cut.parts;
    let by_hand = (parts.may_place_on(index, &set)).then(|| parts.places_on(index));
    let switched = joints_of(ui, &mut set, true, (read.as_ref(), by_hand));
    if set != before {
        let own = (set != *all).then_some(set.clone());
        parts.set_joints(index, own);
    }
    if let Some(on) = switched {
        parts.place_by_hand(index, &set, on);
    }
}
